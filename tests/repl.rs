//! Piped REPL sessions, required once progress reaches 12.

mod common;

use std::io::Write;
use std::process::{Child, Command, Output, Stdio};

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

/// Each error is (`line:col`, part of its message), one to a line of stderr.
#[track_caller]
fn assert_errors(stderr: &str, errors: &[(&str, &str)]) {
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), errors.len(), "stderr {stderr:?}");
    for (line, (position, message)) in lines.iter().zip(errors) {
        assert!(
            line.starts_with(&format!("<repl>:{position}: ")) && line.contains(message),
            "{line:?} is not {position} {message:?}, stderr {stderr:?}"
        );
    }
}

#[track_caller]
fn failing_session(lines: &[&str], stdout: &str, errors: &[(&str, &str)]) {
    assert_errors(&session(lines, stdout).stderr, errors);
}

/// For what `session` can't do: bytes that aren't text, or a pipe that is closed
/// before anything is written.
fn start() -> Child {
    Command::new(env!("CARGO_BIN_EXE_nailong"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("nailong starts")
}

fn finish(mut child: Child, input: &[u8]) -> Output {
    let mut stdin = child.stdin.take().expect("stdin is piped");
    stdin.write_all(input).expect("nailong reads its input");
    drop(stdin);
    child.wait_with_output().expect("nailong ends")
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

#[test]
fn takes_one_entry_per_line() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &[
            "",
            "   // nothing here",
            "1 2",
            "let x = 1 let y = 2",
            "nailong f() { 1 } f()",
            "x",
            "f()",
        ],
        "",
        &[
            ("1:3", "unexpected"),
            ("1:11", "unexpected"),
            ("1:19", "unexpected"),
            ("1:1", "undefined name"),
            ("1:1", "undefined name"),
        ],
    );
}

#[test]
fn prints_results_as_inside_a_collection() {
    if skipped_until(12) {
        return;
    }
    quiet_session(
        &[
            r#""a\nb""#,
            r#"["hi", :ok]"#,
            r#"print("hi")"#,
            "let x = 1",
            "nailong f() { x }",
            "f",
            "print",
            "nailong() { 1 }",
            "nailong(a) { a + 1 }(2)",
        ],
        "\"a\\nb\"\n[\"hi\", :ok]\nhi\n<nailong f>\n<nailong print>\n<nailong>\n3\n",
    );
}

#[test]
fn main_is_an_ordinary_function() {
    if skipped_until(12) {
        return;
    }
    quiet_session(
        &[
            r#"nailong main() { print("ran") }"#,
            "1",
            "nailong main(x) { x }",
            "main(2)",
        ],
        "1\n2\n",
    );
}

#[test]
fn continues_unfinished_lines() {
    if skipped_until(12) {
        return;
    }
    quiet_session(
        &[
            "let x =",
            "  4",
            "x <",
            "5",
            "true and",
            "false",
            "[1,",
            "2 |",
            "[3]]",
            "%{",
            ":a => 1",
            "}",
            "match x {",
            "",
            "4 ->",
            r#""four""#,
            "_ -> 0",
            "}",
            "nailong double(n) {",
            "    // twice",
            "    let m = n * 2",
            "",
            "    m",
            "}",
            "double(x)",
            "if x == 4 {",
            "1",
            "} else {",
            "2",
            "}",
        ],
        "true\nfalse\n[1, 2, 3]\n%{:a => 1}\n\"four\"\n8\n1\n",
    );
}

#[test]
fn does_not_hold_back_complete_lines() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &[
            "let f = print",
            "f",
            "(1)",
            "if true { 2 }",
            "else { 3 }",
            "not",
            "4 -",
            "1",
        ],
        "<nailong print>\n1\n2\n3\n",
        &[("1:1", "unexpected `else`"), ("1:4", "unexpected")],
    );
}

#[test]
fn reports_other_errors_at_once() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &[r#""(""#, "(1,", r#""abc"#, "7", "[1 2", "8"],
        "\"(\"\n7\n8\n",
        &[("2:1", "unterminated string"), ("1:4", "unexpected")],
    );
}

#[test]
fn errors_leave_names_unchanged() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &[
            "let x = 1",
            "let x = 1 / 0",
            "x",
            "nailong f() { x }",
            "nailong f() {",
            "  1 +",
            "}",
            "f()",
            "let y = [x,",
            "  missing]",
            "y",
            "let _ = 5",
            "_",
        ],
        "1\n1\n",
        &[
            ("1:11", "division by zero"),
            ("3:1", "unexpected"),
            ("2:3", "undefined name"),
            ("1:1", "undefined name"),
            ("1:1", "undefined name"),
        ],
    );
}

#[test]
fn named_functions_see_the_latest_variables() {
    if skipped_until(12) {
        return;
    }
    quiet_session(
        &[
            "nailong later() { x }",
            "let x = 1",
            "later()",
            "let x = 2",
            "later()",
            "nailong parameter(x) { x }",
            "parameter(3)",
            "nailong local() {",
            "let x = 4",
            "x",
            "}",
            "local()",
            // A variable comes before a built-in.
            "let len = 5",
            "nailong named() { len }",
            "named()",
        ],
        "1\n2\n3\n4\n5\n",
    );
}

#[test]
fn closures_capture_when_they_are_made() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &[
            "let x = 1",
            "let top = nailong() { x }",
            "nailong make() { nailong() { x } }",
            "nailong deep() { nailong() { nailong() { x } } }",
            "let made = make()",
            "let nested = deep()",
            "let x = 2",
            "top()",
            "made()",
            "nested()()",
            "make()()",
            "nailong own(x) { nailong() { x } }",
            "own(3)()",
            "let early = nailong() { y }",
            "let y = 1",
            "early()",
            "let f = nailong(n) { f(n - 1) }",
            "f(1)",
        ],
        "1\n1\n1\n2\n3\n",
        &[("1:25", "undefined name"), ("1:22", "undefined name")],
    );
}

#[test]
fn the_newest_definition_wins() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &[
            "nailong f() { 1 }",
            "let old = f",
            "let closure = nailong() { f() }",
            "nailong named() { f() }",
            "nailong f() { 2 }",
            "old()",
            "closure()",
            "named()",
            "let f = 5",
            "f",
            // A closure never looks at the session, so it still finds the function.
            "closure()",
            "named()",
            "nailong f() { 3 }",
            "f()",
            "named()",
            "old()",
        ],
        "1\n2\n2\n5\n2\n3\n3\n1\n",
        &[("1:19", "not a function")],
    );
}

#[test]
fn reads_windows_line_endings() {
    if skipped_until(12) {
        return;
    }
    let input = "nailong f(a) {\r\n    a +\r\n    1\r\n}\r\n\r\nf(2)\r\n(1 /\r\n0)\r\n";
    let actual = run_nailong(&[], input).unwrap();
    assert_eq!(actual.code, Some(0));
    assert_eq!(actual.stdout, "3\n");
    assert_errors(&actual.stderr, &[("1:4", "division by zero")]);
}

#[test]
fn reports_an_unfinished_entry_at_the_end() {
    if skipped_until(12) {
        return;
    }
    failing_session(
        &["1", "nailong f() {"],
        "1\n",
        &[("2:1", "unexpected end of file")],
    );
    // The last line needs no line ending.
    let actual = run_nailong(&[], "2\n(1 +").unwrap();
    assert_eq!(actual.code, Some(0));
    assert_eq!(actual.stdout, "2\n");
    assert_errors(&actual.stderr, &[("1:5", "unexpected end of file")]);
}

#[test]
fn survives_invalid_utf8() {
    if skipped_until(12) {
        return;
    }
    let input = b"let x = 1\n\"\xFF\"\nx\n(x,\n  \xFF)\nx\n";
    let output = finish(start(), input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1\n1\n");
    assert_errors(
        &String::from_utf8_lossy(&output.stderr),
        &[("1:2", "UTF-8"), ("2:3", "UTF-8")],
    );
}

#[test]
fn survives_hostile_entries() {
    if skipped_until(12) {
        return;
    }
    let nested = "(".repeat(100_000);
    failing_session(
        &[
            "nailong forever() { forever() }",
            "forever()",
            "nailong wrap(n, v) { if n == 0 { v } else { wrap(n - 1, [v]) } }",
            "let deep = wrap(10000, 1)",
            "deep == wrap(10000, 1)",
            &nested,
            "forever()",
            "1",
        ],
        "true\n1\n",
        &[
            ("1:21", "too much recursion"),
            ("1:257", "nested too deeply"),
            ("1:21", "too much recursion"),
        ],
    );
}

#[test]
fn dragons_wait_for_stage_2() {
    if skipped_until(12) {
        return;
    }
    let message = "dragons arrive in stage 2";
    failing_session(
        &[
            "baobaolong print(1)",
            "xiao qi { _ -> 1 }",
            "1 <- 2",
            "self()",
            "3",
        ],
        "3\n",
        &[
            ("1:1", message),
            ("1:1", message),
            ("1:3", message),
            ("1:1", message),
        ],
    );
}

#[test]
fn closed_output_does_not_panic() {
    if skipped_until(12) {
        return;
    }
    let mut child = start();
    drop(child.stdout.take());
    let output = finish(child, b"1\nprint(2)\n3 / 0\n");
    assert_eq!(output.status.code(), Some(0));
    assert_errors(
        &String::from_utf8_lossy(&output.stderr),
        &[
            ("1:1", "cannot print"),
            ("1:1", "cannot print"),
            ("1:3", "division by zero"),
        ],
    );

    let mut child = start();
    drop(child.stderr.take());
    let output = finish(child, b"1 / 0\n5\n");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "5\n");
}

#[test]
fn other_arguments_exit_2() {
    if skipped_until(12) {
        return;
    }
    for args in [&["repl"][..], &["run", "a.nl", "b.nl"]] {
        let actual = run_nailong(args, "").unwrap();
        assert_eq!(actual.code, Some(2), "{args:?}, stderr {:?}", actual.stderr);
    }
}
