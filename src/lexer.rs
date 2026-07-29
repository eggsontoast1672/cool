use std::iter::Peekable;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    DelimBraceLeft,
    DelimBraceRight,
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
    SymbolColon,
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

fn consume_and_return<I>(stream: &mut I, kind: TokenKind) -> Token
where
    I: Iterator,
{
    stream.next();
    Token::new(kind)
}

fn get_next_token<I>(stream: &mut Peekable<I>) -> Option<Token>
where
    I: Iterator<Item = char>,
{
    let ch = stream.next()?;

    match ch {
        c if c.is_whitespace() => {
            stream.next();
        }
        '-' => {
            stream.next();
            if stream.peek() == Some(&'-') {
                stream.next();
                while let Some(&next_ch) = stream.peek() {
                    if next_ch == '\n' {
                        break;
                    }
                    stream.next();
                }
            }
        }
        '{' => return Some(Token::new(TokenKind::DelimBraceLeft)),
        '}' => return Some(Token::new(TokenKind::DelimBraceRight)),
        '(' => return Some(Token::new(TokenKind::DelimParenLeft)),
        ')' => return Some(Token::new(TokenKind::DelimParenRight)),
        ';' => return Some(Token::new(TokenKind::DelimSemicolon)),
        ':' => return Some(Token::new(TokenKind::SymbolColon)),
        c if c.is_ascii_digit() => {
            let mut literal = String::new();
            while let Some(&digit) = stream.peek() {
                if digit.is_ascii_digit() {
                    literal.push(digit);
                    stream.next();
                } else {
                    break;
                }
            }

            return Some(Token::with_lexeme(TokenKind::VariableInteger, literal));
        }
        c if c.is_ascii_alphabetic() || c == '_' => {
            let mut text = String::new();
            while let Some(&next_ch) = stream.peek() {
                if next_ch.is_ascii_alphanumeric() || next_ch == '_' {
                    text.push(next_ch);
                    stream.next();
                } else {
                    break;
                }
            }

            let kind = match text.as_str() {
                "class" => TokenKind::KeywordClass,
                "inherits" => TokenKind::KeywordInherits,
                _ => TokenKind::VariableIdentifierObject,
            };

            let token = if matches!(kind, TokenKind::VariableIdentifierObject) {
                Token::with_lexeme(kind, text)
            } else {
                Token::new(kind)
            };

            return Some(token);
        }
        _ => {
            stream.next();
        }
    }

    get_next_token(stream)
}

pub fn tokenize_source(source: &str) -> Result<Vec<Token>, ()> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();

    while let Some(token) = get_next_token(&mut chars) {
        tokens.push(token);
    }

    Ok(tokens)
}
