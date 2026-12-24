//! The syntax tree the parser builds and the interpreter walks.

use std::collections::HashMap;
use std::sync::Arc;

use crate::error::Pos;
use crate::value::Value;

/// A parsed source file.
#[derive(Debug)]
pub struct Program {
    /// Shared, because function values hold them too.
    pub(crate) functions: HashMap<String, Arc<Function>>,
}

/// One thing typed at the REPL.
#[derive(Debug)]
pub(crate) enum Entry {
    /// A named function.
    Function(Arc<Function>),
    /// A `let` or an expression.
    Line(Line),
}

#[derive(Debug)]
pub(crate) struct Function {
    /// What a top-level function prints as. Empty for a closure.
    pub name: String,
    /// Where the name is, or a closure's `nailong`.
    pub name_pos: Pos,
    pub params: Vec<String>,
    /// The names the body, or a closure inside it, may read from outside. A
    /// closure keeps those that are variables when it is made.
    pub captures: Vec<Arc<str>>,
    pub body: Vec<Line>,
}

/// One line of a block. `let` is here and not in `Expr`, so it can't be nested
/// inside another expression.
#[derive(Debug)]
pub(crate) enum Line {
    Let { name: String, value: Expr },
    Expr(Expr),
}

/// Each `Pos` is where an error about that node is reported.
#[derive(Debug)]
pub(crate) enum Expr {
    Literal(Value),
    /// `(a, b)`: two items or more, as `(a)` is only `a`.
    Tuple(Vec<Expr>),
    /// `[a, b | rest]`.
    List {
        items: Vec<Expr>,
        /// The list the items go in front of, and where the `|` is.
        rest: Option<(Pos, Box<Expr>)>,
    },
    /// `%{key => value, ..}`, each entry with where its key starts.
    Map(Vec<(Pos, Expr, Expr)>),
    /// Reading a variable.
    Name(String, Pos),
    /// `nailong(..) { .. }`.
    Closure(Arc<Function>),
    Negate(Pos, Box<Expr>),
    Not(Pos, Box<Expr>),
    /// `a + b - c`: operators of one precedence, applied left to right.
    /// A list instead of nested pairs, so a very long line doesn't make a very
    /// deep tree, which would overflow the stack when evaluated or dropped.
    Binary(Box<Expr>, Vec<(BinaryOp, Pos, Expr)>),
    /// `f(a)(b)`: a callee and the argument lists applied to it, left to right.
    /// A list, not calls nested in calls, for the same reason as `Binary`.
    Call {
        callee: Box<Expr>,
        /// Where the callee starts.
        pos: Pos,
        arg_lists: Vec<Vec<Expr>>,
    },
    /// `if` and its `else if`s. They are a list, not nested in one another, so
    /// a long chain doesn't make a deep tree.
    If {
        arms: Vec<IfArm>,
        /// The `else` block. Empty without one, which gives the same `nil`.
        otherwise: Vec<Line>,
    },
    /// `match value { arms }`, and where the word `match` is.
    Match {
        pos: Pos,
        value: Box<Expr>,
        arms: Vec<Arm>,
    },
    /// `baobaolong`, `<-` or `xiao qi`, and where that word or operator is.
    /// Its parts are parsed and then dropped, as stage 1 never runs them.
    Dragon(Pos),
}

/// `pattern -> body`. A bare expression is a body of one line.
#[derive(Debug)]
pub(crate) struct Arm {
    pub pattern: Pattern,
    pub body: Vec<Line>,
}

#[derive(Debug)]
pub(crate) enum Pattern {
    /// `_`
    Wildcard,
    Name(String),
    /// Matches what is `==` to it.
    Literal(Value),
    /// Two items or more.
    Tuple(Vec<Pattern>),
    /// `[a, b | rest]`.
    List {
        items: Vec<Pattern>,
        rest: Option<Box<Pattern>>,
    },
}

/// One condition and the block it guards.
#[derive(Debug)]
pub(crate) struct IfArm {
    /// Where the condition starts.
    pub pos: Pos,
    pub condition: Expr,
    pub body: Vec<Line>,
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
