//! The syntax tree the parser builds and the interpreter walks.

use std::collections::HashMap;

use crate::error::Pos;
use crate::value::Value;

/// A parsed source file.
#[derive(Debug)]
pub struct Program {
    pub(crate) functions: HashMap<String, Function>,
}

#[derive(Debug)]
pub(crate) struct Function {
    pub name_pos: Pos,
    pub params: Vec<String>,
    pub body: Vec<Expr>,
}

/// Each `Pos` is where an error about that node is reported.
#[derive(Debug)]
pub(crate) enum Expr {
    Literal(Value),
    Negate(Pos, Box<Expr>),
    Not(Pos, Box<Expr>),
    /// `a + b - c`: operators of one precedence, applied left to right.
    /// A list instead of nested pairs, so a very long line doesn't make a very
    /// deep tree, which would overflow the stack when evaluated or dropped.
    Binary(Box<Expr>, Vec<(BinaryOp, Pos, Expr)>),
    Call {
        name: String,
        pos: Pos,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum BinaryOp {
    Or,
    And,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}
