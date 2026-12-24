//! The variables that can be seen while a program runs.

use std::collections::HashMap;

use crate::value::Value;

struct Variable {
    value: Value,
    /// How many blocks were open when it was bound.
    depth: usize,
}

/// One table for all open blocks, with a note of what to put back when each one
/// ends. Starting a block then costs nothing, however many variables there are.
#[derive(Default)]
pub(crate) struct Variables {
    /// Only the newest variable of each name: nothing can see an older one.
    visible: HashMap<String, Variable>,
    /// Names bound in the open blocks, with what each held before its block.
    replaced: Vec<(String, Option<Variable>)>,
    depth: usize,
    /// True where a name that is not here may be a REPL session's variable: in
    /// a named function and in what is typed at the prompt, not in a closure.
    pub sees_session: bool,
}

impl Variables {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.visible.get(name).map(|variable| &variable.value)
    }

    pub fn bind(&mut self, name: &str, value: Value) {
        // `_` is never bound, so reading it stays an undefined name.
        if name == "_" {
            return;
        }
        let depth = self.depth;
        let old = self
            .visible
            .insert(name.to_string(), Variable { value, depth });
        // A value bound in this same block never comes back, so it is dropped
        // now. Otherwise a long run of `let s = s + "a"` would keep every `s`.
        if old.as_ref().is_none_or(|old| old.depth != depth) {
            self.replaced.push((name.to_string(), old));
        }
    }

    /// Runs `body` as a block: what it binds is gone afterwards, even if it
    /// failed, and the variables it hid are back.
    pub fn scoped<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        let start = self.replaced.len();
        self.depth += 1;
        let result = body(self);
        self.depth -= 1;
        self.restore(start);
        result
    }

    /// Undoes what was bound after the first `start` notes. Not inside `scoped`,
    /// which stays on the stack while a block runs and should be small.
    fn restore(&mut self, start: usize) {
        for (name, old) in self.replaced.drain(start..).rev() {
            match old {
                Some(variable) => self.visible.insert(name, variable),
                None => self.visible.remove(&name),
            };
        }
    }
}
