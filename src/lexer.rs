use std::collections::VecDeque;
use std::iter::Peekable;
use std::str::Chars;

/// A peekable iterator to arbitrary depth.
///
/// While the Rust standard library already contains a peeking iterator adapter (see
/// [`std::iter::Peekable`]), its main flaw is that it can only peek one element at a time. This
/// type aims to implement similar behavior but for arbitrarily many elements ahead.
struct ArbitraryPeekable<I>
where
    I: Iterator,
{
    iter: I,

    /// The usage of this buffer was inspired by the POSIX function `ungetc`. For arbitrary
    /// iterators, peeking is a lie since the data may not even exist in memory until we call
    /// `next`. The best we can do is save the element in a buffer and return a reference to
    /// simulate peeking into some kind of storage.
    buf: VecDeque<<I as Iterator>::Item>,
}

impl<I> ArbitraryPeekable<I>
where
    I: Iterator,
{
    fn new(iter: I) -> Self {
        Self {
            iter,
            buf: VecDeque::new(),
        }
    }

    fn peek(&mut self) -> Option<&<I as Iterator>::Item> {
        self.peek_n(0)
    }

    fn peek_n(&mut self, n: usize) -> Option<&<I as Iterator>::Item> {
        while self.buf.len() <= n {
            match self.iter.next() {
                Some(item) => self.buf.push_back(item),
                None => break,
            }
        }

        self.buf.get(n)
    }
}

impl<I> Iterator for ArbitraryPeekable<I>
where
    I: Iterator,
{
    type Item = <I as Iterator>::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(item) = self.buf.pop_front() {
            return Some(item);
        } else {
            self.iter.next()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    DelimBraceLeft,
    DelimBraceRight,
    DelimColon,
    DelimParenLeft,
    DelimParenRight,
    DelimSemicolon,
    KeywordClass,
    KeywordElse,
    KeywordFalse,
    KeywordFi,
    KeywordIf,
    KeywordIn,
    KeywordInherits,
    KeywordIsvoid,
    KeywordLet,
    KeywordLoop,
    KeywordPool,
    KeywordThen,
    KeywordWhile,
    KeywordCase,
    KeywordEsac,
    KeywordNew,
    KeywordOf,
    KeywordNot,
    KeywordTrue,
    OperatorDot,
    OperatorAt,
    OperatorTilde,
    OperatorStar,
    OperatorSlash,
    OperatorPlus,
    OperatorMinus,
    OperatorLessEqual,
    OperatorLess,
    OperatorEqual,
    OperatorArrow,
    VariableIdentifierObject,
    VariableIdentifierType,
    VariableInteger,
    VariableString,
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: Option<String>,
}

impl Token {
    pub const fn new(kind: TokenKind) -> Self {
        Self { kind, lexeme: None }
    }

    pub fn with_lexeme(kind: TokenKind, lexeme: impl Into<String>) -> Self {
        Self {
            kind,
            lexeme: Some(lexeme.into()),
        }
    }
}

impl TokenKind {
    pub fn is_literal(&self) -> bool {
        matches!(self, TokenKind::VariableInteger)
    }
}

const fn is_whitespace(ch: char) -> bool {
    ch == '\n' || ch == '\x0c' || ch == '\r' || ch == '\t' || ch == '\x0b'
}

struct Lexer<'a> {
    chars: Chars<'a>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            chars: source.chars(),
        }
    }

    fn next_token(&mut self) -> Option<Result<Token, ()>> {
        if let Err(()) = self.skip_ignored_chars() {
            return Some(Err(()));
        }

        let token = match self.chars.next()? {
            '{' => Token::new(TokenKind::DelimBraceLeft),
            '}' => Token::new(TokenKind::DelimBraceRight),
            ':' => Token::new(TokenKind::DelimColon),
            '(' => Token::new(TokenKind::DelimParenLeft),
            ')' => Token::new(TokenKind::DelimParenRight),
            ';' => Token::new(TokenKind::DelimSemicolon),
            '.' => Token::new(TokenKind::OperatorDot),
            '@' => Token::new(TokenKind::OperatorAt),
            '~' => Token::new(TokenKind::OperatorTilde),
            '*' => Token::new(TokenKind::OperatorStar),
            '/' => Token::new(TokenKind::OperatorSlash),
            '+' => Token::new(TokenKind::OperatorPlus),
            '-' => Token::new(TokenKind::OperatorMinus),
            '<' => Token::new(TokenKind::OperatorLess),
            '=' => Token::new(TokenKind::OperatorEqual),
            ch => Token::with_lexeme(TokenKind::Invalid, ch),
        };

        Some(Ok(token))
    }

    /// Skip all whitespace and comments.
    ///
    /// This operation is indeed fallible. Consult [`Self::skip_multi_line_comment`] to see why.
    fn skip_ignored_chars(&mut self) -> Result<(), ()> {
        while self.peek_char().is_some() {
            self.skip_whitespace();

            if self.stream_starts_with("--") {
                self.skip_single_line_comment();
            } else if self.stream_starts_with("(*") {
                self.skip_multi_line_comment()?;
            }
        }

        Ok(())
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek_char() {
            if is_whitespace(ch) {
                self.chars.next();
            } else {
                break;
            }
        }
    }

    /// Skip past the next single line comment.
    ///
    /// This function assumes that the "--" has already been located at the start of the stream, so
    /// that the consumption of a comment on this line is appropriate.
    fn skip_single_line_comment(&mut self) {
        while let Some(ch) = self.chars.next() {
            if ch == '\n' {
                break;
            }
        }
    }

    /// Skip past the next multi line comment.
    ///
    /// This function assumes that the "(*" has already been located at the start of the stream, so
    /// that the consumption of a multi line comment is appropriate. Note that this operation is
    /// fallible, since it is an unrecoverable lexing error to reach EOF while inside of a multi
    /// line comment.
    fn skip_multi_line_comment(&mut self) -> Result<(), ()> {
        self.chars.nth(1);

        let mut nesting_depth = 1;

        while nesting_depth > 0 {
            // All we have to do is check the condition here. Since lexing ends as soon as we
            // encounter this error, there is no state that we need to preserve. Therefore whatever
            // the rest of the function does is not of any concern.
            if self.peek_char().is_none() {
                return Err(());
            }

            if self.stream_starts_with("(*") {
                self.chars.nth(1);
                nesting_depth += 1;
            } else if self.stream_starts_with("*)") {
                self.chars.nth(1);
                nesting_depth -= 1;
            } else {
                self.next();
            }
        }

        Ok(())
    }

    fn peek_char(&mut self) -> Option<char> {
        self.peek_char_depth(0)
    }

    fn peek_char_depth(&mut self, depth: usize) -> Option<char> {
        self.chars.clone().nth(depth)
    }

    fn stream_starts_with(&self, prefix: &str) -> bool {
        let mut num_iterations = 0;

        for (lhs, rhs) in self.chars.clone().zip(prefix.chars()) {
            num_iterations += 1;
            if lhs != rhs {
                return false;
            }
        }

        num_iterations == prefix.len()
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token, ()>;

    /// Try to get the next token.
    ///
    /// There are certain combinations of characters that produce unrecoverable errors in the
    /// stream. For instance, an unescaped newline while lexing a string is considered an
    /// unrecoverable error. For this reason, if this function ever returns an [`Err`] variant, the
    /// rest of the stream must be treated as invalid.
    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

/// Tokenize a source code string.
///
/// Most invalid tokens will not cause this function to return an error. Rather, they will generate
/// invalid tokens in the stream which are later handled by the parser. However, some errors are not
/// recoverable, and if such a case is encountered, an error is returned.
pub fn tokenize_source(source: &str) -> Result<Vec<Token>, ()> {
    Lexer::new(source).collect()
}
