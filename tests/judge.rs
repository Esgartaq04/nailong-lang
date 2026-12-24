mod common;

use common::{Expectation, ExpectedError, RunResult, judge, parse_expectations};

fn run(code: i32, stdout: &str, stderr: &str) -> RunResult {
    RunResult {
        code: Some(code),
        stdout: stdout.to_string(),
        stderr: stderr.to_string(),
    }
}

fn prints(lines: &[&str]) -> Expectation {
    Expectation {
        stdout: lines.iter().map(|line| line.to_string()).collect(),
        error: None,
    }
}

fn fails(position: Option<(usize, usize)>, message: &str) -> Expectation {
    Expectation {
        stdout: Vec::new(),
        error: Some(ExpectedError {
            position,
            message: message.to_string(),
        }),
    }
}

#[test]
fn reads_expected_lines() {
    let found = parse_expectations("print(1) // expect: 1\r\nprint(\"\") // expect:\r\n");
    assert_eq!(found.stdout, ["1", ""]);
    assert!(found.error.is_none());
}

#[test]
fn reads_error_with_position() {
    let error = parse_expectations("print(1 / 0) // expect error: 2:13: division by zero")
        .error
        .expect("an expected error");
    assert_eq!(error.position, Some((2, 13)));
    assert_eq!(error.message, "division by zero");
}

#[test]
fn reads_error_without_position() {
    let error = parse_expectations("// expect error: no main function")
        .error
        .expect("an expected error");
    assert_eq!(error.position, None);
    assert_eq!(error.message, "no main function");
}

#[test]
fn accepts_matching_run() {
    let expected = prints(&["1", ""]);
    assert_eq!(judge("t.nl", &expected, &run(0, "1\n\n", "")), Ok(()));
    assert_eq!(judge("t.nl", &expected, &run(0, "1\r\n\r\n", "")), Ok(()));
}

#[test]
fn rejects_wrong_output() {
    let expected = prints(&["1", "2"]);
    for stdout in ["1\n3\n", "1\n", "1\n2\n3\n", "1\n2"] {
        assert!(
            judge("t.nl", &expected, &run(0, stdout, "")).is_err(),
            "accepted {stdout:?}"
        );
    }
}

#[test]
fn rejects_wrong_position() {
    let expected = fails(Some((2, 13)), "division by zero");
    let right = run(1, "", "t.nl:2:13: division by zero\n");
    assert_eq!(judge("t.nl", &expected, &right), Ok(()));
    let wrong = run(1, "", "t.nl:2:12: division by zero\n");
    assert!(judge("t.nl", &expected, &wrong).is_err());
}

#[test]
fn rejects_panic() {
    let expected = fails(None, "division by zero");
    let panicked = run(101, "", "t.nl:2:13: division by zero\n");
    assert!(judge("t.nl", &expected, &panicked).is_err());
}

#[test]
fn rejects_unexpected_error() {
    let actual = run(1, "", "t.nl:1:1: unexpected\n");
    assert!(judge("t.nl", &prints(&[]), &actual).is_err());
}

#[test]
fn rejects_panic_with_the_expected_exit_code() {
    let panic = "thread '<unnamed>' panicked at src/lib.rs:1:1:\n";
    let succeeded = run(0, "1\n", panic);
    assert!(judge("t.nl", &prints(&["1"]), &succeeded).is_err());
    let errored = run(1, "", &format!("t.nl:2:13: division by zero\n{panic}"));
    let expected = fails(Some((2, 13)), "division by zero");
    assert!(judge("t.nl", &expected, &errored).is_err());
}

#[test]
fn rejects_wrong_message() {
    let expected = fails(Some((2, 13)), "division by zero");
    let actual = run(1, "", "t.nl:2:13: integer overflow\n");
    assert!(judge("t.nl", &expected, &actual).is_err());
}

#[test]
fn rejects_success_when_an_error_is_expected() {
    let expected = fails(Some((2, 13)), "division by zero");
    let actual = run(0, "", "t.nl:2:13: division by zero\n");
    assert!(judge("t.nl", &expected, &actual).is_err());
}

#[test]
fn rejects_missing_line_before_an_error() {
    let expected = Expectation {
        stdout: vec!["1".to_string()],
        ..fails(Some((2, 13)), "division by zero")
    };
    let error = "t.nl:2:13: division by zero\n";
    assert_eq!(judge("t.nl", &expected, &run(1, "1\n", error)), Ok(()));
    assert!(judge("t.nl", &expected, &run(1, "", error)).is_err());
}
