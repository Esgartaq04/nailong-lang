use std::cmp::Ordering;
use std::collections::btree_map;
use std::fmt::{self, Write};
use std::sync::Arc;

use crate::ast::Function;
use crate::list::List;
use crate::map::{Key, Map};

#[derive(Debug, Clone)]
pub(crate) enum Value {
    Int(i64),
    // `Arc`, not `Rc`: stage 2 sends values between threads.
    Str(Arc<str>),
    /// The name, without the `:`.
    Atom(Arc<str>),
    Bool(bool),
    Nil,
    Tuple(Arc<Tuple>),
    List(List),
    /// Behind an `Arc`, so that cloning a map copies no entries.
    Map(Arc<Map>),
    /// A top-level function.
    Function(Arc<Function>),
    /// A function made inside other code.
    Closure(Arc<Closure>),
    Builtin(Builtin),
}

/// Behind an `Arc`, so that cloning a tuple copies no items.
#[derive(Debug)]
pub(crate) struct Tuple {
    pub items: Vec<Value>,
}

impl Tuple {
    /// Moves out the values held, leaving none.
    fn take_values(&mut self, pending: &mut Vec<Value>) {
        for value in self.items.drain(..) {
            defer(value, pending);
        }
    }
}

impl Drop for Tuple {
    fn drop(&mut self) {
        let mut pending = Vec::new();
        self.take_values(&mut pending);
        free(pending);
    }
}

#[derive(Debug)]
pub(crate) struct Closure {
    pub function: Arc<Function>,
    /// The variables it took when it was made.
    pub captured: Vec<(Arc<str>, Value)>,
}

impl Closure {
    /// Moves out the values held, leaving none.
    fn take_values(&mut self, pending: &mut Vec<Value>) {
        for (_, value) in self.captured.drain(..) {
            defer(value, pending);
        }
    }
}

impl Drop for Closure {
    fn drop(&mut self) {
        let mut pending = Vec::new();
        self.take_values(&mut pending);
        free(pending);
    }
}

/// Puts `value` on `free`'s list if dropping it here could go deeper. Anything
/// else is dropped at once, so an emptied holder allocates nothing.
pub(crate) fn defer(value: Value, pending: &mut Vec<Value>) {
    // No `_` arm, here or in `free`: a new kind of value has to be placed.
    match &value {
        Value::List(list) if list.len() == 0 => {}
        Value::Closure(_) | Value::Tuple(_) | Value::List(_) | Value::Map(_) => pending.push(value),
        Value::Int(_)
        | Value::Str(_)
        | Value::Atom(_)
        | Value::Bool(_)
        | Value::Nil
        | Value::Function(_)
        | Value::Builtin(_) => {}
    }
}

/// Frees values that may hold other values. Dropping them one inside another
/// would take some stack per level, and a program can nest them without limit,
/// so what each one holds is moved to a list and freed from there.
pub(crate) fn free(mut pending: Vec<Value>) {
    while let Some(value) = pending.pop() {
        // `into_inner` gives nothing while something else still holds the value.
        // What it does give is emptied before it is dropped.
        match value {
            Value::Closure(closure) => {
                if let Some(mut closure) = Arc::into_inner(closure) {
                    closure.take_values(&mut pending);
                }
            }
            Value::Tuple(tuple) => {
                if let Some(mut tuple) = Arc::into_inner(tuple) {
                    tuple.take_values(&mut pending);
                }
            }
            Value::List(list) => list.take_apart(&mut pending),
            Value::Map(map) => {
                if let Some(mut map) = Arc::into_inner(map) {
                    map.take_values(&mut pending);
                }
            }
            Value::Int(_)
            | Value::Str(_)
            | Value::Atom(_)
            | Value::Bool(_)
            | Value::Nil
            | Value::Function(_)
            | Value::Builtin(_) => {}
        }
    }
}

/// The functions that come with the language.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Builtin {
    Print,
    Str,
    Len,
    Get,
    Put,
    /// `self`, which can't be a variant's name in Rust.
    Myself,
}

impl Builtin {
    pub fn named(name: &str) -> Option<Builtin> {
        match name {
            "print" => Some(Builtin::Print),
            "str" => Some(Builtin::Str),
            "len" => Some(Builtin::Len),
            "get" => Some(Builtin::Get),
            "put" => Some(Builtin::Put),
            "self" => Some(Builtin::Myself),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Builtin::Print => "print",
            Builtin::Str => "str",
            Builtin::Len => "len",
            Builtin::Get => "get",
            Builtin::Put => "put",
            Builtin::Myself => "self",
        }
    }
}

/// What is left of a map, in key order.
type Entries<'a> = btree_map::Iter<'a, Key, Value>;

/// Two things still to be compared.
enum Pair<'a> {
    Values(&'a Value, &'a Value),
    /// What is left of two tuples.
    Items(&'a [Value], &'a [Value]),
    /// What is left of two lists.
    Rests(&'a List, &'a List),
    /// What is left of two maps.
    Entries(Entries<'a>, Entries<'a>),
}

impl Value {
    /// What `==` says, or `None` if it comes to two functions, which can't be
    /// compared.
    pub fn equals(&self, other: &Value) -> Option<bool> {
        self.compare(other, true).map(Ordering::is_eq)
    }

    /// Walks two values side by side, from the left, up to the first
    /// difference, and says which comes first in the order of map keys. `None`
    /// is for reaching two functions.
    ///
    /// `==` and the key order are this one walk, so that they can't disagree
    /// about what is equal. They differ only in `keys_first`: for `==`, maps
    /// with different keys are unequal before any of their values are looked at,
    /// while the key order goes entry by entry.
    pub fn compare(&self, other: &Value, keys_first: bool) -> Option<Ordering> {
        use Value::*;
        // A stack of its own, the next pair last, as values nest without limit.
        let mut pending = vec![Pair::Values(self, other)];
        while let Some(pair) = pending.pop() {
            let order = match pair {
                Pair::Values(left, right) => match (left, right) {
                    (
                        Function(_) | Closure(_) | Builtin(_),
                        Function(_) | Closure(_) | Builtin(_),
                    ) => return None,
                    (Int(left), Int(right)) => left.cmp(right),
                    // By bytes.
                    (Str(left), Str(right)) | (Atom(left), Atom(right)) => left.cmp(right),
                    (Bool(left), Bool(right)) => left.cmp(right),
                    (Nil, Nil) => Ordering::Equal,
                    (Tuple(left), Tuple(right)) => {
                        pending.push(Pair::Items(&left.items, &right.items));
                        Ordering::Equal
                    }
                    (List(left), List(right)) => {
                        pending.push(Pair::Rests(left, right));
                        Ordering::Equal
                    }
                    (Map(left), Map(right)) => {
                        pending.push(Pair::Entries(left.entries.iter(), right.entries.iter()));
                        if keys_first {
                            left.entries.keys().cmp(right.entries.keys())
                        } else {
                            Ordering::Equal
                        }
                    }
                    // Values of different types. The left kinds are all named,
                    // so that a new one can't end up here unnoticed.
                    (
                        Int(_) | Str(_) | Atom(_) | Bool(_) | Nil | Tuple(_) | List(_) | Map(_)
                        | Function(_) | Closure(_) | Builtin(_),
                        _,
                    ) => left.rank().cmp(&right.rank()),
                },
                // Lengths aren't compared first: `[f] == [f, f]` is an error, and
                // so is the same with tuples. When one side runs out, it is the
                // shorter one and comes first.
                Pair::Items(left, right) => match (left.split_first(), right.split_first()) {
                    (Some((left, lefts)), Some((right, rights))) => {
                        pending.push(Pair::Items(lefts, rights));
                        pending.push(Pair::Values(left, right));
                        Ordering::Equal
                    }
                    (left, right) => left.is_some().cmp(&right.is_some()),
                },
                Pair::Rests(left, right) => match (left.split(), right.split()) {
                    (Some((left, lefts)), Some((right, rights))) => {
                        pending.push(Pair::Rests(lefts, rights));
                        pending.push(Pair::Values(left, right));
                        Ordering::Equal
                    }
                    (left, right) => left.is_some().cmp(&right.is_some()),
                },
                Pair::Entries(mut lefts, mut rights) => match (lefts.next(), rights.next()) {
                    (Some((left_key, left)), Some((right_key, right))) => {
                        pending.push(Pair::Entries(lefts, rights));
                        pending.push(Pair::Values(left, right));
                        // With `keys_first` they are known to be equal.
                        if !keys_first {
                            pending.push(Pair::Values(left_key.value(), right_key.value()));
                        }
                        Ordering::Equal
                    }
                    (left, right) => left.is_some().cmp(&right.is_some()),
                },
            };
            if order.is_ne() {
                return Some(order);
            }
        }
        Some(Ordering::Equal)
    }

    /// The value as it looks inside a collection, where a string has quotes.
    pub fn quoted(&self) -> impl fmt::Display {
        fmt::from_fn(|f| write_item(f, self))
    }

    /// Where its type comes in the order of map keys.
    fn rank(&self) -> u8 {
        match self {
            Value::Nil => 0,
            Value::Bool(_) => 1,
            Value::Int(_) => 2,
            Value::Atom(_) => 3,
            Value::Str(_) => 4,
            Value::Tuple(_) => 5,
            Value::List(_) => 6,
            Value::Map(_) => 7,
            // Never in a key.
            Value::Function(_) | Value::Closure(_) | Value::Builtin(_) => 8,
        }
    }
}

/// The text `print` shows.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            // Bare only by itself: inside a collection a string is quoted.
            Value::Str(text) => f.write_str(text),
            _ => write_item(f, self),
        }
    }
}

/// Something still to be printed.
enum Piece<'a> {
    Value(&'a Value),
    /// What is left of a tuple after an item.
    Items(&'a [Value]),
    /// What is left of a list after an item.
    Rest(&'a List),
    /// The value of a map entry, after its key.
    Arrow(&'a Value),
    /// What is left of a map after an entry.
    Entries(Entries<'a>),
}

/// Writes a value as it looks inside a collection.
fn write_item(f: &mut fmt::Formatter, value: &Value) -> fmt::Result {
    // A stack of its own, the next piece last, as values nest without limit.
    let mut pending = vec![Piece::Value(value)];
    while let Some(piece) = pending.pop() {
        match piece {
            Piece::Value(value) => match value {
                Value::Int(number) => write!(f, "{number}")?,
                Value::Str(text) => write_quoted(f, text)?,
                Value::Atom(name) => write!(f, ":{name}")?,
                Value::Bool(boolean) => write!(f, "{boolean}")?,
                Value::Nil => f.write_str("nil")?,
                Value::Tuple(tuple) => {
                    f.write_str("(")?;
                    // A tuple is never empty.
                    if let Some((first, others)) = tuple.items.split_first() {
                        pending.push(Piece::Items(others));
                        pending.push(Piece::Value(first));
                    }
                }
                Value::List(list) => {
                    f.write_str("[")?;
                    match list.split() {
                        Some((head, tail)) => {
                            pending.push(Piece::Rest(tail));
                            pending.push(Piece::Value(head));
                        }
                        None => f.write_str("]")?,
                    }
                }
                Value::Map(map) => {
                    f.write_str("%{")?;
                    let mut entries = map.entries.iter();
                    match entries.next() {
                        Some((key, value)) => {
                            pending.push(Piece::Entries(entries));
                            pending.push(Piece::Arrow(value));
                            pending.push(Piece::Value(key.value()));
                        }
                        None => f.write_str("}")?,
                    }
                }
                Value::Function(function) => write!(f, "<nailong {}>", function.name)?,
                Value::Closure(_) => f.write_str("<nailong>")?,
                Value::Builtin(builtin) => write!(f, "<nailong {}>", builtin.name())?,
            },
            Piece::Items(items) => match items.split_first() {
                Some((first, others)) => {
                    f.write_str(", ")?;
                    pending.push(Piece::Items(others));
                    pending.push(Piece::Value(first));
                }
                None => f.write_str(")")?,
            },
            Piece::Rest(list) => match list.split() {
                Some((head, tail)) => {
                    f.write_str(", ")?;
                    pending.push(Piece::Rest(tail));
                    pending.push(Piece::Value(head));
                }
                None => f.write_str("]")?,
            },
            Piece::Arrow(value) => {
                f.write_str(" => ")?;
                pending.push(Piece::Value(value));
            }
            Piece::Entries(mut entries) => match entries.next() {
                Some((key, value)) => {
                    f.write_str(", ")?;
                    pending.push(Piece::Entries(entries));
                    pending.push(Piece::Arrow(value));
                    pending.push(Piece::Value(key.value()));
                }
                None => f.write_str("}")?,
            },
        }
    }
    Ok(())
}

/// A string as it would be written in source, with the language's escapes only.
fn write_quoted(f: &mut fmt::Formatter, text: &str) -> fmt::Result {
    f.write_char('"')?;
    for c in text.chars() {
        match c {
            '\n' => f.write_str("\\n")?,
            '\t' => f.write_str("\\t")?,
            '\r' => f.write_str("\\r")?,
            '\\' => f.write_str("\\\\")?,
            '"' => f.write_str("\\\"")?,
            _ => f.write_char(c)?,
        }
    }
    f.write_char('"')
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;
    use crate::error::Pos;

    const MANY: usize = 1_000_000;

    /// A stack overflow here would abort the whole test run.
    fn on_a_small_stack(test: fn()) {
        thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(test)
            .expect("thread starts")
            .join()
            .expect("the test passes");
    }

    fn function() -> Arc<Function> {
        Arc::new(Function {
            name: String::new(),
            name_pos: Pos::START,
            params: Vec::new(),
            captures: Vec::new(),
            body: Vec::new(),
        })
    }

    fn closure(function: &Arc<Function>, captured: Vec<(Arc<str>, Value)>) -> Value {
        Value::Closure(Arc::new(Closure {
            function: function.clone(),
            captured,
        }))
    }

    fn tuple<const N: usize>(items: [Value; N]) -> Value {
        let items = items.into();
        Value::Tuple(Arc::new(Tuple { items }))
    }

    fn list<const N: usize>(items: [Value; N]) -> Value {
        let items = items.into_iter().rev();
        Value::List(items.fold(List::default(), List::prepend))
    }

    fn map<const N: usize>(entries: [(Value, Value); N]) -> Value {
        let entries = entries.map(|(key, value)| (Key::new(key).expect("no function"), value));
        Value::Map(Arc::new(Map {
            entries: entries.into(),
        }))
    }

    /// Fewer than `MANY`, as a map takes more memory, and still far more levels
    /// than a small stack could follow one call each.
    const MANY_MAPS: usize = MANY / 10;

    /// Maps one inside another, as the value and as the key.
    const AS_VALUE: fn(Value) -> Value =
        |bottom| (0..MANY_MAPS).fold(bottom, |inner, _| map([(Value::Nil, inner)]));
    const AS_KEY: fn(Value) -> Value =
        |bottom| (0..MANY_MAPS).fold(bottom, |inner, _| map([(inner, Value::Nil)]));

    /// `MANY` items, each a clone of `item`, in front of `[last]`.
    fn long(item: &Value, last: Value) -> Value {
        let mut chain = List::default().prepend(last);
        for _ in 0..MANY {
            chain = chain.prepend(item.clone());
        }
        Value::List(chain)
    }

    /// `[[[..bottom..]]]`, `MANY` deep.
    fn deep(bottom: Value) -> Value {
        (0..MANY).fold(bottom, |inner, _| list([inner]))
    }

    #[test]
    fn a_long_chain_of_closures_is_freed_on_a_small_stack() {
        on_a_small_stack(|| {
            let function = function();
            let mut chain = Value::Nil;
            for _ in 0..MANY {
                // Each link holds the one before twice, so it is shared.
                let captured = vec![("a".into(), chain.clone()), ("b".into(), chain)];
                chain = closure(&function, captured);
            }
            drop(chain);
            // Every link let go of the function, so every link was freed.
            assert_eq!(Arc::strong_count(&function), 1);
        });
    }

    // Each link taken apart drops an empty tail, which must not allocate.
    #[test]
    fn an_empty_list_is_not_put_on_the_free_list() {
        let mut pending = Vec::new();
        defer(Value::List(List::default()), &mut pending);
        assert!(pending.is_empty());
    }

    #[test]
    fn long_and_deep_values_are_freed_on_a_small_stack() {
        on_a_small_stack(|| {
            let text: Arc<str> = "x".into();
            let item = Value::Str(text.clone());
            drop(long(&item, item.clone()));
            drop(deep(item.clone()));
            // Maps and nothing else, which `free` reaches only from the outer
            // map's own `drop`.
            drop(AS_VALUE(item.clone()));
            drop(AS_KEY(item.clone()));
            // Lists, tuples, closures and maps, one inside another. One level in
            // six is held twice, so it is shared.
            let function = function();
            let mut chain = item.clone();
            for level in 0..MANY {
                chain = match level % 6 {
                    0 => list([chain.clone(), chain]),
                    // Nested as the second item.
                    1 => list([Value::Nil, chain]),
                    2 => tuple([chain, Value::Nil]),
                    3 => tuple([Value::Nil, chain]),
                    4 => map([(Value::Nil, chain)]),
                    _ => closure(&function, vec![("a".into(), chain)]),
                };
            }
            drop(chain);
            // As keys, where no closure can be.
            let mut chain = item;
            for level in 0..MANY_MAPS {
                chain = match level % 4 {
                    0 => map([(chain, Value::Nil)]),
                    1 => list([chain]),
                    2 => tuple([chain, Value::Nil]),
                    _ => map([(Value::Nil, chain.clone()), (chain, Value::Nil)]),
                };
            }
            drop(chain);
            assert_eq!(Arc::strong_count(&text), 1);
            assert_eq!(Arc::strong_count(&function), 1);
        });
    }

    #[test]
    fn long_and_deep_lists_are_printed_on_a_small_stack() {
        on_a_small_stack(|| {
            let long = long(&Value::Nil, Value::Nil).to_string();
            assert_eq!(long, format!("[{}nil]", "nil, ".repeat(MANY)));
            let deep = deep(Value::Nil).to_string();
            let (open, close) = ("[".repeat(MANY), "]".repeat(MANY));
            assert_eq!(deep, format!("{open}nil{close}"));
        });
    }

    #[test]
    fn long_and_deep_tuples_are_printed_and_compared_on_a_small_stack() {
        on_a_small_stack(|| {
            // Nested as the first item, and as the last.
            let first: fn(Value) -> Value =
                |bottom| (0..MANY).fold(bottom, |inner, _| tuple([inner, Value::Nil]));
            let last: fn(Value) -> Value =
                |bottom| (0..MANY).fold(bottom, |inner, _| tuple([Value::Nil, inner]));
            let (open, close) = ("(".repeat(MANY), ", nil)".repeat(MANY));
            assert_eq!(first(Value::Nil).to_string(), format!("{open}nil{close}"));
            let (open, close) = ("(nil, ".repeat(MANY), ")".repeat(MANY));
            assert_eq!(last(Value::Nil).to_string(), format!("{open}nil{close}"));
            for deep in [first, last] {
                let a = deep(Value::Int(0));
                assert_eq!(a.equals(&deep(Value::Int(0))), Some(true));
                assert_eq!(a.equals(&deep(Value::Int(1))), Some(false));
                let builtin = Value::Builtin(Builtin::Len);
                assert_eq!(deep(builtin.clone()).equals(&deep(builtin)), None);
            }
            // One flat tuple, with the difference at the far end.
            let long = |end| {
                let items = std::iter::repeat_n(Value::Nil, MANY).chain([end]).collect();
                Value::Tuple(Arc::new(Tuple { items }))
            };
            let a = long(Value::Int(0));
            assert_eq!(a.to_string(), format!("({}0)", "nil, ".repeat(MANY)));
            assert_eq!(a.equals(&long(Value::Int(0))), Some(true));
            assert_eq!(a.equals(&long(Value::Int(1))), Some(false));
        });
    }

    #[test]
    fn deep_maps_are_printed_compared_and_ordered_on_a_small_stack() {
        on_a_small_stack(|| {
            let (zero, one) = (|| Value::Int(0), || Value::Int(1));
            let (open, close) = ("%{nil => ".repeat(MANY_MAPS), "}".repeat(MANY_MAPS));
            assert_eq!(AS_VALUE(zero()).to_string(), format!("{open}0{close}"));
            let (open, close) = ("%{".repeat(MANY_MAPS), " => nil}".repeat(MANY_MAPS));
            assert_eq!(AS_KEY(zero()).to_string(), format!("{open}0{close}"));
            for deep in [AS_VALUE, AS_KEY] {
                let a = deep(zero());
                assert_eq!(a.equals(&deep(zero())), Some(true));
                assert_eq!(a.equals(&deep(one())), Some(false));
                // Two keys that differ only at the bottom, so `BTreeMap` has
                // to order them to tell them apart.
                let both = map([(deep(one()), one()), (a, zero())]);
                let Value::Map(both) = both else {
                    panic!("a map");
                };
                let key = Key::new(deep(one())).expect("no function");
                assert_eq!(both.entries.len(), 2);
                assert_eq!(
                    both.entries.get(&key).map(|v| v.to_string()),
                    Some("1".into())
                );
            }
            // A function as a value is found by `==` however deep it is.
            let builtin = || Value::Builtin(Builtin::Len);
            assert_eq!(AS_VALUE(builtin()).equals(&AS_VALUE(builtin())), None);
        });
    }

    #[test]
    fn a_function_is_found_however_deep_a_key_holds_it() {
        on_a_small_stack(|| {
            let builtin = || Value::Builtin(Builtin::Len);
            assert!(Key::new(AS_VALUE(builtin())).is_none());
            assert!(Key::new(AS_VALUE(Value::Nil)).is_some());
            assert!(Key::new(deep(builtin())).is_none());
            assert!(Key::new(long(&Value::Nil, builtin())).is_none());
            let tuples = (0..MANY).fold(builtin(), |inner, _| tuple([Value::Nil, inner]));
            assert!(Key::new(tuples).is_none());
        });
    }

    #[test]
    fn long_and_deep_lists_are_compared_on_a_small_stack() {
        on_a_small_stack(|| {
            let (zero, one) = (Value::Int(0), Value::Int(1));
            let a = long(&zero, zero.clone());
            assert_eq!(a.equals(&long(&zero, zero.clone())), Some(true));
            // The difference is at the far end.
            assert_eq!(a.equals(&long(&zero, one.clone())), Some(false));
            let a = deep(zero.clone());
            assert_eq!(a.equals(&deep(zero)), Some(true));
            assert_eq!(a.equals(&deep(one)), Some(false));
            let builtin = Value::Builtin(Builtin::Len);
            assert_eq!(deep(builtin.clone()).equals(&deep(builtin)), None);
        });
    }
}
