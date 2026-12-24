//! Maps, which keep their entries in key order, and what may be a key.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::value::{Value, defer, free};

/// Never changed once it is in a `Value`, where an `Arc` lets clones share it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Map {
    pub entries: BTreeMap<Key, Value>,
}

impl Map {
    /// Moves out the keys and values held, leaving none.
    pub fn take_values(&mut self, pending: &mut Vec<Value>) {
        // Left to itself, a `BTreeMap` would drop each entry where it is.
        for (key, value) in std::mem::take(&mut self.entries) {
            defer(key.0, pending);
            defer(value, pending);
        }
    }
}

impl Drop for Map {
    fn drop(&mut self) {
        let mut pending = Vec::new();
        self.take_values(&mut pending);
        free(pending);
    }
}

/// A value with no function in it, at any depth: only those can be keys.
#[derive(Debug, Clone)]
pub(crate) struct Key(Value);

impl Key {
    /// `None` if `value` is or holds a function.
    pub fn new(value: Value) -> Option<Key> {
        (!holds_function(&value)).then_some(Key(value))
    }

    pub fn value(&self) -> &Value {
        &self.0
    }
}

/// The order of a map's entries. `BTreeMap` finds keys by it.
impl Ord for Key {
    fn cmp(&self, other: &Key) -> Ordering {
        // `None` is for two functions, which keys never hold.
        self.0
            .compare(&other.0, /* keys_first */ false)
            .unwrap_or(Ordering::Equal)
    }
}

// The traits `Ord` requires, all saying what `cmp` says.
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Key) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Key) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Key {}

fn holds_function(value: &Value) -> bool {
    // A stack of its own, as values nest without limit.
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            Value::Function(_) | Value::Closure(_) | Value::Builtin(_) => return true,
            Value::Tuple(tuple) => pending.extend(&tuple.items),
            Value::List(list) => {
                let mut rest = list;
                while let Some((head, tail)) = rest.split() {
                    pending.push(head);
                    rest = tail;
                }
            }
            // Its keys hold none, or they could not be keys.
            Value::Map(map) => pending.extend(map.entries.values()),
            Value::Int(_) | Value::Str(_) | Value::Atom(_) | Value::Bool(_) | Value::Nil => {}
        }
    }
    false
}
