use std::fmt;
use std::sync::Arc;

use crate::ast::Function;

#[derive(Debug, Clone)]
pub(crate) enum Value {
    Int(i64),
    // `Arc`, not `Rc`: stage 2 sends values between threads.
    Str(Arc<str>),
    Bool(bool),
    Nil,
    /// A top-level function.
    Function(Arc<Function>),
    Builtin(Builtin),
}

/// The functions that come with the language.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Builtin {
    Print,
    Str,
}

impl Builtin {
    pub fn named(name: &str) -> Option<Builtin> {
        match name {
            "print" => Some(Builtin::Print),
            "str" => Some(Builtin::Str),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Builtin::Print => "print",
            Builtin::Str => "str",
        }
    }
}

impl Value {
    /// What `==` says, or `None` for two functions, which can't be compared.
    pub fn equals(&self, other: &Value) -> Option<bool> {
        use Value::*;
        Some(match (self, other) {
            (Function(_) | Builtin(_), Function(_) | Builtin(_)) => return None,
            (Int(left), Int(right)) => left == right,
            (Str(left), Str(right)) => left == right,
            (Bool(left), Bool(right)) => left == right,
            (Nil, Nil) => true,
            // Values of different types are unequal.
            _ => false,
        })
    }
}

/// The text `print` shows.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Int(number) => write!(f, "{number}"),
            Value::Str(text) => f.write_str(text),
            Value::Bool(boolean) => write!(f, "{boolean}"),
            Value::Nil => f.write_str("nil"),
            Value::Function(function) => write!(f, "<nailong {}>", function.name),
            Value::Builtin(builtin) => write!(f, "<nailong {}>", builtin.name()),
        }
    }
}
