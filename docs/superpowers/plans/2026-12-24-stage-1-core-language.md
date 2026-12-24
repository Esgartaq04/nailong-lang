# Nailong Stage 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement **Part A only**, task by task. **Part B belongs to the owner: never write or edit engine code in `src/` beyond the Task 1 placeholders.** Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the owner a complete test suite, runner, CI and fuzz job for Nailong stage 1, then a build order for writing the language against them.

**Architecture:** One Rust crate with a library and a `nailong` binary. A custom test runner starts the binary on each `.nl` file and compares its output and exit code with comments in the file. A number in `tests/progress` says which test folders must pass.

**Tech Stack:** Rust (stable, edition 2024), standard library only. `cargo-fuzz` on nightly in one CI job. GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-24-stage-1-core-language-design.md`

## Global Constraints

- The main crate has no dependencies. Only `fuzz/` may have one (`libfuzzer-sys`).
- `src/` is the owner's. The only required library function is `nailong::parse(source: &str) -> Result<_, _>`.
- Error format on stderr: `file:line:col: message`, with the path as given. Lines and columns start at 1; columns count characters.
- Exit codes: 0 success, 1 Nailong error, 2 bad usage or unreadable file.
- Each test is stopped after 10 seconds and counted as failed.
- A test program uses only features from its own and earlier folders.
- If a test disagrees with the spec, the spec wins.
- Work on the `stage-1` branch. Don't push without the owner's go-ahead.

## Review Focus

Inputs the spec doesn't settle or that are easy to miss. Task 4 pins each one.

1. A file saved with Windows line endings: runs normally, with correct error positions.
2. A file starting with a UTF-8 byte order mark, which Windows PowerShell can add: the mark is ignored and doesn't shift columns.
3. An error after non-ASCII text on the same line: the column counts characters, not bytes.
4. A file that isn't valid UTF-8: exit code 2 and a message, not a panic.
5. Source nested 100,000 levels deep: a normal `nested too deeply` error, not a dead process.

## Before starting (owner)

Install Rust, then open a new terminal and check that `cargo --version` works. On Windows, Rust also needs the Visual Studio C++ Build Tools; rustup offers to install them.

```bash
winget install Rustlang.Rustup
```

---

# Part A: the checks (Claude)

### Task 1: Crate and test runner

**Files:**
- Create: `Cargo.toml`, `.gitignore` (`/target`, `/fuzz/target`), `.gitattributes` (`*.nl text eol=lf`), `src/main.rs`, `src/lib.rs`
- Create: `tests/common/mod.rs`, `tests/judge.rs`, `tests/runner.rs`, `tests/progress` (contains `0`), `tests/programs/01-expressions/hello.nl`

**Interfaces:**
- Produces, in `tests/common/mod.rs`:

```rust
pub struct ExpectedError { pub position: Option<(usize, usize)>, pub message: String }
pub struct Expectation { pub stdout: Vec<String>, pub error: Option<ExpectedError> }
pub struct RunResult { pub code: Option<i32>, pub stdout: String, pub stderr: String }

pub fn parse_expectations(source: &str) -> Expectation;
pub fn judge(path: &str, expected: &Expectation, actual: &RunResult) -> Result<(), String>;
pub fn run_nailong(args: &[&str], stdin: &str) -> Result<RunResult, String>; // Err on timeout
pub fn progress() -> u32; // panics with a clear message unless the file holds 0 to 12
```

- [x] **Step 1: Create the crate.** Package `nailong`, version `0.1.0`, edition `2024`, and `[[test]] name = "runner", harness = false`. `src/lib.rs` has `pub fn parse(_source: &str) -> Result<(), String>` returning `Err("not built yet")`. `src/main.rs` prints `not built yet` to stderr and exits with 1.

- [x] **Step 2: Write failing tests in `tests/judge.rs`:**

| Test | Asserts |
| --- | --- |
| `reads_expected_lines` | `print(1) // expect: 1` then `print("") // expect:` gives stdout `["1", ""]` and no error |
| `reads_error_with_position` | `// expect error: 2:13: division by zero` gives position `(2, 13)` and message `division by zero` |
| `reads_error_without_position` | `// expect error: no main function` gives position `None` |
| `accepts_matching_run` | matching stdout with code 0 is `Ok` |
| `rejects_wrong_output` | different, missing and extra lines are each `Err` |
| `rejects_wrong_position` | stderr `t.nl:2:12: division by zero` is `Err` when 2:13 is expected |
| `rejects_panic` | code 101 is `Err`, even if stderr contains the expected message |
| `rejects_unexpected_error` | code 1 is `Err` when no error is expected |

- [x] **Step 3: Run `cargo test --test judge`.** Expected: fails to compile because the functions don't exist.

- [x] **Step 4: Implement `tests/common/mod.rs`.**
  - Find the binary with `env!("CARGO_BIN_EXE_nailong")`, and use the crate root as the working directory.
  - `run_nailong` reads stdout and stderr on separate threads, so a chatty program can't block, and polls `try_wait` until the 10-second limit. On timeout it kills the process.
  - `judge` treats `\r\n` as `\n`. The first stderr line must start with `path:line:col: ` (any position if none is expected) and contain the message. Printed lines before an error are checked too.

- [x] **Step 5: Run `cargo test --test judge`.** Expected: 8 passed.

- [x] **Step 6: Write `tests/runner.rs`.** Folders and files run in name order.
  - Folders numbered up to `progress()` are required: print each failure with its path and reason, and exit with 1 if there are any.
  - Then run the next folder and print `next up: <path>: <reason>` for its first failure. If everything passes, print `folder NN passes: set tests/progress to NN`. Neither affects the exit code.
  - A test file with no expectation at all is a failure, which catches typos in the comments.

- [x] **Step 7: Add `hello.nl`:**

```
nailong main() {
    print("hello, dragon")   // expect: hello, dragon
}
```

- [x] **Step 8: Check both modes.** `cargo test` passes and shows `next up: tests/programs/01-expressions/hello.nl`. With `tests/progress` set to `1`, `cargo test` fails. Set it back to `0`.

- [x] **Step 9: Commit** `Add crate skeleton and test runner`.

### Task 2: Test programs 01 to 06

**Files:** Create `.nl` files under `tests/programs/`. One file per bullet for successes; one file per error, since a program stops at its first error.

**Interfaces:** Consumes the comment format from Task 1.

- [ ] **Step 1: `01-expressions`** (only `main`, `print`, `str` and literals)
  - Arithmetic: `1 + 2 * 3` is 7, `(1 + 2) * 3` is 9, `10 - 3 - 2` is 5, `-7 / 2` is -3, `-7 % 2` is -1, `--3` is 3
  - Limits: `9223372036854775807` and `-9223372036854775807 - 1` print correctly
  - Strings: joining, all five escapes, `"é龙"`, `str(12) + "!"`
  - Comparison: `==` and `!=` on each literal type, `1 == "1"` is false, `"a" < "b"`
  - Logic: `not 1 == 2` is true; `false and 1 / 0 == 0` is false and `true or 1 / 0 == 0` is true, so the right side is skipped
  - Newlines: an expression continues after a trailing `+` and inside `( )`
  - `print(nil)` prints `nil`; 100 nested parentheses work; comments and blank lines are ignored
  - Errors: `unexpected` (stray `)`, a chained `1 < 2 < 3`, `()`, and a line starting with `*`), `unexpected end of file`, `unterminated string`, `unknown escape`, `integer too large`, `type error` (`1 + "a"`, `-"a"`, `not 1`, `1 and true`, `1 < "a"`), `integer overflow` (`+`, `-`, `*`, unary `-`, and lowest `/ -1` and `% -1`), `division by zero` (`/` and `%`), `no main function`, `main takes no arguments`
- [ ] **Step 2: `02-variables`**
  - `let`, reuse with `let x = x + 1`, `let` continuing after `=`, and `xiao`, `qi` and `nailongs` as names
  - Errors: `undefined name`, `let` inside an expression (`unexpected`)
- [ ] **Step 3: `03-if`**
  - `if` as a value, `else if`, no `else` gives `nil`, block scope (an inner `let x` leaves the outer `x` alone), empty block gives `nil`, block ending in `let` gives `nil`
  - Errors: `if 1 { }` is a `type error` at the `1`; `else` on its own line is `unexpected`; an inner variable used outside its block is an `undefined name`
- [ ] **Step 4: `04-functions`**
  - Last line is the result, calls before the definition, functions as values, `print(add)` shows `<nailong add>`, locals hide functions and built-ins, `_` repeated as a parameter, `add == 1` is false
  - Errors: `already defined` (function and parameter), `not a function`, `expected 2 arguments, got 1`, `cannot compare functions`, a named function inside a body (`unexpected` at its name)
- [ ] **Step 5: `05-closures`**
  - Captures a variable, keeps its value after `let` reuses the name, returned from a function, called directly as `make(1)(2)`, block body inside call parentheses with its own newlines, `let f = nailong() { 1 }` prints as `<nailong>`
  - Error: a closure calling itself is an `undefined name`
- [ ] **Step 6: `06-recursion`**
  - Factorial of 20 is 2432902008176640000, `fib(15)` is 610, mutual `even`/`odd`, 10,000 nested calls return
  - Error: `nailong f(n) { f(n + 1) }` gives `too much recursion`
- [ ] **Step 7: Check positions.** For every `expect error` with a position, print the source text starting at that line and column. Confirm it begins with what the spec's error table names. Then reread each expected value against the spec.
- [ ] **Step 8: Run `cargo test`, then commit** `Add test programs for expressions through recursion`. Expected: passes, still pointing to folder 01.

### Task 3: Test programs 07 to 12

**Files:** Create `.nl` files under `tests/programs/`, following Task 2's rules.

- [ ] **Step 1: `07-lists`**
  - Literals over several lines, `[1, 2 | [3]]` prints `[1, 2, 3]`, the original list is unchanged, `len`, equality, `["a\n"]` prints `["a\n"]` with the escape showing, building a list by recursion, a list nested 5,000 deep is created and dropped safely
  - `[1, f] == [2, f]` is false
  - Errors: `[1 | 2]` is a `type error` at the `|`, `[f] == [f]` is `cannot compare functions`, `len(1)` is a `type error`, a trailing comma is `unexpected`
- [ ] **Step 2: `08-tuples`**: printing, nesting, equality, `(1, 2) == [1, 2]` is false, `(5)` is 5
- [ ] **Step 3: `09-maps`**
  - `get`, missing key gives `nil`, `put` leaves the original unchanged, repeated key keeps the last value, `len`, equality ignores order, printing sorted across key types (atoms wait for folder 10), tuple and list keys, `10 % 3` still works
  - Errors: a function as a key (literal and `put`) and `get(1, 2)` are each a `type error`
- [ ] **Step 4: `10-atoms`**: printing `:ok`, equality, `:a == "a"` is false, atoms as map keys sorting between integers and strings
- [ ] **Step 5: `11-match`**
  - Every pattern kind, first match wins, nested patterns, `[]`, `[h | t]`, `[a, b | t]`, exact list lengths, block arms, `match` as a value, an arm's names don't leak out
  - The spec's sample program, printing `sum is 7`
  - Errors: `no match` at `match`, a name twice in one pattern (`already defined`), two arms on one line (`unexpected`)
- [ ] **Step 6: `12-dragon-syntax`**
  - The counter program from the project synopsis parses: it prints a line before its first `baobaolong`, then gives `dragons arrive in stage 2` there
  - `xiao   qi` with several spaces works; `xiao` and `qi` on separate lines are two names
  - Errors: running `xiao qi`, `<-` and `self()` each give the stage 2 message at the spec's position
- [ ] **Step 7: Check positions and values** as in Task 2, Step 7.
- [ ] **Step 8: Run `cargo test`, then commit** `Add test programs for lists through dragon syntax`.

### Task 4: Command line and REPL tests

**Files:** Create `tests/cli.rs`, `tests/repl.rs`

**Interfaces:** Consumes `run_nailong` and `progress`. Each test returns early, printing `skipped until progress N`, while progress is too low. Generated files go in `env!("CARGO_TARGET_TMPDIR")`.

- [ ] **Step 1: Write `tests/cli.rs`:**

| Test | From progress | Asserts |
| --- | --- | --- |
| `missing_file_exits_2` | 1 | code 2, stderr not empty |
| `bad_usage_exits_2` | 1 | `nailong run` with no file gives code 2 |
| `invalid_utf8_exits_2` | 1 | a file containing byte `0xFF` gives code 2 |
| `windows_line_endings` | 1 | a CRLF file with `1 / 0` on line 3 reports the right line and column |
| `byte_order_mark_ignored` | 1 | `\u{feff}` before `nailong main() { print(1 / 0) }` reports `1:26` |
| `columns_count_characters` | 1 | `nailong main() { print("é龙" + 1) }` reports `1:29` |
| `deep_nesting_is_an_error` | 1 | 100,000 `(` gives code 1 and `nested too deeply` |

- [ ] **Step 2: Write `tests/repl.rs`,** all from progress 12, piping input and checking stdout exactly:

| Test | Input lines | Stdout |
| --- | --- | --- |
| `shows_results` | `1 + 2`, `"hi"`, `nil` | `3`, `"hi"` |
| `remembers_names` | `let x = 1`, `nailong f() { x }`, `let x = 2`, `f()` | `2` |
| `redefining_updates_callers` | `nailong f() { 1 }`, `nailong g() { f() }`, `nailong f() { 2 }`, `g()` | `2` |
| `continues_open_input` | `(1 +`, `2)` | `3` |
| `survives_errors` | `1 / 0`, `5` | `5`, with `<repl>:1:3: division by zero` on stderr and exit code 0 |

- [ ] **Step 3: Check the tests really run.** `cargo test` passes with progress 0. With progress temporarily at 12, the tests in both files fail. Set it back to 0.
- [ ] **Step 4: Commit** `Add command line and REPL tests`.

### Task 5: CI and fuzzing

**Files:** Create `.github/workflows/ci.yml`, `.github/workflows/fuzz.yml`, `fuzz/Cargo.toml`, `fuzz/fuzz_targets/parse.rs`

- [ ] **Step 1: `ci.yml`** runs `cargo test` on every push, on `ubuntu-latest` and `windows-latest`.
- [ ] **Step 2: Fuzz crate.** `fuzz/Cargo.toml` has an empty `[workspace]` table so the main crate ignores it, depends on `libfuzzer-sys` and `nailong` (path `..`), and defines the binary `parse`. The target takes `&str` and calls `let _ = nailong::parse(source);`.
- [ ] **Step 3: `fuzz.yml`** starts manually (`workflow_dispatch`) on `ubuntu-latest`. It installs nightly and `cargo-fuzz`, runs `cargo +nightly fuzz run parse -- -max_total_time=3600`, and uploads `fuzz/artifacts` on failure. The job limit is 90 minutes.
- [ ] **Step 4: Run `cargo test`, then commit** `Add CI and parser fuzzing`.
- [ ] **Step 5: Ask the owner before pushing.** After the push, confirm CI passes on both systems. GitHub shows the manual fuzz button only once `fuzz.yml` is on `main`.

---

# Part B: the language (owner)

For each milestone:

1. Run `cargo test` and read the `next up` line.
2. Build just enough to pass it. Repeat until the folder passes.
3. Raise the number in `tests/progress`, run `cargo test` again, and commit.

"Read" lists chapters of [Crafting Interpreters](https://craftinginterpreters.com). They use Java, so you'll be translating ideas, not code.

| # | Folder | What you build | Rust you'll meet | Read |
| --- | --- | --- | --- | --- |
| 1 | `01-expressions` | File reading, lexer, expression parser, evaluator, positioned errors, enough of `main` and `print` to run | enums, `match`, `Box`, `Result` and `?`, `char` vs bytes, checked arithmetic | 4 to 7 |
| 2 | `02-variables` | `let`, names, newline rules | `HashMap`, ownership | 8 |
| 3 | `03-if` | Blocks, scopes, `if` | borrowing across scopes | 8, 9 |
| 4 | `04-functions` | Definitions, calls, function values | `Rc` or `Arc` | 10 |
| 5 | `05-closures` | Functions that capture variables | shared ownership | 10, 11 |
| 6 | `06-recursion` | Depth limit | threads and stack size | none |
| 7 | `07-lists` | Lists and `[a \| rest]` | `Vec` or a linked list, `Drop` | none |
| 8 | `08-tuples` | Tuples | slices | none |
| 9 | `09-maps` | Maps and sorted printing | `Ord`, `BTreeMap` | none |
| 10 | `10-atoms` | Atoms | string handling | none |
| 11 | `11-match` | Patterns, shared later by `xiao qi` | recursive functions over enums | none |
| 12 | `12-dragon-syntax` | Two-word keyword, dragon syntax, the REPL | reading stdin, `IsTerminal` | none |

Milestone 1 is by far the biggest. Start with `hello.nl`, then integers, then one operator at a time.

**Stage 1 is done when:**

- [ ] `tests/progress` is 12 and CI passes
- [ ] The one-hour fuzz job finishes with no crash
- [ ] `devlog/stage-1.md` says what you built, which Rust it taught you, and what you'd change
- [ ] You can explain every file without looking anything up
