use std::fmt;

/// A place in the source. Both numbers start at 1 and `col` counts characters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pos {
    pub line: usize,
    pub col: usize,
}

impl Pos {
    /// Also used for errors that belong to no particular place.
    pub const START: Pos = Pos { line: 1, col: 1 };
}

/// The message for source that stops too soon, and for nothing else.
const END_OF_INPUT: &str = "unexpected end of file";

/// What `parse` and `run` report. It prints as `line:col: message`.
#[derive(Debug)]
pub struct Error {
    pos: Pos,
    message: String,
}

impl Error {
    pub(crate) fn new(pos: Pos, message: impl Into<String>) -> Error {
        Error {
            pos,
            message: message.into(),
        }
    }

    pub(crate) fn end_of_input(pos: Pos) -> Error {
        Error::new(pos, END_OF_INPUT)
    }

    /// Whether the only thing wrong is that the source ended, so that more of it
    /// could help. Told by the message, because a field would make every `Result`
    /// bigger and so allow less recursion.
    pub(crate) fn input_ended(&self) -> bool {
        self.message == END_OF_INPUT
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.pos.line, self.pos.col, self.message)
    }
}
