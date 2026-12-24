use std::fmt;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Int(i64),
    // `Arc`, not `Rc`: stage 2 sends values between threads.
    Str(Arc<str>),
    Bool(bool),
    Nil,
}

/// The text `print` shows.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Int(number) => write!(f, "{number}"),
            Value::Str(text) => f.write_str(text),
            Value::Bool(boolean) => write!(f, "{boolean}"),
            Value::Nil => f.write_str("nil"),
        }
    }
}
