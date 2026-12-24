//! Walks the syntax tree and runs it.

use std::cmp::Ordering;
use std::io::Write;

use crate::ast::{BinaryOp, Expr, Line, Program};
use crate::error::{Error, Pos};
use crate::scope::Variables;
use crate::value::Value;

/// Calls `main`.
pub(crate) fn run(program: &Program) -> Result<(), Error> {
    let main = program
        .functions
        .get("main")
        .ok_or_else(|| Error::new(Pos::START, "no main function"))?;
    if !main.params.is_empty() {
        return Err(Error::new(main.name_pos, "main takes no arguments"));
    }
    block(&main.body, &mut Variables::default())?;
    Ok(())
}

/// Runs the lines of a block in a scope of their own. Its value is that of the
/// last line, or `nil` if there is none or it is a `let`.
fn block(lines: &[Line], variables: &mut Variables) -> Result<Value, Error> {
    variables.scoped(|variables| {
        let mut last = Value::Nil;
        for line in lines {
            last = match line {
                Line::Let { name, value } => {
                    // Worked out first, so `let x = x + 1` reads the old `x`.
                    let value = eval(value, variables)?;
                    // `_` is never bound, so reading it stays an undefined name.
                    if name != "_" {
                        variables.bind(name, value);
                    }
                    Value::Nil
                }
                Line::Expr(expr) => eval(expr, variables)?,
            };
        }
        Ok(last)
    })
}

fn eval(expr: &Expr, variables: &mut Variables) -> Result<Value, Error> {
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Name(name, pos) => variables
            .get(name)
            .cloned()
            .ok_or_else(|| undefined(name, *pos)),
        Expr::Negate(pos, operand) => match eval(operand, variables)? {
            Value::Int(number) => number
                .checked_neg()
                .map(Value::Int)
                .ok_or_else(|| Error::new(*pos, "integer overflow")),
            _ => Err(Error::new(*pos, "type error: `-` needs an integer")),
        },
        Expr::Not(pos, operand) => match eval(operand, variables)? {
            Value::Bool(boolean) => Ok(Value::Bool(!boolean)),
            _ => Err(Error::new(*pos, "type error: `not` needs true or false")),
        },
        Expr::Binary(first, rest) => {
            let mut value = eval(first, variables)?;
            for (op, pos, right) in rest {
                value = match op {
                    BinaryOp::And | BinaryOp::Or => logic(*op, *pos, value, right, variables)?,
                    _ => binary(*op, *pos, value, eval(right, variables)?)?,
                };
            }
            Ok(value)
        }
        Expr::Call { name, pos, args } => call(name, *pos, args, variables),
        Expr::If { arms, otherwise } => {
            for arm in arms {
                match eval(&arm.condition, variables)? {
                    Value::Bool(true) => return block(&arm.body, variables),
                    Value::Bool(false) => {}
                    _ => return Err(Error::new(arm.pos, "type error: `if` needs true or false")),
                }
            }
            block(otherwise, variables)
        }
    }
}

fn undefined(name: &str, pos: Pos) -> Error {
    Error::new(pos, format!("undefined name `{name}`"))
}

/// `and` and `or`, which look at the right side only when they have to.
fn logic(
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
    Ok(Value::Bool(boolean(eval(right, variables)?)?))
}

/// The operators that always need both sides.
fn binary(op: BinaryOp, pos: Pos, left: Value, right: Value) -> Result<Value, Error> {
    use BinaryOp::*;
    match (op, left, right) {
        (Equal, left, right) => Ok(Value::Bool(left == right)),
        (NotEqual, left, right) => Ok(Value::Bool(left != right)),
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

/// Only the built-ins `print` and `str` can be called so far.
fn call(name: &str, pos: Pos, args: &[Expr], variables: &mut Variables) -> Result<Value, Error> {
    // A variable hides a built-in of the same name, and none holds a function yet.
    if variables.get(name).is_some() {
        return Err(Error::new(pos, "not a function"));
    }
    if !matches!(name, "print" | "str") {
        return Err(undefined(name, pos));
    }
    let values = args
        .iter()
        .map(|arg| eval(arg, variables))
        .collect::<Result<Vec<_>, _>>()?;
    let [value] = values.as_slice() else {
        let message = format!("expected 1 arguments, got {}", values.len());
        return Err(Error::new(pos, message));
    };
    if name == "str" {
        return Ok(Value::Str(value.to_string().into()));
    }
    // Not `println!`, which panics if stdout is closed.
    writeln!(std::io::stdout(), "{value}")
        .map_err(|e| Error::new(pos, format!("cannot print: {e}")))?;
    Ok(Value::Nil)
}
