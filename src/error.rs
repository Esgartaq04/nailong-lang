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
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.pos.line, self.pos.col, self.message)
    }
}
