//! Command line behaviour that the `.nl` programs can't express.

mod common;

use std::fs;

use common::{Expectation, ExpectedError, judge, run_nailong, skipped_until};

/// Writes a file to run. Tests run in parallel, so each passes its own name.
fn source_file(name: &str, bytes: &[u8]) -> String {
    let path = format!("{}/cli-{name}.nl", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, bytes).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
    path
}

/// Runs `source` and expects these printed lines, then this error.
fn assert_error(
    name: &str,
    source: &str,
    stdout: &[&str],
    position: Option<(usize, usize)>,
    message: &str,
) {
    let path = source_file(name, source.as_bytes());
    let expected = Expectation {
        stdout: stdout.iter().map(|line| line.to_string()).collect(),
        error: Some(ExpectedError {
            position,
            message: message.to_string(),
        }),
    };
    let actual = run_nailong(&["run", &path], "").unwrap();
    assert_eq!(judge(&path, &expected, &actual), Ok(()));
}

#[test]
fn missing_file_exits_2() {
    if skipped_until(1) {
        return;
    }
    let actual = run_nailong(&["run", "tests/no-such-file.nl"], "").unwrap();
    assert_eq!(actual.code, Some(2), "stderr {:?}", actual.stderr);
    assert!(!actual.stderr.is_empty());
}

#[test]
fn bad_usage_exits_2() {
    if skipped_until(1) {
        return;
    }
    let actual = run_nailong(&["run"], "").unwrap();
    assert_eq!(actual.code, Some(2), "stderr {:?}", actual.stderr);
}

#[test]
fn invalid_utf8_exits_2() {
    if skipped_until(1) {
        return;
    }
    let path = source_file("invalid_utf8", b"nailong main() { print(\"\xFF\") }\n");
    let actual = run_nailong(&["run", &path], "").unwrap();
    assert_eq!(actual.code, Some(2), "stderr {:?}", actual.stderr);
    assert!(!actual.stderr.is_empty());
    assert!(!actual.stderr.contains("panicked at"), "{}", actual.stderr);
}

#[test]
fn windows_line_endings() {
    if skipped_until(1) {
        return;
    }
    let source = "nailong main() {\r\n    print(\"ok\")\r\n    1 / 0\r\n}\r\n";
    assert_error(
        "windows_line_endings",
        source,
        &["ok"],
        Some((3, 7)),
        "division by zero",
    );
}

#[test]
fn byte_order_mark_ignored() {
    if skipped_until(1) {
        return;
    }
    let source = "\u{feff}nailong main() { print(1 / 0) }";
    assert_error(
        "byte_order_mark_ignored",
        source,
        &[],
        Some((1, 26)),
        "division by zero",
    );
}

#[test]
fn columns_count_characters() {
    if skipped_until(1) {
        return;
    }
    let source = "nailong main() { print(\"é龙\" + 1) }";
    assert_error(
        "columns_count_characters",
        source,
        &[],
        Some((1, 29)),
        "type error",
    );
}

// The tree is built and then left on the main thread, which has only 1 MB of
// stack on Windows with MSVC. Dropping these shapes there would take most of it.
#[test]
fn deepest_trees_do_not_overflow_the_main_thread() {
    if skipped_until(11) {
        return;
    }
    // Each repetition is one level of nesting, and the innermost `1` is the last
    // of the parser's 256.
    let functions: String = ["if true { ", "match 1 { _ -> ", "nailong() { "]
        .iter()
        .enumerate()
        .map(|(i, open)| {
            let open = format!("true or true and 1 == 1 + 1 * {open}").repeat(255);
            let close = " }()".repeat(255);
            format!("nailong unused{i}() {{ {open}1{close} }}\n")
        })
        .collect();
    let path = source_file(
        "deepest_trees",
        format!("{functions}nailong main() {{ }}").as_bytes(),
    );
    let actual = run_nailong(&["run", &path], "").unwrap();
    assert_eq!(actual.code, Some(0), "stderr {:?}", actual.stderr);
    assert_eq!(actual.stderr, "");
}

#[test]
fn deep_nesting_is_an_error() {
    if skipped_until(1) {
        return;
    }
    // Well formed, so the depth is the only thing wrong with it.
    let open = "(".repeat(100_000);
    let close = ")".repeat(100_000);
    let source = format!("nailong main() {{ print({open}1{close}) }}");
    assert_error(
        "deep_nesting_is_an_error",
        &source,
        &[],
        None,
        "nested too deeply",
    );
}
