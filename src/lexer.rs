//! Turns source text into tokens, one at a time.
//!
//! The newline rules live here, so the parser only sees a `Newline` where one
//! really ends a line of a block or of the file.

use crate::error::{Error, Pos};

#[derive(Debug, PartialEq)]
pub(crate) enum TokenKind {
    Int(i64),
    /// The contents, with escapes already replaced.
    Str(String),
    Name,
    /// `:` and a word, both in the token's text.
    Atom,

    // Keywords
    Nailong,
    Let,
    True,
    False,
    Nil,
    And,
    Or,
    Not,
    If,
    Else,
    Match,
    Baobaolong,
    /// `xiao qi`, one keyword made of two words.
    XiaoQi,

    // Punctuation and operators
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Bar,
    Comma,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    /// `%{`, which opens a map.
    PercentBrace,
    /// `=>`
    FatArrow,
    /// `->`
    Arrow,
    /// `<-`
    Send,
    Equals,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    Newline,
    Eof,
}

impl TokenKind {
    /// Whether a line ending right after this token carries on to the next line.
    fn continues_line(&self) -> bool {
        use TokenKind::*;
        matches!(
            self,
            // `Newline` is here so that blank lines give only one token.
            Newline
                | LeftBrace
                | Bar
                | Comma
                | And
                | Or
                | Plus
                | Minus
                | Star
                | Slash
                | Percent
                | Equals
                | FatArrow
                | Arrow
                | Send
                | EqualEqual
                | BangEqual
                | Less
                | LessEqual
                | Greater
                | GreaterEqual
        )
    }

    /// Whether an expression can end with this token.
    fn ends_value(&self) -> bool {
        use TokenKind::*;
        matches!(
            self,
            Int(_)
                | Str(_)
                | Name
                | Atom
                | True
                | False
                | Nil
                | RightParen
                | RightBrace
                | RightBracket
        )
    }
}

#[derive(Debug)]
pub(crate) struct Token<'a> {
    pub kind: TokenKind,
    pub pos: Pos,
    /// The token as written, for names and error messages.
    pub text: &'a str,
}

#[derive(Clone)]
pub(crate) struct Lexer<'a> {
    /// The source not read yet.
    rest: &'a str,
    /// Where `rest` starts.
    pos: Pos,
    /// The brackets still open, `%` standing for `%{`. The innermost decides
    /// whether newlines count.
    brackets: Vec<char>,
    /// False where a newline would be ignored, as at the start of the file.
    newline_counts: bool,
    /// Whether the last token ended a value, which makes a `-` after it binary.
    after_value: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Lexer {
            // Some Windows editors start files with this invisible mark.
            rest: source.strip_prefix('\u{feff}').unwrap_or(source),
            pos: Pos::START,
            brackets: Vec::new(),
            newline_counts: false,
            after_value: false,
        }
    }

    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let mut chars = self.rest.chars();
        let c = chars.next()?;
        self.rest = chars.as_str();
        if c == '\n' {
            self.pos.line += 1;
            self.pos.col = 1;
        // The `\r` of a Windows line ending takes no column, so errors at the
        // end of a line are in the same place as with `\n` alone.
        } else if !(c == '\r' && self.peek() == Some('\n')) {
            self.pos.col += 1;
        }
        Some(c)
    }

    /// Reads the next character only if it is `wanted`.
    fn eat(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(wanted);
        if found {
            self.bump();
        }
        found
    }

    fn eat_while(&mut self, wanted: impl Fn(char) -> bool) {
        while self.peek().is_some_and(&wanted) {
            self.bump();
        }
    }

    /// Reads the rest of `xiao qi`, only if spaces or tabs and the word `qi`
    /// come next.
    fn eat_qi(&mut self) -> bool {
        let spaced = self.rest.trim_start_matches([' ', '\t']);
        let Some(after) = spaced.strip_prefix("qi") else {
            return false;
        };
        if after.starts_with(in_word) {
            return false;
        }
        while self.rest.len() > after.len() {
            self.bump();
        }
        true
    }

    pub fn next_token(&mut self) -> Result<Token<'a>, Error> {
        // Each turn of the loop reads one token or skips one thing.
        loop {
            let start = self.rest;
            let pos = self.pos;
            let Some(c) = self.bump() else {
                return Ok(Token {
                    kind: TokenKind::Eof,
                    pos,
                    text: "",
                });
            };
            let kind = match c {
                // `\r` is the first half of a Windows line ending.
                ' ' | '\t' | '\r' => continue,
                '/' if self.eat('/') => {
                    self.eat_while(|c| c != '\n');
                    continue;
                }
                '\n' => {
                    let enclosed = matches!(self.brackets.last(), Some('(' | '[' | '%'));
                    if !self.newline_counts || enclosed {
                        continue;
                    }
                    TokenKind::Newline
                }
                '(' => {
                    self.brackets.push(c);
                    TokenKind::LeftParen
                }
                '{' => {
                    self.brackets.push(c);
                    TokenKind::LeftBrace
                }
                '[' => {
                    self.brackets.push(c);
                    TokenKind::LeftBracket
                }
                // The parser rejects brackets that don't match.
                ')' => {
                    self.brackets.pop();
                    TokenKind::RightParen
                }
                '}' => {
                    self.brackets.pop();
                    TokenKind::RightBrace
                }
                ']' => {
                    self.brackets.pop();
                    TokenKind::RightBracket
                }
                '|' => TokenKind::Bar,
                ',' => TokenKind::Comma,
                '+' => TokenKind::Plus,
                '-' if self.eat('>') => TokenKind::Arrow,
                '-' => TokenKind::Minus,
                '*' => TokenKind::Star,
                '/' => TokenKind::Slash,
                '%' if self.eat('{') => {
                    self.brackets.push(c);
                    TokenKind::PercentBrace
                }
                '%' => TokenKind::Percent,
                '=' if self.eat('>') => TokenKind::FatArrow,
                '=' if self.eat('=') => TokenKind::EqualEqual,
                '=' => TokenKind::Equals,
                '!' if self.eat('=') => TokenKind::BangEqual,
                '<' if self.eat('=') => TokenKind::LessEqual,
                // Always one token: `x < -1` needs its space to compare.
                '<' if self.eat('-') => TokenKind::Send,
                '<' => TokenKind::Less,
                '>' if self.eat('=') => TokenKind::GreaterEqual,
                '>' => TokenKind::Greater,
                '"' => TokenKind::Str(self.string(pos)?),
                '0'..='9' => {
                    self.eat_while(|c| c.is_ascii_digit());
                    // All digits, so the only way to fail is being too big.
                    let number = consumed(start, self.rest)
                        .parse()
                        .map_err(|_| Error::new(pos, "integer too large"))?;
                    TokenKind::Int(number)
                }
                // Any word, keywords too. A `:` without one falls to the last arm.
                ':' if self.peek().is_some_and(starts_word) => {
                    self.eat_while(in_word);
                    TokenKind::Atom
                }
                c if starts_word(c) => {
                    self.eat_while(in_word);
                    match consumed(start, self.rest) {
                        "nailong" => TokenKind::Nailong,
                        "let" => TokenKind::Let,
                        "true" => TokenKind::True,
                        "false" => TokenKind::False,
                        "nil" => TokenKind::Nil,
                        "and" => TokenKind::And,
                        "or" => TokenKind::Or,
                        "not" => TokenKind::Not,
                        "if" => TokenKind::If,
                        "else" => TokenKind::Else,
                        "match" => TokenKind::Match,
                        "baobaolong" => TokenKind::Baobaolong,
                        // Each word on its own is an ordinary name.
                        "xiao" if self.eat_qi() => TokenKind::XiaoQi,
                        _ => TokenKind::Name,
                    }
                }
                _ => return Err(Error::new(pos, format!("unexpected character {c:?}"))),
            };
            // Only a binary operator carries a line on, so a unary `-` doesn't.
            let unary_minus = kind == TokenKind::Minus && !self.after_value;
            self.newline_counts = unary_minus || !kind.continues_line();
            self.after_value = kind.ends_value();
            return Ok(Token {
                kind,
                pos,
                text: consumed(start, self.rest),
            });
        }
    }

    /// Reads a string after its opening quote, which is at `quote`.
    fn string(&mut self, quote: Pos) -> Result<String, Error> {
        let unterminated = || Error::new(quote, "unterminated string");
        let mut text = String::new();
        loop {
            let pos = self.pos;
            match self.bump().ok_or_else(unterminated)? {
                '"' => return Ok(text),
                '\n' => return Err(unterminated()),
                '\\' => text.push(match self.bump().ok_or_else(unterminated)? {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '\\' => '\\',
                    '"' => '"',
                    // A backslash at the end of a line, LF or CRLF.
                    '\n' => return Err(unterminated()),
                    '\r' if self.peek() == Some('\n') => return Err(unterminated()),
                    other => {
                        let message = format!("unknown escape \\{}", other.escape_debug());
                        return Err(Error::new(pos, message));
                    }
                }),
                c => text.push(c),
            }
        }
    }
}

fn starts_word(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn in_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The part of `start` that has been read, given that `rest` is what remains of it.
fn consumed<'a>(start: &'a str, rest: &str) -> &'a str {
    start.get(..start.len() - rest.len()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn newlines(source: &str) -> usize {
        let mut lexer = Lexer::new(source);
        let mut count = 0;
        loop {
            match lexer.next_token().expect("source lexes").kind {
                TokenKind::Eof => return count,
                TokenKind::Newline => count += 1,
                _ => {}
            }
        }
    }

    #[test]
    fn newlines_count_in_braces_but_not_in_parentheses_or_brackets() {
        assert_eq!(newlines("(a\nb)"), 0);
        assert_eq!(newlines("[\na\n|\nb\n]"), 0);
        assert_eq!(newlines("a |\nb"), 0);
        assert_eq!(newlines("[{a\nb}\n]"), 1);
        assert_eq!(newlines("({a\nb})"), 1);
        assert_eq!(newlines("({(a\nb)\n})"), 1);
        assert_eq!(newlines("%{\na\n=>\nb\n}"), 0);
        assert_eq!(newlines("a =>\nb"), 0);
        assert_eq!(newlines("a ->\nb"), 0);
        assert_eq!(newlines("a <-\nb"), 0);
        assert_eq!(newlines("{%{a => {b\nc}\n}}"), 1);
        // The map's `}` closes only the map.
        assert_eq!(newlines("{%{}\nb}"), 1);
        assert_eq!(newlines("(%{}\nb)"), 0);
        // A `-` after it is binary, so the line carries on.
        assert_eq!(newlines("{%{} -\nb}"), 0);
        assert_eq!(newlines("\n\na\n\n// comment\n\nb +\nc"), 1);
    }
}
