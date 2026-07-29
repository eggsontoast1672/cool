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

pub fn tokenize_source(source: &str) -> Result<Vec<Token>, ()> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            c if c.is_whitespace() => {
                chars.next();
            }
            '-' => {
                chars.next();
                if chars.peek() == Some(&'-') {
                    chars.next();
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch == '\n' {
                            break;
                        }
                        chars.next();
                    }
                }
            }
            '{' => {
                tokens.push(Token::new(TokenKind::DelimBraceLeft));
                chars.next();
            }
            '}' => {
                tokens.push(Token::new(TokenKind::DelimBraceRight));
                chars.next();
            }
            '(' => {
                tokens.push(Token::new(TokenKind::DelimParenLeft));
                chars.next();
            }
            ')' => {
                tokens.push(Token::new(TokenKind::DelimParenRight));
                chars.next();
            }
            ';' => {
                tokens.push(Token::new(TokenKind::DelimSemicolon));
                chars.next();
            }
            ':' => {
                tokens.push(Token::new(TokenKind::SymbolColon));
                chars.next();
            }
            c if c.is_ascii_digit() => {
                let mut literal = String::new();
                while let Some(&digit) = chars.peek() {
                    if digit.is_ascii_digit() {
                        literal.push(digit);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::with_lexeme(TokenKind::VariableInteger, literal));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut text = String::new();
                while let Some(&next_ch) = chars.peek() {
                    if next_ch.is_ascii_alphanumeric() || next_ch == '_' {
                        text.push(next_ch);
                        chars.next();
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
                tokens.push(token);
            }
            _ => {
                chars.next();
            }
        }
    }

    Ok(tokens)
}
