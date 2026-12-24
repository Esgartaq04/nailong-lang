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
    /// A function made inside other code.
    Closure(Arc<Closure>),
    Builtin(Builtin),
}

#[derive(Debug)]
pub(crate) struct Closure {
    pub function: Arc<Function>,
    /// The variables it took when it was made.
    pub captured: Vec<(Arc<str>, Value)>,
}

impl Closure {
    /// Moves out the values held, leaving none.
    fn take_values(&mut self) -> impl Iterator<Item = Value> {
        self.captured.drain(..).map(|(_, value)| value)
    }
}

impl Drop for Closure {
    fn drop(&mut self) {
        free(self.take_values().collect());
    }
}

/// Frees values that may hold other values. Dropping them one inside another
/// would take some stack per level, and a program can nest them without limit,
/// so what each one holds is moved to a list and freed from there.
fn free(mut pending: Vec<Value>) {
    while let Some(value) = pending.pop() {
        // `into_inner` gives nothing while something else still holds the value.
        if let Value::Closure(closure) = value
            && let Some(mut closure) = Arc::into_inner(closure)
        {
            pending.extend(closure.take_values());
            // It is dropped here, empty, so its own `drop` goes no deeper.
        }
    }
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
            (Function(_) | Closure(_) | Builtin(_), Function(_) | Closure(_) | Builtin(_)) => {
                return None;
            }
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
            Value::Closure(_) => f.write_str("<nailong>"),
            Value::Builtin(builtin) => write!(f, "<nailong {}>", builtin.name()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;
    use crate::error::Pos;

    // A stack overflow here would abort the whole test run.
    #[test]
    fn a_long_chain_of_closures_is_freed_on_a_small_stack() {
        let free_a_chain = || {
            let function = Arc::new(Function {
                name: String::new(),
                name_pos: Pos::START,
                params: Vec::new(),
                captures: Vec::new(),
                body: Vec::new(),
            });
            let mut chain = Value::Nil;
            for _ in 0..1_000_000 {
                // Each link holds the one before twice, so it is shared.
                chain = Value::Closure(Arc::new(Closure {
                    function: function.clone(),
                    captured: vec![("a".into(), chain.clone()), ("b".into(), chain)],
                }));
            }
            drop(chain);
            // Every link let go of the function, so every link was freed.
            assert_eq!(Arc::strong_count(&function), 1);
        };
        thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(free_a_chain)
            .expect("thread starts")
            .join()
            .expect("the chain is freed");
    }
}
