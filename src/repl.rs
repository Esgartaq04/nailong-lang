//! The interactive prompt: reads entries from stdin, runs them, and remembers
//! their names.

use std::collections::HashMap;
use std::io::{self, BufRead, IsTerminal, Write};
use std::sync::Arc;

use crate::ast::{Entry, Expr, Function, Line};
use crate::error::{Error, Pos};
use crate::interp;
use crate::parser::Parser;
use crate::value::Value;

/// Runs entries until the input ends. The thread needs `interp::STACK_SIZE`
/// bytes of stack.
pub(crate) fn run() -> io::Result<()> {
    let mut input = io::stdin().lock();
    // A person wants prompts. A pipe or a file must not get them.
    let prompting = input.is_terminal();
    let mut session = Session::default();
    // The lines so far of the entry being typed.
    let mut entry = String::new();
    loop {
        if prompting {
            show_prompt(if entry.is_empty() { "> " } else { ". " });
        }
        let mut line = Vec::new();
        // An `Err` here is how many bytes were good.
        let text = match input.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => std::str::from_utf8(&line).map_err(|e| e.valid_up_to()),
            // The Windows console converts what is typed, and fails here instead.
            Err(e) if e.kind() == io::ErrorKind::InvalidData => Err(0),
            Err(e) => return Err(e),
        };
        match text {
            Ok(text) => entry.push_str(text),
            Err(good) => {
                let before = String::from_utf8_lossy(line.get(..good).unwrap_or_default());
                let pos = Pos {
                    line: entry.lines().count() + 1,
                    col: before.chars().count() + 1,
                };
                report(&Error::new(pos, "the input is not valid UTF-8"));
                entry.clear();
                continue;
            }
        }
        // shortcut: each new line parses the whole entry again, which takes
        // quadratic time; keep the parser's state if long entries get slow.
        match parse(&entry) {
            // Unfinished: read another line.
            Err(error) if error.input_ended() => continue,
            result => {
                let outcome = result.and_then(|maybe_entry| match maybe_entry {
                    Some(new_entry) => session.enter(new_entry).and_then(|value| show(&value)),
                    None => Ok(()),
                });
                if let Err(error) = outcome {
                    report(&error);
                }
                entry.clear();
            }
        }
    }
    if prompting {
        // So that what comes next doesn't follow the last prompt on its line.
        show_prompt("\n");
    }
    // Only an unfinished entry can be left.
    if let Err(error) = parse(&entry) {
        report(&error);
    }
    Ok(())
}

fn parse(source: &str) -> Result<Option<Entry>, Error> {
    Parser::new(source)?.repl_entry()
}

/// What the entries so far have defined.
#[derive(Default)]
struct Session {
    functions: HashMap<String, Arc<Function>>,
    variables: HashMap<String, Value>,
}

impl Session {
    /// Runs one entry and gives what it came to, which is `nil` for a
    /// definition. One that fails changes nothing.
    fn enter(&mut self, entry: Entry) -> Result<Value, Error> {
        match entry {
            Entry::Function(function) => {
                // The newer of a variable and a function of one name wins.
                self.variables.remove(&function.name);
                self.functions.insert(function.name.clone(), function);
                Ok(Value::Nil)
            }
            Entry::Line(Line::Let { name, value }) => {
                let value = self.evaluate(&value)?;
                // `_` is never bound.
                if name != "_" {
                    self.variables.insert(name, value);
                }
                Ok(Value::Nil)
            }
            Entry::Line(Line::Expr(expr)) => self.evaluate(&expr),
        }
    }

    fn evaluate(&self, expr: &Expr) -> Result<Value, Error> {
        interp::evaluate(&self.functions, &self.variables, expr)
    }
}

/// Prints an entry's result. `nil` prints nothing.
fn show(value: &Value) -> Result<(), Error> {
    if matches!(value, Value::Nil) {
        return Ok(());
    }
    // Not `println!`, which panics if stdout is closed.
    writeln!(io::stdout(), "{}", value.quoted())
        .map_err(|e| Error::new(Pos::START, format!("cannot print: {e}")))
}

fn show_prompt(prompt: &str) {
    let mut output = io::stdout();
    // A closed stdout shows up when a result is printed.
    let _ = write!(output, "{prompt}").and_then(|()| output.flush());
}

fn report(error: &Error) {
    // Not `eprintln!`, which panics if stderr is closed.
    let _ = writeln!(io::stderr(), "<repl>:{error}");
}
