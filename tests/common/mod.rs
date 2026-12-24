// Shared by several test binaries, and none of them uses all of it.
#![allow(dead_code)]

use std::fs;
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const TIME_LIMIT: Duration = Duration::from_secs(10);

pub struct ExpectedError {
    pub position: Option<(usize, usize)>,
    pub message: String,
}

pub struct Expectation {
    pub stdout: Vec<String>,
    pub error: Option<ExpectedError>,
}

pub struct RunResult {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Splits `line:col: message`.
fn split_position(text: &str) -> Option<((usize, usize), &str)> {
    let (line, rest) = text.split_once(':')?;
    let (col, message) = rest.split_once(": ")?;
    Some(((line.parse().ok()?, col.parse().ok()?), message))
}

/// Reads the `// expect:` and `// expect error:` comments, top to bottom.
pub fn parse_expectations(source: &str) -> Expectation {
    let mut stdout = Vec::new();
    let mut error = None;
    for line in source.lines() {
        if let Some((_, text)) = line.split_once("// expect:") {
            stdout.push(text.strip_prefix(' ').unwrap_or(text).to_string());
        } else if let Some((_, text)) = line.split_once("// expect error:") {
            let text = text.trim();
            let (position, message) = match split_position(text) {
                Some((position, message)) => (Some(position), message),
                None => (None, text),
            };
            error = Some(ExpectedError {
                position,
                message: message.to_string(),
            });
        }
    }
    Expectation { stdout, error }
}

/// Compares a run of the program at `path` with what its comments expect.
pub fn judge(path: &str, expected: &Expectation, actual: &RunResult) -> Result<(), String> {
    let stderr = actual.stderr.replace("\r\n", "\n");
    // A panic on a second engine thread can be swallowed and still give the expected exit code.
    if stderr.contains("panicked at") {
        return Err(format!("nailong panicked, stderr {stderr:?}"));
    }
    let code = if expected.error.is_some() { 1 } else { 0 };
    if actual.code != Some(code) {
        return Err(format!(
            "exit code {:?}, expected {code}, stderr {stderr:?}",
            actual.code
        ));
    }

    let stdout = actual.stdout.replace("\r\n", "\n");
    let wanted: String = expected.stdout.iter().map(|l| format!("{l}\n")).collect();
    if stdout != wanted {
        return Err(format!("stdout {stdout:?}, expected {wanted:?}"));
    }

    let Some(error) = &expected.error else {
        return Ok(());
    };
    // An empty message would be contained in any error.
    if error.message.is_empty() {
        return Err("the expect error comment has no message".to_string());
    }
    let first = stderr.lines().next().unwrap_or("");
    let found = first
        .strip_prefix(path)
        .and_then(|rest| rest.strip_prefix(':'))
        .and_then(split_position);
    match found {
        Some((position, message))
            if error.position.is_none_or(|wanted| wanted == position)
                && message.contains(&error.message) =>
        {
            Ok(())
        }
        _ => {
            let place = match error.position {
                Some((line, col)) => format!("{line}:{col}"),
                None => "line:col".to_string(),
            };
            Err(format!(
                "stderr {first:?}, expected \"{path}:{place}: \" and {:?}",
                error.message
            ))
        }
    }
}

fn collect(mut pipe: impl Read + Send + 'static) -> JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        // A failed read leaves the output short, which the comparison then reports.
        let _ = pipe.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

/// Runs the `nailong` binary from the crate root. `Err` if it can't run or takes too long.
pub fn run_nailong(args: &[&str], stdin: &str) -> Result<RunResult, String> {
    let child = Command::new(env!("CARGO_BIN_EXE_nailong"))
        .args(args)
        .current_dir(ROOT)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start nailong: {e}"))?;
    finish(child, stdin.as_bytes())
}

/// Writes `stdin` to a started `nailong` and waits for it. An output pipe the
/// caller took reads as empty. `Err` if it takes too long.
pub fn finish(mut child: Child, stdin: &[u8]) -> Result<RunResult, String> {
    let mut input = child.stdin.take().expect("stdin is piped");
    let bytes = stdin.to_vec();
    // Its own thread, so a program that never reads can't block the time limit.
    // The write fails if the program exits first, which is fine.
    thread::spawn(move || input.write_all(&bytes));
    let stdout = child.stdout.take().map(collect);
    let stderr = child.stderr.take().map(collect);

    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < TIME_LIMIT => thread::sleep(Duration::from_millis(5)),
            result => {
                // Kill and reap. The reader threads are left to finish alone, not joined.
                let _ = child.kill();
                let _ = child.wait();
                return Err(match result {
                    Err(e) => format!("cannot wait for nailong: {e}"),
                    Ok(_) => format!("timed out after {} seconds", TIME_LIMIT.as_secs()),
                });
            }
        }
    };

    Ok(RunResult {
        code: status.code(),
        stdout: stdout.map_or_else(String::new, |t| t.join().expect("stdout reader panicked")),
        stderr: stderr.map_or_else(String::new, |t| t.join().expect("stderr reader panicked")),
    })
}

/// The number of the last finished test folder, from `tests/progress`.
pub fn progress() -> u32 {
    let path = format!("{ROOT}/tests/progress");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    match text.trim().parse() {
        Ok(number @ 0..=12) => number,
        _ => panic!("tests/progress must hold a number from 0 to 12, found {text:?}"),
    }
}

/// True, with a visible note, while `tests/progress` is below `from`.
pub fn skipped_until(from: u32) -> bool {
    let skipped = progress() < from;
    if skipped {
        // Written directly, because the test harness hides `println!` from passing tests.
        let test = thread::current();
        let name = test.name().unwrap_or("test");
        writeln!(std::io::stdout(), "{name}: skipped until progress {from}")
            .expect("cannot write to stdout");
    }
    skipped
}
