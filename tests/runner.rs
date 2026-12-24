//! Runs the `.nl` programs. Folders up to `tests/progress` must pass.

mod common;

use std::fs;
use std::process::ExitCode;

const FOLDERS: [&str; 12] = [
    "01-expressions",
    "02-variables",
    "03-if",
    "04-functions",
    "05-closures",
    "06-recursion",
    "07-lists",
    "08-tuples",
    "09-maps",
    "10-atoms",
    "11-match",
    "12-dragon-syntax",
];

/// The `.nl` files in a folder, in name order, as forward-slash paths from the crate root.
fn tests_in(dir: &str) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(format!("{}/{dir}", common::ROOT)).map_err(|e| e.to_string())?;
    let mut paths = Vec::new();
    for entry in entries {
        let name = entry.map_err(|e| e.to_string())?.file_name();
        let name = name.to_string_lossy();
        if name.ends_with(".nl") {
            paths.push(format!("{dir}/{name}"));
        }
    }
    if paths.is_empty() {
        return Err("no .nl tests".to_string());
    }
    paths.sort();
    Ok(paths)
}

fn check(path: &str) -> Result<(), String> {
    let source = fs::read(format!("{}/{path}", common::ROOT)).map_err(|e| e.to_string())?;
    // Lossy, so a test program may hold bytes that aren't UTF-8.
    let expected = common::parse_expectations(&String::from_utf8_lossy(&source));
    if expected.stdout.is_empty() && expected.error.is_none() {
        return Err("no expectation comments".to_string());
    }
    let actual = common::run_nailong(&["run", path], "")?;
    common::judge(path, &expected, &actual)
}

/// A folder's failures as `path: reason`. Tests run only as the iterator is read.
fn failures(folder: &str) -> impl Iterator<Item = String> {
    let dir = format!("tests/programs/{folder}");
    let (paths, broken) = match tests_in(&dir) {
        Ok(paths) => (paths, None),
        Err(reason) => (Vec::new(), Some(format!("{dir}: {reason}"))),
    };
    let failed = paths
        .into_iter()
        .filter_map(|path| Some(format!("{path}: {}", check(&path).err()?)));
    broken.into_iter().chain(failed)
}

fn main() -> ExitCode {
    let done = common::progress() as usize;

    let mut failed = 0;
    for failure in FOLDERS[..done].iter().flat_map(|folder| failures(folder)) {
        println!("FAIL {failure}");
        failed += 1;
    }

    if let Some(folder) = FOLDERS.get(done) {
        match failures(folder).next() {
            Some(failure) => println!("next up: {failure}"),
            None => {
                let next = done + 1;
                println!("folder {next:02} passes: set tests/progress to {next:02}");
            }
        }
    }

    if failed > 0 {
        println!("{failed} required test(s) failed");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
