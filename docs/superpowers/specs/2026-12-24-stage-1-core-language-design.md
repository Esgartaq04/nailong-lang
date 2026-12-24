# Nailong stage 1: core language

Status: approved 2026-12-24

Items marked **(my call)** were filled in by Claude and never discussed. Change any of them.

## Why

Nailong is a long-term project for learning Rust and how interpreters work, by building an Erlang-style language whose workers ("dragons") share no memory and talk by messages. The full roadmap has ten stages. This document covers stage 1 only: the core language and a REPL, with no concurrency. Each later stage gets its own design.

## Who does what

**The owner writes the language:** lexer, parser, interpreter, error reporting, REPL and devlog.

**Claude writes what checks it:** test programs, test runner, CI, fuzz harness, `Cargo.toml`, and placeholder `src/main.rs` and `src/lib.rs` files so the crate compiles on day one. After that, `src/` belongs to the owner.

When the owner is stuck, Claude points to a concept or chapter first. It writes engine code only if asked.

## Goals

- Variables, functions, closures, recursion, `if`, `match`, lists, tuples, maps and atoms work.
- `xiao qi` is read as one keyword.
- A REPL evaluates expressions and shows results.
- No Nailong program makes the engine panic or die. Every error shows file, line and column. Running out of memory is the one exception **(my call)**.
- The parser survives an hour of fuzzing.
- CI runs the tests on every push.
- A devlog entry exists, and the owner can explain every file.

## Non-goals

Running dragons, tail calls, floats, loops, `return`, type declarations, modules, map patterns, `match` guards, destructuring in `let`, speed.

## Anti-goals

- Claude writing the parts the owner is here to learn.
- Tests that dictate the engine's internal design.
- Polishing stage 1 after its checklist is ticked.

## Approaches considered

1. **One crate, tested from the outside. Picked.** Tests run the program and compare its output. The internals can change freely, and the same tests can check the stage 3 VM. Failures don't say which internal part is wrong.
2. **One crate, with Claude's tests for each internal part.** Failures are more precise, but Claude would have to choose the token types and syntax tree.
3. **Several crates from the start.** Clean boundaries, but more to manage while learning Rust's basics. Splitting later is easy.

## The language

```
nailong sum(list) {
    match list {
        []      -> 0
        [h | t] -> h + sum(t)
    }
}

nailong main() {
    let add = nailong(a, b) { a + b }
    let ages = %{"ana" => 31, :bo => 7}
    let reply = (:ok, sum([1, 2, 3]))

    match reply {
        (:ok, n) -> print("sum is " + str(add(n, 1)))   // sum is 7
        _        -> print("no")
    }
}
```

### Agreed rules

- `nailong` defines a function, `baobaolong` spawns a dragon, `xiao qi` receives a message.
- Newlines end statements. There are no semicolons.
- Everything is an expression. A block's value is its last line.
- There are no loops. Repetition is recursion.
- `let` can reuse a name. This makes a new variable; the old value never changes.
- `match` and `xiao qi` share one arm syntax.
- Values are integers (64-bit), strings (UTF-8), `true`/`false`, atoms, lists, tuples, maps, functions and `nil`.
- A program runs `main()`.
- Dragon syntax parses in stage 1, but running it gives the error `dragons arrive in stage 2`.

### Details (all my call)

**Words**
- Names use ASCII letters, digits and `_`, and don't start with a digit. An atom is `:` followed directly by a name.
- Keywords: `nailong`, `baobaolong`, `xiao qi`, `let`, `if`, `else`, `match`, `true`, `false`, `nil`, `and`, `or`, `not`.
- `xiao qi` is `xiao`, then one or more spaces or tabs, then `qi`. Either word on its own is an ordinary name.
- Comments run from `//` to the end of the line.
- Strings use double quotes, stay on one line, and support `\n`, `\t`, `\r`, `\\` and `\"`. Any other escape is an error.
- An integer literal above 9223372036854775807 is an error.

**Newlines**
- Windows (CRLF) and Unix (LF) line endings both count as one newline.
- A newline does not end a statement inside `(`, `[` or `%{`, or after a binary operator, `,`, `=`, `=>`, `->`, `<-` or `|`.
- Inside a `{ }` block, newlines count again, even if the block sits inside parentheses.
- A line that starts with an operator does not continue the previous line. `else` goes on the same line as the closing `}`.

**Operators, loosest first**
1. `<-`
2. `or`
3. `and`
4. `not`
5. `==` `!=` `<` `<=` `>` `>=` (can't be chained)
6. `+` `-`
7. `*` `/` `%`
8. unary `-`
9. calls

- `baobaolong` is followed by a function call, as in `baobaolong counter(0)`.
- `+` adds two integers or joins two strings. Other arithmetic takes integers only.
- `/` rounds toward zero, and `%` takes the sign of the left side.
- `and`, `or`, `not` and `if` conditions accept only `true` or `false`. `and` and `or` skip the right side when they can.
- `==` compares contents. Values of different types are unequal, so `f == 1` is `false`. Comparing a function with a function is an error. Collections compare item by item, left to right, and stop at the first difference: `[1, f] == [2, f]` is `false`, but `[f] == [f]` is an error. Maps with different keys are unequal; otherwise their values compare in key order.
- `<` and its relatives compare two integers or two strings (by bytes).

**Functions**
- Named functions exist only at the top level and can call each other in any order. Defining one name twice is an error.
- Inside a function, use `let f = nailong(x) { ... }`. It captures the variables visible at that point, so it can't refer to itself.
- `main` takes no parameters.
- `_` works as a parameter name that is ignored, and can repeat. It can't be read as a variable.
- Local names hide top-level functions, which hide built-ins.
- An undefined name is an error when the line runs. Checking earlier is also allowed.

**Blocks, `if` and `match`**
- Blocks appear only as the body of a function, `if`, `else` or arm. Variables last until the end of their block.
- `let` is allowed only as a line in a block or in the REPL, not inside another expression.
- An empty block, or one ending in `let`, gives `nil`. So does an `if` without `else` when the condition is false. `else if` works.
- Each arm is `pattern -> expression` or `pattern -> { block }`, on its own line. The first matching arm wins. If none match, it's an error.
- Patterns are integers (including negative), strings, booleans, `nil`, atoms, `_`, names, tuples and lists. A name always binds, and can't appear twice in one pattern.

**Collections**
- Lists: `[]`, `[1, 2]`, and `[1, 2 | rest]`, which puts items in front of an existing list. All three also work as patterns. The part after `|` must be a list.
- Tuples have at least two items. `(x)` is just `x`, and `()` is an error.
- Maps: `%{}` or `%{key => value}`. A repeated key keeps the last value. Keys can be anything that doesn't contain a function.
- No trailing commas.

**Built-ins**

| Call | Result |
| --- | --- |
| `print(x)` | Prints `x` and a newline, gives `nil` |
| `str(x)` | The text `print` would show |
| `len(x)` | Characters in a string (Unicode scalar values), or items in a list or map |
| `get(map, key)` | The value, or `nil` if missing |
| `put(map, key, value)` | A new map with that entry |
| `self()` | The stage 2 error |

**Printing**
- A string prints as its bare text. Inside a collection it prints quoted and escaped: `["hi", :ok]`.
- Collections print as they are written: `(1, 2)`, `%{"a" => 1, "b" => 2}`.
- Map entries print sorted by key: `nil`, `false`, `true`, integers, atoms, strings, tuples, lists. Tuples and lists compare item by item, and a shorter one comes first if it matches the start of a longer one.
- Top-level functions print as `<nailong sum>`. Functions made inside other code always print as `<nailong>`, even when stored with `let`.

## Errors (my call)

The program stops at its first error and prints `file:line:col: message` to stderr. The file is the path as given. Lines and columns start at 1, and columns count characters.

| Problem | Message contains | Position |
| --- | --- | --- |
| Wrong syntax | `unexpected` | The unexpected token |
| File ends too soon | `unexpected end of file` | Not tested |
| Unfinished string | `unterminated string` | Opening quote |
| Unknown escape | `unknown escape` | The backslash |
| Literal too large | `integer too large` | The literal |
| Repeated function, parameter or pattern name | `already defined` | The second one |
| No `main` | `no main function` | Not tested |
| `main` has parameters | `main takes no arguments` | The name `main` |
| Undefined name | `undefined name` | The name |
| Wrong type for an operator | `type error` | The operator |
| Non-boolean `if` condition | `type error` | Start of the condition |
| Wrong type passed to a built-in | `type error` | Start of the call |
| Non-list after `\|` | `type error` | The `\|` |
| Function used in a map key | `type error` | Start of the key, or of the `put`/`get` call |
| Comparing functions | `cannot compare functions` | The operator |
| Integer overflow | `integer overflow` | The operator |
| Dividing by zero, with `/` or `%` | `division by zero` | The operator |
| Calling a non-function | `not a function` | Start of the call |
| Wrong number of arguments | `expected N arguments, got M` | Start of the call |
| No arm matches | `no match` | The word `match` |
| Running dragon syntax | `dragons arrive in stage 2` | `baobaolong`, `xiao qi`, `<-` or `self` |
| Recursion too deep | `too much recursion` | Not tested |
| Source nested too deeply | `nested too deeply` | Not tested |

Exit codes: 0 for success, 1 for a Nailong error, 2 for bad command-line use or an unreadable file. A Rust panic exits with 101, so tests can tell it apart.

## Command line and REPL (my call)

- `nailong run file.nl` runs a program. `nailong` alone opens the REPL.
- The REPL accepts expressions, `let` and named functions, and remembers them. Redefining a function is allowed here, and functions that already call it use the new version.
- Named functions can use the session's `let` variables, and see the latest value. Closures keep the value they captured, as usual.
- Line numbers restart at 1 for each entry.
- It prints each result as it would appear inside a collection, and prints nothing for `nil`.
- It keeps reading lines while a bracket is open or the line can't be finished yet.
- An error is shown with the file name `<repl>`, and the session continues.
- End of input (Ctrl-Z then Enter on Windows, Ctrl-D elsewhere) exits. The prompt appears only when input comes from a terminal, so tests can pipe input in.

## Project layout

```
Cargo.toml              one crate, no dependencies
src/                    the owner's
tests/runner.rs         runs the .nl tests
tests/repl.rs           a few piped REPL sessions
tests/progress          number of the last finished folder, starts at 0
tests/programs/NN-name/ the test programs
fuzz/                   calls nailong::parse
.github/workflows/      CI
devlog/stage-1.md       the owner's
```

The library must expose one function: `nailong::parse(source: &str) -> Result<_, _>`. The two types are the owner's choice.

### Test programs

Expected output sits in comments, in order, one per printed line:

```
print(1 + 2)   // expect: 3
print(1 / 0)   // expect error: 2:13: division by zero
```

The position is left out where the table says "Not tested". A test with no expected error must exit with 0; one with an expected error must exit with 1.

Folders, in build order: `01-expressions`, `02-variables`, `03-if`, `04-functions`, `05-closures`, `06-recursion`, `07-lists`, `08-tuples`, `09-maps`, `10-atoms`, `11-match`, `12-dragon-syntax`. Each includes its own error cases and uses only features from its own and earlier folders. Since every program needs `main`, folder 01 also needs just enough parsing for `nailong main() { ... }` and one-argument `print` and `str` calls.

### Test runner

- `cargo test` requires every folder up to the number in `tests/progress` to pass.
- It also runs the next folder and names its first failing test as "next up", without failing the build. The owner raises the number when a folder passes.
- It uses its own `main` (`harness = false`) so this output is always visible.
- Each test is stopped after 10 seconds and counted as failed.
- REPL tests are required once progress reaches 12.

### CI

- Every push runs `cargo test` on Linux and Windows.
- A manually started Linux job fuzzes the parser for an hour. `cargo-fuzz` needs nightly Rust, which only that job uses.

## Known traps

- **Rust's stack.** A tree-walking interpreter uses Rust's own call stack, and overflowing it kills the process with no error. The engine needs a depth limit. At least 10,000 nested Nailong calls must work, which probably means running the interpreter on a thread with a large stack.
- **Nested source.** Thousands of `(` can overflow the parser the same way. It needs its own limit, and must accept at least 100 levels.
- **Nested values.** Printing, comparing or freeing a very deeply nested value can also overflow the stack.
- **Integer math.** `i64` overflow panics in debug builds, and so does the lowest integer divided by -1.
- **Looking ahead to stage 2.** Dragons will run on separate threads. Values built on `Rc` can't cross threads; `Arc` can.

How to handle each one is up to the owner.

## Known risk

Until the interpreter exists, the test programs can't be run, so some expected outputs may be wrong. If a test disagrees with this document, this document wins and the test gets fixed.

## Left to the builder

Everything inside `src/`: token types, syntax tree, module layout, parsing technique, environments, value representation, and the exact wording around the required error text. Also the exact set of test programs, as long as every rule and error above is covered.
