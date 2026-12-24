//! Piped REPL sessions, required once progress reaches 12.

mod common;

use common::{RunResult, run_nailong, skipped_until};

/// Feeds the lines to `nailong` and checks what it prints and that it exits with 0.
fn session(lines: &[&str], stdout: &str) -> RunResult {
    let input: String = lines.iter().map(|line| format!("{line}\n")).collect();
    let actual = run_nailong(&[], &input).unwrap();
    assert_eq!(actual.code, Some(0), "stderr {:?}", actual.stderr);
    assert_eq!(actual.stdout, stdout, "stderr {:?}", actual.stderr);
    actual
}

fn quiet_session(lines: &[&str], stdout: &str) {
    assert_eq!(session(lines, stdout).stderr, "");
}

#[test]
fn shows_results() {
    if skipped_until(12) {
        return;
    }
    quiet_session(&["1 + 2", "\"hi\"", "nil"], "3\n\"hi\"\n");
}

#[test]
fn remembers_names() {
    if skipped_until(12) {
        return;
    }
    quiet_session(
        &["let x = 1", "nailong f() { x }", "let x = 2", "f()"],
        "2\n",
    );
}

#[test]
fn redefining_updates_callers() {
    if skipped_until(12) {
        return;
    }
    quiet_session(
        &[
            "nailong f() { 1 }",
            "nailong g() { f() }",
            "nailong f() { 2 }",
            "g()",
        ],
        "2\n",
    );
}

#[test]
fn continues_open_input() {
    if skipped_until(12) {
        return;
    }
    quiet_session(&["(1 +", "2)"], "3\n");
}

#[test]
fn survives_errors() {
    if skipped_until(12) {
        return;
    }
    let stderr = session(&["1 / 0", "5"], "5\n").stderr;
    // One line, so a panic message can't hide behind the error.
    assert!(
        stderr.starts_with("<repl>:1:3: ")
            && stderr.contains("division by zero")
            && stderr.lines().count() == 1,
        "stderr {stderr:?}"
    );
}
