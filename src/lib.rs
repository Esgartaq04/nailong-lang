//! The Nailong engine: `parse` turns source text into a `Program`, `run` runs it,
//! and `repl` does both for one entry at a time.

mod ast;
mod captures;
mod error;
mod interp;
mod lexer;
mod list;
mod map;
mod parser;
mod repl;
mod scope;
mod value;

pub use ast::Program;
pub use error::Error;

// Only the part of a stack that is actually used takes up memory.

/// The parser limits its nesting, but in a debug build even that limit needs
/// more than the 2 MB an ordinary thread has.
const PARSE_STACK: usize = 16 * 1024 * 1024;

/// Safe to call from a thread with a small stack.
pub fn parse(source: &str) -> Result<Program, Error> {
    with_stack(PARSE_STACK, || parser::Parser::new(source)?.program())
        .unwrap_or_else(|e| Err(no_thread(e)))
}

/// Runs `main`.
pub fn run(program: &Program) -> Result<(), Error> {
    // The interpreter recurses as deeply as the program it runs does.
    with_stack(interp::STACK_SIZE, || interp::run(program)).unwrap_or_else(|e| Err(no_thread(e)))
}

/// The interactive prompt: runs what comes in on stdin until it ends. An `Err`
/// means stdin can't be read, not that a Nailong entry failed.
pub fn repl() -> std::io::Result<()> {
    // One thread for the whole session, with the same stack as `run`.
    with_stack(interp::STACK_SIZE, repl::session)?
}

fn no_thread(error: std::io::Error) -> Error {
    Error::new(error::Pos::START, format!("cannot start a thread: {error}"))
}

/// Does `work` on a new thread with `size` bytes of stack, and waits for it.
fn with_stack<T: Send>(size: usize, work: impl FnOnce() -> T + Send) -> std::io::Result<T> {
    // A scoped thread may borrow from the caller, because it ends before `scope` does.
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .stack_size(size)
            .spawn_scoped(scope, work)?;
        // A panic is an engine bug. Pass it on, so the exit code still shows it.
        Ok(thread
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    })
}
