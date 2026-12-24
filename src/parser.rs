//! Builds the syntax tree: recursive descent, with precedence climbing for
//! the binary operators.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::ast::{Arm, BinaryOp, Entry, Expr, Function, IfArm, Line, Pattern, Program};
use crate::captures::Names;
use crate::error::{Error, Pos};
use crate::lexer::{Lexer, Token, TokenKind};
use crate::value::Value;

/// How deeply expressions may nest. Every level uses some of Rust's stack, here
/// and again when the tree is dropped on the caller's thread.
const MAX_DEPTH: usize = 256;

// Precedence levels, loosest first.
const OR: u8 = 1;
const AND: u8 = 2;
const NOT: u8 = 3;
const COMPARISON: u8 = 4;
const SUM: u8 = 5;
const PRODUCT: u8 = 6;
const NEGATE: u8 = 7;

fn binary_op(kind: &TokenKind) -> Option<(BinaryOp, u8)> {
    Some(match kind {
        TokenKind::Or => (BinaryOp::Or, OR),
        TokenKind::And => (BinaryOp::And, AND),
        TokenKind::EqualEqual => (BinaryOp::Equal, COMPARISON),
        TokenKind::BangEqual => (BinaryOp::NotEqual, COMPARISON),
        TokenKind::Less => (BinaryOp::Less, COMPARISON),
        TokenKind::LessEqual => (BinaryOp::LessEqual, COMPARISON),
        TokenKind::Greater => (BinaryOp::Greater, COMPARISON),
        TokenKind::GreaterEqual => (BinaryOp::GreaterEqual, COMPARISON),
        TokenKind::Plus => (BinaryOp::Add, SUM),
        TokenKind::Minus => (BinaryOp::Subtract, SUM),
        TokenKind::Star => (BinaryOp::Multiply, PRODUCT),
        TokenKind::Slash => (BinaryOp::Divide, PRODUCT),
        TokenKind::Percent => (BinaryOp::Remainder, PRODUCT),
        _ => return None,
    })
}

pub(crate) struct Parser<'a> {
    lexer: Lexer<'a>,
    /// The next token, not yet used.
    token: Token<'a>,
    /// The line of the last token used.
    previous_line: usize,
    depth: usize,
    /// Of the innermost function being parsed.
    names: Names<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Result<Self, Error> {
        let mut lexer = Lexer::new(source);
        let token = lexer.next_token()?;
        Ok(Parser {
            lexer,
            token,
            previous_line: 1,
            depth: 0,
            names: Names::default(),
        })
    }

    /// Moves to the next token and returns the one just passed.
    fn advance(&mut self) -> Result<Token<'a>, Error> {
        let next = self.lexer.next_token()?;
        self.previous_line = self.token.pos.line;
        Ok(std::mem::replace(&mut self.token, next))
    }

    /// Rejects a next token that starts a new line. Inside parentheses and
    /// square brackets the lexer gives no `Newline`, so the line numbers have to
    /// be compared.
    fn same_line(&self) -> Result<(), Error> {
        if self.token.pos.line != self.previous_line {
            return Err(self.unexpected());
        }
        Ok(())
    }

    /// The error for a next token that doesn't fit.
    fn unexpected(&self) -> Error {
        let message = match self.token.kind {
            TokenKind::Eof => return Error::end_of_input(self.token.pos),
            TokenKind::Newline => "unexpected end of line".to_string(),
            _ => format!("unexpected `{}`", self.token.text),
        };
        Error::new(self.token.pos, message)
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token<'a>, Error> {
        if self.token.kind != kind {
            return Err(self.unexpected());
        }
        self.advance()
    }

    pub fn program(mut self) -> Result<Program, Error> {
        let mut functions = HashMap::new();
        while self.token.kind != TokenKind::Eof {
            self.expect(TokenKind::Nailong)?;
            let name = self.expect(TokenKind::Name)?;
            if functions.contains_key(name.text) {
                let message = format!("`{}` is already defined", name.text);
                return Err(Error::new(name.pos, message));
            }
            let function = self.function(name.text.to_string(), name.pos)?;
            functions.insert(name.text.to_string(), Arc::new(function));
            // The next definition has to start on a new line.
            if self.token.kind != TokenKind::Eof {
                self.expect(TokenKind::Newline)?;
            }
        }
        Ok(Program { functions })
    }

    /// The one entry of a REPL source, or nothing if it holds only blank lines
    /// and comments.
    pub fn repl_entry(mut self) -> Result<Option<Entry>, Error> {
        if self.token.kind == TokenKind::Eof {
            return Ok(None);
        }
        // Only the token after `nailong` tells a named function from a closure,
        // so a copy of the lexer looks ahead at it.
        let named = self.token.kind == TokenKind::Nailong
            && matches!(
                self.lexer.clone().next_token(),
                Ok(Token {
                    kind: TokenKind::Name,
                    ..
                })
            );
        let entry = if named {
            self.advance()?;
            let name = self.expect(TokenKind::Name)?;
            let function = self.function(name.text.to_string(), name.pos)?;
            Entry::Function(Arc::new(function))
        } else {
            Entry::Line(self.line()?)
        };
        // Nothing else may follow on the line.
        if self.token.kind == TokenKind::Newline {
            self.advance()?;
        }
        if self.token.kind != TokenKind::Eof {
            return Err(self.unexpected());
        }
        Ok(Some(entry))
    }

    /// `(params) { body }`, after a function's name or a closure's `nailong`.
    fn function(&mut self, name: String, name_pos: Pos) -> Result<Function, Error> {
        let outer = std::mem::take(&mut self.names);
        let params = self.params()?;
        let body = self.block()?;
        let inner = std::mem::replace(&mut self.names, outer);
        // What this function needs from outside, the one around it reads too.
        for &free in &inner.free {
            self.names.read(free);
        }
        Ok(Function {
            name,
            name_pos,
            params,
            captures: inner.free.into_iter().map(Arc::from).collect(),
            body,
        })
    }

    fn params(&mut self) -> Result<Vec<String>, Error> {
        self.expect(TokenKind::LeftParen)?;
        let mut params = Vec::new();
        while self.token.kind != TokenKind::RightParen {
            let param = self.expect(TokenKind::Name)?;
            // `_` ignores an argument, so it may repeat.
            if !self.names.bind(param.text) && param.text != "_" {
                let message = format!("`{}` is already defined", param.text);
                return Err(Error::new(param.pos, message));
            }
            params.push(param.text.to_string());
            if self.token.kind != TokenKind::Comma {
                break;
            }
            self.advance()?;
            // No trailing comma: another name has to follow.
            if self.token.kind == TokenKind::RightParen {
                return Err(self.unexpected());
            }
        }
        self.expect(TokenKind::RightParen)?;
        Ok(params)
    }

    fn block(&mut self) -> Result<Vec<Line>, Error> {
        self.expect(TokenKind::LeftBrace)?;
        let mut lines = Vec::new();
        let start = self.names.block_start();
        while self.token.kind != TokenKind::RightBrace {
            lines.push(self.line()?);
            if self.token.kind != TokenKind::RightBrace {
                self.expect(TokenKind::Newline)?;
            }
        }
        self.advance()?;
        self.names.block_end(start);
        Ok(lines)
    }

    fn line(&mut self) -> Result<Line, Error> {
        if self.token.kind != TokenKind::Let {
            return Ok(Line::Expr(self.expr()?));
        }
        self.advance()?;
        let name = self.expect(TokenKind::Name)?.text;
        self.expect(TokenKind::Equals)?;
        let value = self.expr()?;
        // Bound only now: the value can't see the name it is being given.
        self.names.bind(name);
        let name = name.to_string();
        Ok(Line::Let { name, value })
    }

    /// A whole expression. `<-` is looser than every other operator.
    fn expr(&mut self) -> Result<Expr, Error> {
        let left = self.binary(OR)?;
        if self.token.kind != TokenKind::Send {
            return Ok(left);
        }
        let pos = self.token.pos;
        // A loop, so a long chain doesn't nest.
        while self.token.kind == TokenKind::Send {
            self.advance()?;
            self.binary(OR)?;
        }
        Ok(Expr::Dragon(pos))
    }

    /// An expression using only operators of level `min` or tighter.
    fn binary(&mut self, min: u8) -> Result<Expr, Error> {
        let mut left = self.operand(min)?;
        while let Some((_, level)) = binary_op(&self.token.kind)
            && level >= min
        {
            let mut rest = Vec::new();
            while let Some((op, next)) = binary_op(&self.token.kind)
                && next == level
            {
                // Comparisons can't be chained.
                if level == COMPARISON && !rest.is_empty() {
                    return Err(self.unexpected());
                }
                let pos = self.advance()?.pos;
                rest.push((op, pos, self.binary(level + 1)?));
            }
            left = Expr::Binary(Box::new(left), rest);
        }
        Ok(left)
    }

    /// Counts one more level of nesting, which the caller takes off again.
    fn enter(&mut self) -> Result<(), Error> {
        if self.depth == MAX_DEPTH {
            return Err(Error::new(self.token.pos, "nested too deeply"));
        }
        self.depth += 1;
        Ok(())
    }

    /// What can stand on either side of a binary operator.
    fn operand(&mut self, min: u8) -> Result<Expr, Error> {
        // Every way of nesting one expression in another passes through here.
        self.enter()?;
        let pos = self.token.pos;
        let spawned = self.token.kind == TokenKind::Baobaolong;
        if spawned {
            self.advance()?;
            // A call has to come next, not an operator in front of one.
            if matches!(self.token.kind, TokenKind::Minus | TokenKind::Not) {
                return Err(self.unexpected());
            }
        }
        let mut expr = match self.token.kind {
            TokenKind::Minus => {
                self.advance()?;
                Expr::Negate(pos, Box::new(self.operand(NEGATE)?))
            }
            // `not` is looser than `==` and `+`, so it can't be their operand.
            TokenKind::Not if min <= NOT => {
                self.advance()?;
                Expr::Not(pos, Box::new(self.binary(NOT)?))
            }
            TokenKind::If => self.if_expr()?,
            TokenKind::Match => self.match_expr()?,
            TokenKind::XiaoQi => self.receive()?,
            TokenKind::LeftParen => {
                self.advance()?;
                let items = self.items(TokenKind::RightParen, Self::expr)?;
                // `()` is an error, at the `)`.
                if items.is_empty() {
                    return Err(self.unexpected());
                }
                self.expect(TokenKind::RightParen)?;
                // One item in parentheses is just that item.
                match <[Expr; 1]>::try_from(items) {
                    Ok([only]) => only,
                    Err(items) => Expr::Tuple(items),
                }
            }
            TokenKind::LeftBracket => self.list()?,
            TokenKind::PercentBrace => self.map()?,
            TokenKind::Name => {
                let name = self.advance()?.text;
                self.names.read(name);
                Expr::Name(name.to_string(), pos)
            }
            // A closure. Named functions belong to the top level, so a name
            // here is unexpected where the `(` should be.
            TokenKind::Nailong => {
                self.advance()?;
                Expr::Closure(Arc::new(self.function(String::new(), pos)?))
            }
            _ => Expr::Literal(self.literal()?),
        };
        // Calls bind tightest. Where newlines count, the lexer puts a `Newline`
        // before a `(` on the next line, so it isn't taken for a call.
        let mut arg_lists = Vec::new();
        while self.token.kind == TokenKind::LeftParen {
            arg_lists.push(self.args()?);
        }
        let called = !arg_lists.is_empty();
        if called {
            let callee = Box::new(expr);
            expr = Expr::Call {
                callee,
                pos,
                arg_lists,
            };
        }
        if spawned {
            // Not `(f())`: the call has to follow `baobaolong` directly.
            if !called {
                return Err(self.unexpected());
            }
            expr = Expr::Dragon(pos);
        }
        self.depth -= 1;
        Ok(expr)
    }

    /// A loop over `else if`, so that a long chain doesn't use up the stack.
    fn if_expr(&mut self) -> Result<Expr, Error> {
        let mut arms = Vec::new();
        loop {
            self.expect(TokenKind::If)?;
            let pos = self.token.pos;
            let condition = self.expr()?;
            self.same_line()?;
            let body = self.block()?;
            arms.push(IfArm {
                pos,
                condition,
                body,
            });
            let mut otherwise = Vec::new();
            if self.token.kind == TokenKind::Else {
                self.same_line()?;
                self.advance()?;
                if self.token.kind == TokenKind::If {
                    continue;
                }
                otherwise = self.block()?;
            }
            return Ok(Expr::If { arms, otherwise });
        }
    }

    fn match_expr(&mut self) -> Result<Expr, Error> {
        let pos = self.expect(TokenKind::Match)?.pos;
        let value = Box::new(self.expr()?);
        self.same_line()?;
        let arms = self.arms()?;
        Ok(Expr::Match { pos, value, arms })
    }

    /// `xiao qi { arms }`
    fn receive(&mut self) -> Result<Expr, Error> {
        let pos = self.expect(TokenKind::XiaoQi)?.pos;
        self.same_line()?;
        self.arms()?;
        Ok(Expr::Dragon(pos))
    }

    /// `{ arms }`, one to a line.
    fn arms(&mut self) -> Result<Vec<Arm>, Error> {
        self.expect(TokenKind::LeftBrace)?;
        let mut arms = Vec::new();
        while self.token.kind != TokenKind::RightBrace {
            arms.push(self.arm()?);
            if self.token.kind != TokenKind::RightBrace {
                self.expect(TokenKind::Newline)?;
            }
        }
        self.advance()?;
        Ok(arms)
    }

    fn arm(&mut self) -> Result<Arm, Error> {
        // What the pattern binds can be seen in this arm only.
        let start = self.names.block_start();
        let pattern = self.pattern(&mut HashSet::new())?;
        self.expect(TokenKind::Arrow)?;
        let body = if self.token.kind == TokenKind::LeftBrace {
            self.block()?
        } else {
            vec![Line::Expr(self.expr()?)]
        };
        self.names.block_end(start);
        Ok(Arm { pattern, body })
    }

    /// `seen` holds the names this arm's pattern has used so far.
    fn pattern(&mut self, seen: &mut HashSet<&'a str>) -> Result<Pattern, Error> {
        self.enter()?;
        let pattern = match self.token.kind {
            TokenKind::Name => {
                let name = self.advance()?;
                if name.text == "_" {
                    Pattern::Wildcard
                } else if seen.insert(name.text) {
                    self.names.bind(name.text);
                    Pattern::Name(name.text.to_string())
                } else {
                    let message = format!("`{}` is already defined", name.text);
                    return Err(Error::new(name.pos, message));
                }
            }
            // The only operator a pattern has.
            TokenKind::Minus => {
                self.advance()?;
                let TokenKind::Int(number) = self.token.kind else {
                    return Err(self.unexpected());
                };
                self.advance()?;
                // Can't overflow: the lexer gives no negative number.
                Pattern::Literal(Value::Int(-number))
            }
            TokenKind::LeftParen => {
                self.advance()?;
                let items = self.items(TokenKind::RightParen, |p| p.pattern(seen))?;
                if items.is_empty() {
                    return Err(self.unexpected());
                }
                self.expect(TokenKind::RightParen)?;
                match <[Pattern; 1]>::try_from(items) {
                    Ok([only]) => only,
                    Err(items) => Pattern::Tuple(items),
                }
            }
            TokenKind::LeftBracket => {
                self.advance()?;
                let items = self.items(TokenKind::RightBracket, |p| p.pattern(seen))?;
                let mut rest = None;
                if self.token.kind == TokenKind::Bar {
                    self.advance()?;
                    rest = Some(Box::new(self.pattern(seen)?));
                }
                self.expect(TokenKind::RightBracket)?;
                Pattern::List { items, rest }
            }
            _ => Pattern::Literal(self.literal()?),
        };
        self.depth -= 1;
        Ok(pattern)
    }

    fn literal(&mut self) -> Result<Value, Error> {
        let value = match &self.token.kind {
            TokenKind::Int(number) => Value::Int(*number),
            TokenKind::Str(text) => Value::Str(text.as_str().into()),
            TokenKind::Atom => Value::Atom(self.token.text.trim_start_matches(':').into()),
            TokenKind::True => Value::Bool(true),
            TokenKind::False => Value::Bool(false),
            TokenKind::Nil => Value::Nil,
            _ => return Err(self.unexpected()),
        };
        self.advance()?;
        Ok(value)
    }

    /// The parenthesised arguments of a call.
    fn args(&mut self) -> Result<Vec<Expr>, Error> {
        self.expect(TokenKind::LeftParen)?;
        let args = self.items(TokenKind::RightParen, Self::expr)?;
        self.expect(TokenKind::RightParen)?;
        Ok(args)
    }

    /// `[items]` or `[items | rest]`.
    fn list(&mut self) -> Result<Expr, Error> {
        self.expect(TokenKind::LeftBracket)?;
        let items = self.items(TokenKind::RightBracket, Self::expr)?;
        let mut rest = None;
        if self.token.kind == TokenKind::Bar {
            let pos = self.advance()?.pos;
            rest = Some((pos, Box::new(self.expr()?)));
        }
        self.expect(TokenKind::RightBracket)?;
        Ok(Expr::List { items, rest })
    }

    /// `%{key => value, ..}`.
    fn map(&mut self) -> Result<Expr, Error> {
        self.expect(TokenKind::PercentBrace)?;
        let entries = self.items(TokenKind::RightBrace, Self::entry)?;
        self.expect(TokenKind::RightBrace)?;
        Ok(Expr::Map(entries))
    }

    /// `key => value`, with where the key starts.
    fn entry(&mut self) -> Result<(Pos, Expr, Expr), Error> {
        let pos = self.token.pos;
        let key = self.expr()?;
        self.expect(TokenKind::FatArrow)?;
        Ok((pos, key, self.expr()?))
    }

    /// What `item` reads, with commas between, up to `close` or whatever else
    /// follows the last one.
    fn items<T>(
        &mut self,
        close: TokenKind,
        mut item: impl FnMut(&mut Self) -> Result<T, Error>,
    ) -> Result<Vec<T>, Error> {
        let mut items = Vec::new();
        while self.token.kind != close {
            items.push(item(self)?);
            if self.token.kind != TokenKind::Comma {
                break;
            }
            self.advance()?;
            // No trailing comma: another item has to follow.
            if self.token.kind == close {
                return Err(self.unexpected());
            }
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::MAX_DEPTH;
    use crate::ast::{Expr, Line};

    /// Parses and drops on a 2 MB thread, as the fuzz target might.
    /// A stack overflow here aborts the whole test run.
    fn parse_line(line: String) -> Result<(), String> {
        let source = format!("nailong main() {{\n{line}\n}}\n");
        thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || crate::parse(&source).map(drop).map_err(|e| e.to_string()))
            .expect("thread starts")
            .join()
            .expect("parse does not panic")
    }

    /// Each way of nesting one expression in another: (opening, closing).
    const NESTING: [(&str, &str); 41] = [
        ("(", ")"),
        ("-", ""),
        ("not ", ""),
        ("print(", ")"),
        // A parenthesised callee, and an argument of a later call in a chain.
        ("(", ")()"),
        ("f()(1, ", ")"),
        // The most stack per level: one operator of every precedence.
        ("true or true and 1 == 1 + 1 * (", ")"),
        ("if true { ", " }"),
        ("if ", " { }"),
        ("if true { } else { ", " }"),
        ("if true { } else if ", " { }"),
        // The same with blocks, which are deeper than parentheses.
        ("true or true and 1 == 1 + 1 * if true { ", " }"),
        // Closures, called and not.
        ("nailong() { ", " }"),
        ("nailong(a) { ", " }(1)"),
        ("true or true and 1 == 1 + 1 * nailong() { ", " }"),
        // Lists: an item, a later item, a rest, and the most stack per level.
        ("[", "]"),
        ("[1, ", "]"),
        ("[1 | ", "]"),
        ("true or true and 1 == 1 + 1 * [1 | ", "]"),
        // Tuples: the first item, the last, and the most stack per level.
        ("(", ", 1)"),
        ("(1, ", ")"),
        ("true or true and 1 == 1 + 1 * (1, ", ")"),
        // Maps: a key, a value, a later key, and the most stack per level.
        ("%{", " => 1}"),
        ("%{1 => ", "}"),
        ("%{1 => 2, ", " => 1}"),
        ("true or true and 1 == 1 + 1 * %{", " => 1}"),
        ("true or true and 1 == 1 + 1 * %{1 => ", "}"),
        // `match`: the value, an arm's expression and block, and the most stack
        // per level.
        ("match ", " { }"),
        ("match 1 { _ -> ", " }"),
        ("match 1 { _ -> { ", " } }"),
        ("true or true and 1 == 1 + 1 * match ", " { }"),
        ("true or true and 1 == 1 + 1 * match 1 { _ -> { ", " } }"),
        // `baobaolong`: the callee, an argument, and the most stack per level.
        ("baobaolong (", ")()"),
        ("baobaolong f(", ")"),
        ("true or true and 1 == 1 + 1 * baobaolong f(", ")"),
        // Both sides of `<-`, and the most stack per level.
        ("(", " <- 1)"),
        ("(1 <- ", ")"),
        ("true or true and 1 == 1 + 1 * (1 <- ", ")"),
        // `xiao qi`: an arm's expression and block, and the most stack per level.
        ("xiao qi { _ -> ", " }"),
        ("xiao qi { _ -> { ", " } }"),
        ("true or true and 1 == 1 + 1 * xiao qi { _ -> { ", " } }"),
    ];

    /// Each way of nesting one pattern in another.
    const PATTERN_NESTING: [(&str, &str); 6] = [
        ("(", ")"),
        ("(", ", 1)"),
        ("(1, ", ")"),
        ("[", "]"),
        ("[1, ", "]"),
        ("[1 | ", "]"),
    ];

    fn nested(open: &str, close: &str, levels: usize) -> String {
        format!("{}1{}", open.repeat(levels), close.repeat(levels))
    }

    #[test]
    fn nesting_up_to_the_limit_parses() {
        for (open, close) in NESTING {
            // The innermost `1` is a level too.
            assert_eq!(parse_line(nested(open, close, MAX_DEPTH - 1)), Ok(()));
        }
    }

    #[test]
    fn deeper_nesting_is_an_error() {
        for (open, close) in NESTING {
            for levels in [MAX_DEPTH, 100_000] {
                let error = parse_line(nested(open, close, levels)).unwrap_err();
                assert!(error.ends_with("nested too deeply"), "{error}");
            }
        }
    }

    // The `match` itself is one level, and the innermost `1` another.
    #[test]
    fn patterns_count_against_the_nesting_limit() {
        for (open, close) in PATTERN_NESTING {
            let arm = |levels| format!("match 1 {{ {} -> 1 }}", nested(open, close, levels));
            assert_eq!(parse_line(arm(MAX_DEPTH - 2)), Ok(()));
            for levels in [MAX_DEPTH - 1, 100_000] {
                let error = parse_line(arm(levels)).unwrap_err();
                assert!(error.ends_with("nested too deeply"), "{error}");
            }
        }
    }

    #[test]
    fn keywords_are_not_names() {
        let keywords = "nailong baobaolong let if else match true false nil and or not";
        for keyword in keywords.split(' ').chain(["xiao qi"]) {
            let error = parse_line(format!("let {keyword} = 1")).unwrap_err();
            assert_eq!(error, format!("2:5: unexpected `{keyword}`"));
        }
    }

    // A `.nl` program can't check this: git keeps their line endings as LF.
    #[test]
    fn end_of_line_errors_ignore_the_line_ending() {
        for ending in ["\n", "\r\n"] {
            let source = ["nailong main() {", "let x", "}"].join(ending);
            let error = crate::parse(&source).unwrap_err().to_string();
            assert_eq!(error, "2:6: unexpected end of line", "{ending:?}");
        }
    }

    #[test]
    fn long_flat_chains_have_no_limit() {
        for piece in ["1 + ", "1 * 1 - ", "true and ", "1 == 1 or ", "1 <- "] {
            assert_eq!(parse_line(format!("{}1", piece.repeat(100_000))), Ok(()));
        }
        let items = "1, ".repeat(100_000);
        assert_eq!(parse_line(format!("[{items}1 | []]")), Ok(()));
        assert_eq!(parse_line(format!("({items}1)")), Ok(()));
        let entries = "1 => 2, ".repeat(100_000);
        assert_eq!(parse_line(format!("%{{{entries}1 => 2}}")), Ok(()));
        let calls = "()".repeat(100_000);
        assert_eq!(parse_line(format!("f{calls}")), Ok(()));
        let arms = "if false { } else ".repeat(100_000);
        assert_eq!(parse_line(format!("{arms}{{ }}")), Ok(()));
        let arms = "1 -> 2\n".repeat(100_000);
        assert_eq!(parse_line(format!("match 1 {{\n{arms}}}")), Ok(()));
        let names: String = (0..100_000).map(|i| format!("a{i}, ")).collect();
        assert_eq!(parse_line(format!("match 1 {{ [{names}b] -> b }}")), Ok(()));
        let body = "let a = a + b\n".repeat(100_000);
        assert_eq!(parse_line(format!("nailong() {{\n{body}}}")), Ok(()));
    }

    /// What the closure that is all of `main` keeps, sorted.
    fn captures(source: &str) -> Vec<String> {
        let program = crate::parse(source).expect("source parses");
        let Some([Line::Expr(Expr::Closure(closure))]) =
            program.functions.get("main").map(|main| &main.body[..])
        else {
            panic!("main is one closure");
        };
        let mut captures: Vec<String> = closure.captures.iter().map(|n| n.to_string()).collect();
        captures.sort();
        captures
    }

    // What a closure keeps alive can't be seen from a `.nl` program.
    #[test]
    fn closures_capture_only_what_they_can_use() {
        let source = "nailong main() {
            nailong(p) {
                let a = a
                let b = 1
                if b { let c = 1 }
                c
                p
                nailong(q) { b + d + p + q }
                match e {
                    (f, g) -> nailong() { f + g }
                    h -> f
                    k -> k
                }
                g
            }
        }";
        // `f` and `g` are the pattern's inside its arm only.
        assert_eq!(captures(source), ["a", "c", "d", "e", "f", "g"]);
    }

    // The tree drops what is inside dragon syntax, but its names still count.
    #[test]
    fn names_in_dragon_syntax_are_captured() {
        let source = "nailong main() {
            nailong() {
                baobaolong a(b)
                c <- d
                xiao qi { (e, _) -> e + f }
            }
        }";
        assert_eq!(captures(source), ["a", "b", "c", "d", "f"]);
    }
}
