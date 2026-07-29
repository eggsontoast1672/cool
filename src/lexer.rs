use std::collections::VecDeque;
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

/// The type of the source character stream.
///
/// Another natural design choice here would have been to make each stream manipulation function
/// generic over the iterator. In my opinion, this is unnecessarily complicated since they will only
/// ever be instantiated once. If I ever need to change the iterator I am using, I need only change
/// it here.
type Stream<'a> = ArbitraryPeekable<Chars<'a>>;

fn get_next_token(stream: &mut Stream) -> Option<Token> {
    let token = match stream.next()? {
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

    Some(token)
}

pub fn tokenize_source(source: &str) -> Result<Vec<Token>, ()> {
    let mut tokens = Vec::new();
    let mut chars = ArbitraryPeekable::new(source.chars());

    while let Some(token) = get_next_token(&mut chars) {
        tokens.push(token);
    }

    Ok(tokens)
}
