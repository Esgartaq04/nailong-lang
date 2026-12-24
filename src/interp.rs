//! Walks the syntax tree and runs it.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;

use crate::ast::{Arm, BinaryOp, Expr, Function, IfArm, Line, Pattern, Program};
use crate::error::{Error, Pos};
use crate::list::List;
use crate::map::{Key, Map};
use crate::scope::Variables;
use crate::value::{Builtin, Closure, Tuple, Value};

/// A call is refused once this much stack is in use. The stack is measured,
/// because counting calls isn't enough: a call takes more the deeper in
/// expressions it sits, and a debug build takes about 2.5 times a release one.
/// In a debug build a call takes about 6 KB from inside one `if`, or 17 KB from
/// inside two `if`s and some operators and arguments, so this is room for
/// about 22,700 of those.
const STACK_LIMIT: usize = 384 * 1024 * 1024;
/// What the last call allowed may still use. The parser limits how deep one
/// function body nests, which keeps that to about 3 MB.
const STACK_MARGIN: usize = 16 * 1024 * 1024;
/// The stack `run` needs. Only the used part takes up memory.
pub(crate) const STACK_SIZE: usize = STACK_LIMIT + STACK_MARGIN;

/// Roughly where the stack has got to: the address of something on it.
fn stack_address() -> usize {
    let marker = 0u8;
    std::ptr::from_ref(std::hint::black_box(&marker)).addr()
}

/// Calls `main`. The thread needs `STACK_SIZE` bytes of stack.
pub(crate) fn run(program: &Program) -> Result<(), Error> {
    let main = program
        .functions
        .get("main")
        .ok_or_else(|| Error::new(Pos::START, "no main function"))?;
    if !main.params.is_empty() {
        return Err(Error::new(main.name_pos, "main takes no arguments"));
    }
    // A program that is run has no session.
    let session = HashMap::new();
    let interpreter = Interpreter {
        functions: &program.functions,
        session: &session,
        stack_start: stack_address(),
    };
    interpreter.call(main, &[], Vec::new(), main.name_pos)?;
    Ok(())
}

/// Works out an expression typed at the REPL, which sees the session's
/// variables. The thread needs `STACK_SIZE` bytes of stack.
pub(crate) fn evaluate(
    functions: &HashMap<String, Arc<Function>>,
    session: &HashMap<String, Value>,
    expr: &Expr,
) -> Result<Value, Error> {
    let interpreter = Interpreter {
        functions,
        session,
        stack_start: stack_address(),
    };
    let mut variables = Variables::default();
    variables.sees_session = true;
    interpreter.eval(expr, &mut variables)
}

struct Interpreter<'a> {
    functions: &'a HashMap<String, Arc<Function>>,
    /// A REPL session's variables, at their latest values.
    session: &'a HashMap<String, Value>,
    /// `stack_address` before anything ran.
    stack_start: usize,
}

impl Interpreter<'_> {
    /// Runs the lines of a block in a scope of their own. Its value is that of
    /// the last line, or `nil` if there is none or it is a `let`.
    fn block(&self, lines: &[Line], variables: &mut Variables) -> Result<Value, Error> {
        variables.scoped(|variables| {
            let mut last = Value::Nil;
            for line in lines {
                last = match line {
                    Line::Let { name, value } => {
                        // Worked out first, so `let x = x + 1` reads the old `x`.
                        let value = self.eval(value, variables)?;
                        variables.bind(name, value);
                        Value::Nil
                    }
                    Line::Expr(expr) => self.eval(expr, variables)?,
                };
            }
            Ok(last)
        })
    }

    /// Each kind that evaluates further has a method of its own. A debug build
    /// gives every `match` arm separate room on the stack, so with the work
    /// written here, every level of recursion would pay for all of it.
    fn eval(&self, expr: &Expr, variables: &mut Variables) -> Result<Value, Error> {
        match expr {
            Expr::Literal(value) => Ok(value.clone()),
            Expr::Tuple(items) => self.tuple(items, variables),
            Expr::List { items, rest } => self.list(items, rest, variables),
            Expr::Map(entries) => self.map(entries, variables),
            Expr::Name(name, pos) => self.read(name, *pos, variables),
            Expr::Closure(function) => Ok(self.close(function, variables)),
            Expr::Negate(pos, operand) => self.negate(*pos, operand, variables),
            Expr::Not(pos, operand) => self.not(*pos, operand, variables),
            Expr::Binary(first, rest) => self.chain(first, rest, variables),
            Expr::Call {
                callee,
                pos,
                arg_lists,
            } => self.calls(callee, *pos, arg_lists, variables),
            Expr::If { arms, otherwise } => self.choose(arms, otherwise, variables),
            Expr::Match { pos, value, arms } => self.matching(*pos, value, arms, variables),
            Expr::Dragon(pos) => Err(dragons(*pos)),
        }
    }

    fn tuple(&self, items: &[Expr], variables: &mut Variables) -> Result<Value, Error> {
        let items = self.values(items, variables)?;
        Ok(Value::Tuple(Arc::new(Tuple { items })))
    }

    /// The items and then the rest, worked out left to right.
    fn list(
        &self,
        items: &[Expr],
        rest: &Option<(Pos, Box<Expr>)>,
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        let items = self.values(items, variables)?;
        let rest = match rest {
            None => List::default(),
            Some((pos, rest)) => match self.eval(rest, variables)? {
                Value::List(list) => list,
                _ => return Err(Error::new(*pos, "type error: `|` needs a list after it")),
            },
        };
        let items = items.into_iter().rev();
        Ok(Value::List(items.fold(rest, List::prepend)))
    }

    /// Key, then value, entry by entry. A repeated key keeps the last value.
    fn map(
        &self,
        entries: &[(Pos, Expr, Expr)],
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        let mut map = Map::default();
        for (pos, key, value) in entries {
            // Refused before the value runs.
            let key = map_key(self.eval(key, variables)?, *pos)?;
            map.entries.insert(key, self.eval(value, variables)?);
        }
        Ok(Value::Map(Arc::new(map)))
    }

    fn negate(&self, pos: Pos, operand: &Expr, variables: &mut Variables) -> Result<Value, Error> {
        match self.eval(operand, variables)? {
            Value::Int(number) => number
                .checked_neg()
                .map(Value::Int)
                .ok_or_else(|| Error::new(pos, "integer overflow")),
            _ => Err(Error::new(pos, "type error: `-` needs an integer")),
        }
    }

    fn not(&self, pos: Pos, operand: &Expr, variables: &mut Variables) -> Result<Value, Error> {
        match self.eval(operand, variables)? {
            Value::Bool(boolean) => Ok(Value::Bool(!boolean)),
            _ => Err(Error::new(pos, "type error: `not` needs true or false")),
        }
    }

    /// Operators of one precedence, left to right.
    fn chain(
        &self,
        first: &Expr,
        rest: &[(BinaryOp, Pos, Expr)],
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        let mut value = self.eval(first, variables)?;
        for (op, pos, right) in rest {
            value = match op {
                BinaryOp::And | BinaryOp::Or => self.logic(*op, *pos, value, right, variables)?,
                _ => binary(*op, *pos, value, self.eval(right, variables)?)?,
            };
        }
        Ok(value)
    }

    /// `callee(..)(..)`. Each result is what the next argument list applies to.
    fn calls(
        &self,
        callee: &Expr,
        pos: Pos,
        arg_lists: &[Vec<Expr>],
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        let mut value = self.eval(callee, variables)?;
        for args in arg_lists {
            value = self.apply(value, pos, args, variables)?;
        }
        Ok(value)
    }

    /// `if`: the block of the first arm whose condition holds.
    fn choose(
        &self,
        arms: &[IfArm],
        otherwise: &[Line],
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        for arm in arms {
            match self.eval(&arm.condition, variables)? {
                Value::Bool(true) => return self.block(&arm.body, variables),
                Value::Bool(false) => {}
                _ => {
                    let message = "type error: `if` needs true or false";
                    return Err(Error::new(arm.pos, message));
                }
            }
        }
        self.block(otherwise, variables)
    }

    /// `match`: the body of the first arm whose pattern fits the value.
    fn matching(
        &self,
        pos: Pos,
        value: &Expr,
        arms: &[Arm],
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        let value = self.eval(value, variables)?;
        for arm in arms {
            // Gathered first, so an arm that fails partway binds nothing.
            let mut bound = Vec::new();
            if fits(&arm.pattern, &value, &mut bound) {
                return variables.scoped(|variables| {
                    for (name, value) in bound {
                        variables.bind(name, value);
                    }
                    self.block(&arm.body, variables)
                });
            }
        }
        Err(Error::new(pos, "no match"))
    }

    /// The variable a name stands for here, if it stands for one.
    fn variable<'v>(&'v self, name: &str, variables: &'v Variables) -> Option<&'v Value> {
        let session = || self.session.get(name).filter(|_| variables.sees_session);
        variables.get(name).or_else(session)
    }

    /// A closure keeps the values its names have now. A name that is not a
    /// variable here is left to mean a top-level function or a built-in.
    fn close(&self, function: &Arc<Function>, variables: &Variables) -> Value {
        let captured = function
            .captures
            .iter()
            .filter_map(|name| Some((name.clone(), self.variable(name, variables)?.clone())))
            .collect();
        Value::Closure(Arc::new(Closure {
            function: function.clone(),
            captured,
        }))
    }

    /// What a name means: a variable hides a top-level function, which hides a
    /// built-in.
    fn read(&self, name: &str, pos: Pos, variables: &Variables) -> Result<Value, Error> {
        if let Some(value) = self.variable(name, variables) {
            return Ok(value.clone());
        }
        // `_` can't be read, even if a function has that name.
        if let Some(function) = self.functions.get(name)
            && name != "_"
        {
            return Ok(Value::Function(function.clone()));
        }
        Builtin::named(name)
            .map(Value::Builtin)
            .ok_or_else(|| Error::new(pos, format!("undefined name `{name}`")))
    }

    /// One call: `callee` with the arguments still to be worked out.
    fn apply(
        &self,
        callee: Value,
        pos: Pos,
        args: &[Expr],
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        // Both kinds of Nailong function end in one `call`: in a debug build
        // each arm that made its own would take more stack at every level.
        let (function, captured): (&Function, &[_]) = match &callee {
            Value::Function(function) => (function, &[]),
            Value::Closure(closure) => (&closure.function, &closure.captured),
            Value::Builtin(builtin) => {
                let values = self.values(args, variables)?;
                return call_builtin(*builtin, &values, pos);
            }
            // Fails before any argument runs.
            _ => return Err(Error::new(pos, "not a function")),
        };
        let values = self.values(args, variables)?;
        self.call(function, captured, values, pos)
    }

    /// The arguments of a call, or the items of a list or tuple, worked out left
    /// to right.
    fn values(&self, args: &[Expr], variables: &mut Variables) -> Result<Vec<Value>, Error> {
        // A loop, not `map` and `collect`, which in a debug build put several
        // more stack frames under every nested call.
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg, variables)?);
        }
        Ok(values)
    }

    /// Runs a function's body. It sees what the function captured and its
    /// parameters, not the caller's variables.
    fn call(
        &self,
        function: &Function,
        captured: &[(Arc<str>, Value)],
        args: Vec<Value>,
        pos: Pos,
    ) -> Result<Value, Error> {
        if args.len() != function.params.len() {
            return Err(wrong_count(function.params.len(), args.len(), pos));
        }
        // Every recursion goes through here.
        if self.stack_start.abs_diff(stack_address()) > STACK_LIMIT {
            return Err(Error::new(pos, "too much recursion"));
        }
        let mut variables = Variables::default();
        // Only a named function has a name.
        variables.sees_session = !function.name.is_empty();
        for (name, value) in captured {
            variables.bind(name, value.clone());
        }
        for (name, value) in function.params.iter().zip(args) {
            variables.bind(name, value);
        }
        self.block(&function.body, &mut variables)
    }

    /// `and` and `or`, which look at the right side only when they have to.
    fn logic(
        &self,
        op: BinaryOp,
        pos: Pos,
        left: Value,
        right: &Expr,
        variables: &mut Variables,
    ) -> Result<Value, Error> {
        let boolean = |value| match value {
            Value::Bool(boolean) => Ok(boolean),
            _ => Err(Error::new(pos, "type error: expected true or false")),
        };
        let left = boolean(left)?;
        // `true or x` and `false and x` are settled by the left side alone.
        if left == (op == BinaryOp::Or) {
            return Ok(Value::Bool(left));
        }
        Ok(Value::Bool(boolean(self.eval(right, variables)?)?))
    }
}

/// Whether `value` fits `pattern`, adding what the pattern's names stand for to
/// `bound`. It recurses over the pattern, which the parser keeps shallow, and
/// never over the value.
fn fits<'a>(pattern: &'a Pattern, value: &Value, bound: &mut Vec<(&'a str, Value)>) -> bool {
    match pattern {
        Pattern::Wildcard => true,
        Pattern::Name(name) => {
            bound.push((name, value.clone()));
            true
        }
        // A literal is no function, so `None` can't happen.
        Pattern::Literal(literal) => literal.equals(value) == Some(true),
        Pattern::Tuple(patterns) => {
            let Value::Tuple(tuple) = value else {
                return false;
            };
            tuple.items.len() == patterns.len()
                && patterns
                    .iter()
                    .zip(&tuple.items)
                    .all(|(pattern, item)| fits(pattern, item, bound))
        }
        Pattern::List { items, rest } => {
            let Value::List(list) = value else {
                return false;
            };
            let mut list = list;
            for item in items {
                let Some((head, tail)) = list.split() else {
                    return false;
                };
                if !fits(item, head, bound) {
                    return false;
                }
                list = tail;
            }
            match rest {
                // The clone shares the links, so nothing is copied.
                Some(rest) => fits(rest, &Value::List(list.clone()), bound),
                None => list.len() == 0,
            }
        }
    }
}

/// The operators that always need both sides.
fn binary(op: BinaryOp, pos: Pos, left: Value, right: Value) -> Result<Value, Error> {
    use BinaryOp::*;
    match (op, left, right) {
        (Equal | NotEqual, left, right) => {
            let equal = left
                .equals(&right)
                .ok_or_else(|| Error::new(pos, "cannot compare functions"))?;
            Ok(Value::Bool(equal == (op == Equal)))
        }
        (Add, Value::Str(left), Value::Str(right)) => {
            Ok(Value::Str(format!("{left}{right}").into()))
        }
        (Less | LessEqual | Greater | GreaterEqual, Value::Int(left), Value::Int(right)) => {
            Ok(compare(op, left.cmp(&right)))
        }
        // Rust orders strings by their bytes, which is what Nailong wants.
        (Less | LessEqual | Greater | GreaterEqual, Value::Str(left), Value::Str(right)) => {
            Ok(compare(op, left.cmp(&right)))
        }
        (Add | Subtract | Multiply | Divide | Remainder, Value::Int(left), Value::Int(right)) => {
            arithmetic(op, pos, left, right)
        }
        _ => Err(Error::new(pos, "type error: wrong types for this operator")),
    }
}

fn compare(op: BinaryOp, order: Ordering) -> Value {
    Value::Bool(match op {
        BinaryOp::Less => order.is_lt(),
        BinaryOp::LessEqual => order.is_le(),
        BinaryOp::Greater => order.is_gt(),
        _ => order.is_ge(),
    })
}

fn arithmetic(op: BinaryOp, pos: Pos, left: i64, right: i64) -> Result<Value, Error> {
    if right == 0 && matches!(op, BinaryOp::Divide | BinaryOp::Remainder) {
        return Err(Error::new(pos, "division by zero"));
    }
    // The `checked_` methods give `None` where `+` and friends would panic.
    let result = match op {
        BinaryOp::Add => left.checked_add(right),
        BinaryOp::Subtract => left.checked_sub(right),
        BinaryOp::Multiply => left.checked_mul(right),
        BinaryOp::Divide => left.checked_div(right),
        _ => left.checked_rem(right),
    };
    result
        .map(Value::Int)
        .ok_or_else(|| Error::new(pos, "integer overflow"))
}

/// What running any dragon syntax gives.
fn dragons(pos: Pos) -> Error {
    Error::new(pos, "dragons arrive in stage 2")
}

fn wrong_count(expected: usize, got: usize, pos: Pos) -> Error {
    Error::new(pos, format!("expected {expected} arguments, got {got}"))
}

fn call_builtin(builtin: Builtin, args: &[Value], pos: Pos) -> Result<Value, Error> {
    match builtin {
        Builtin::Str => {
            let [value] = exactly(args, pos)?;
            Ok(Value::Str(value.to_string().into()))
        }
        Builtin::Len => {
            let [value] = exactly(args, pos)?;
            let len = match value {
                Value::Str(text) => text.chars().count(),
                Value::List(list) => list.len(),
                Value::Map(map) => map.entries.len(),
                _ => {
                    let message = "type error: `len` needs a string, a list or a map";
                    return Err(Error::new(pos, message));
                }
            };
            // Fits: a length is bounded by the memory there is.
            Ok(Value::Int(len as i64))
        }
        Builtin::Print => {
            let [value] = exactly(args, pos)?;
            // Not `println!`, which panics if stdout is closed.
            writeln!(std::io::stdout(), "{value}")
                .map_err(|e| Error::new(pos, format!("cannot print: {e}")))?;
            Ok(Value::Nil)
        }
        Builtin::Get => {
            let [map, key] = exactly(args, pos)?;
            let Value::Map(map) = map else {
                return Err(Error::new(pos, "type error: `get` needs a map"));
            };
            let key = map_key(key.clone(), pos)?;
            Ok(map.entries.get(&key).cloned().unwrap_or(Value::Nil))
        }
        Builtin::Myself => {
            let [] = exactly(args, pos)?;
            Err(dragons(pos))
        }
        Builtin::Put => {
            let [map, key, value] = exactly(args, pos)?;
            let Value::Map(map) = map else {
                return Err(Error::new(pos, "type error: `put` needs a map"));
            };
            let key = map_key(key.clone(), pos)?;
            // A copy of the entries, not of what they hold. The old map stays.
            let mut map = Map::clone(map);
            map.entries.insert(key, value.clone());
            Ok(Value::Map(Arc::new(map)))
        }
    }
}

/// The arguments of a built-in that takes `N`.
fn exactly<const N: usize>(args: &[Value], pos: Pos) -> Result<&[Value; N], Error> {
    args.try_into().map_err(|_| wrong_count(N, args.len(), pos))
}

fn map_key(value: Value, pos: Pos) -> Result<Key, Error> {
    Key::new(value).ok_or_else(|| Error::new(pos, "type error: a map key can't hold a function"))
}

#[cfg(test)]
mod tests {
    /// Runs a program that prints nothing.
    fn run(source: &str) -> Result<(), String> {
        let program = crate::parse(source).map_err(|e| e.to_string())?;
        crate::run(&program).map_err(|e| e.to_string())
    }

    /// A function `d(n)` that calls itself `depth` times, each call from inside
    /// two `if`s, a `let`, operators and arguments.
    fn nested_calls(depth: u32) -> String {
        format!(
            "nailong id(x) {{ x }}
             nailong d(n) {{
                 if n == 0 {{ 0 }} else {{
                     if true {{ let a = 1 * (id(id(d(n - 1))) + 1)
                                a }} else {{ 0 }}
                 }}
             }}
             nailong main() {{ d({depth}) }}"
        )
    }

    #[test]
    fn ten_thousand_nested_calls_work() {
        assert_eq!(run(&nested_calls(10_000)), Ok(()));
    }

    #[test]
    fn ten_thousand_nested_calls_from_a_match_arm_work() {
        let source = "nailong range(n) {
                          match n { 0 -> []
                                    _ -> [1 | range(n - 1)] }
                      }
                      nailong sum(list) {
                          match list {
                              [] -> 0
                              [h | t] -> h + sum(t)
                          }
                      }
                      nailong main() {
                          if sum(range(10000)) != 10000 { missing() }
                      }";
        assert_eq!(run(source), Ok(()));
    }

    #[test]
    fn a_list_of_ten_thousand_items_can_be_built_by_recursion() {
        let source = "nailong range(n) {
                          if n == 0 { [] } else { [n | range(n - 1)] }
                      }
                      nailong same(n) {
                          if n == 0 { [] } else { [same(n - 1)] }
                      }
                      nailong main() {
                          let a = range(10000)
                          let b = same(10000)
                          if len(a) != 10000 or a != range(10000) or b != same(10000) {
                              missing()
                          }
                      }";
        assert_eq!(run(source), Ok(()));
    }

    // A stack overflow here would abort the whole test run.
    #[test]
    fn endless_recursion_is_an_error() {
        // The most stack between two calls: a body nested to the parser's limit,
        // with an operator of every precedence at each level.
        let open = "false or true and 1 == 1 + 1 * (".repeat(254);
        let close = ")".repeat(254);
        let deepest = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        // The same with blocks, whose frames are the heaviest per level.
        let open = "if true { false or true and 1 == 1 + 1 * ".repeat(254);
        let close = " }".repeat(254);
        let blocks = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        // And with a list around every level.
        let open = "false or true and 1 == 1 + 1 * [1 | ".repeat(254);
        let close = "]".repeat(254);
        let lists = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        // And with a tuple around every level.
        let open = "false or true and 1 == 1 + 1 * (1, ".repeat(254);
        let close = ")".repeat(254);
        let tuples = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        // And with a map around every level, as a value and as a key.
        let open = "false or true and 1 == 1 + 1 * %{1 => ".repeat(254);
        let close = "}".repeat(254);
        let values = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        let open = "false or true and 1 == 1 + 1 * %{".repeat(254);
        let close = " => 1}".repeat(254);
        let keys = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        // And with a `match` around every level, in an arm and as the value.
        let open = "match 1 { x -> false or true and 1 == 1 + 1 * ".repeat(254);
        let close = " }".repeat(254);
        let arms = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        let open = "match false or true and 1 == 1 + 1 * ".repeat(254);
        let close = " { _ -> 1 }".repeat(254);
        let matched = format!(
            "nailong f() {{ {open}f(){close} }}
             nailong main() {{ f() }}"
        );
        // Recursion that also builds a closure at every level.
        let wrapping = "nailong f(c) { f(nailong() { c }) }
                        nailong main() { f(nil) }";
        let sources = [
            nested_calls(u32::MAX),
            deepest,
            blocks,
            lists,
            tuples,
            values,
            keys,
            arms,
            matched,
            wrapping.into(),
        ];
        for source in sources {
            let error = run(&source).unwrap_err();
            assert!(error.ends_with("too much recursion"), "{error}");
        }
    }

    // Halving keeps the recursion shallow while the chain grows long.
    #[test]
    fn calling_a_deeply_wrapped_closure_does_not_crash() {
        let source = "nailong wrap(f, n) {
                          if n == 1 { nailong() { f() } } else {
                              wrap(wrap(f, n / 2), n - n / 2)
                          }
                      }
                      nailong main() { wrap(nailong() { 1 }, 200000)() }";
        // Whether it fits depends on the build.
        if let Err(error) = run(source) {
            assert!(error.ends_with("too much recursion"), "{error}");
        }
    }
}
