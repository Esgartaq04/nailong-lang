//! The `nailong` command: arguments, the source file, and exit codes.

use std::ffi::OsString;
use std::fmt::Display;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

const NAILONG_ERROR: u8 = 1;
/// Bad command-line use, or a file or stdin that can't be read.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    // `args_os`, because `args` panics on an argument that isn't Unicode.
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => match nailong::repl() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(USAGE_ERROR, format!("the REPL stopped: {e}")),
        },
        [command, path] if command == "run" => run_file(Path::new(path)),
        _ => fail(
            USAGE_ERROR,
            "usage: nailong (opens the REPL) or nailong run file.nl",
        ),
    }
}

fn run_file(path: &Path) -> ExitCode {
    // Also fails for a file that isn't UTF-8.
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(e) => {
            let message = format!("cannot read {}: {e}", path.display());
            return fail(USAGE_ERROR, message);
        }
    };
    match nailong::parse(&source).and_then(|program| {
        let result = nailong::run(&program);
        // Never dropped, as the process is about to end. Dropping a deeply nested
        // tree takes about 700 KB of stack in a debug build, and an MSVC main
        // thread has only 1 MB.
        std::mem::forget(program);
        result
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => fail(NAILONG_ERROR, format!("{}:{error}", path.display())),
    }
}

fn fail(code: u8, message: impl Display) -> ExitCode {
    // Not `eprintln!`, which panics if stderr is closed.
    let _ = writeln!(std::io::stderr(), "{message}");
    ExitCode::from(code)
}
