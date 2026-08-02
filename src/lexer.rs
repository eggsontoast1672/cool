use std::str::Chars;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    DelimBraceLeft,
    DelimBraceRight,
    DelimColon,
    DelimComma,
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

impl TokenKind {
    fn is_ident(&self) -> bool {
        matches!(
            self,
            Self::VariableIdentifierObject | Self::VariableIdentifierType
        )
    }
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

fn is_digit(ch: char) -> bool {
    '0' <= ch && ch <= '9'
}

/// Check if the given character can start an identifier.
///
/// # Examples
///
/// ```rust
/// use cool::lexer::is_ident_start;
///
/// assert!(is_ident_start('a'));   // Lowercase letters work
/// assert!(is_ident_start('G'));   // Uppercase letters too
/// assert!(is_ident_start('_'));   // Underscores too
/// assert!(!is_ident_start('6'));  // Not digits!
/// ```
pub fn is_ident_start(ch: char) -> bool {
    ('A' <= ch && ch <= 'Z') || ('a' <= ch && ch <= 'z') || ch == '_'
}

/// Check if the given character can be inside an identifier.
///
/// # Examples
///
/// ```rust
/// use cool::lexer::is_ident_middle;
///
/// assert!(is_ident_middle('a'));   // Lowercase letters work
/// assert!(is_ident_middle('G'));   // Uppercase letters too
/// assert!(is_ident_middle('_'));   // Underscores too
/// assert!(is_ident_middle('6'));  // Digits too, unlike `is_ident_start`
/// ```
pub fn is_ident_middle(ch: char) -> bool {
    is_ident_start(ch) || ('0' <= ch && ch <= '9')
}

/// Check if the given string is a type identifier.
///
/// According to the Cool specification, an identifier names a type if and only if its first
/// character is an uppercase letter, as outlined in section 10.1 on page 14. Note that this
/// function will not detect keywords, since that is not its job. The behavior is not specified if
/// the given string is not an identifier.
///
/// # Examples
///
/// ```rust
/// use cool::lexer::is_type_ident;
///
/// assert!(is_type_ident("SomeType"));     // This begins with a capital, so is a type
/// assert!(is_type_ident("SELF_TYPE"));    // Special type defined by the spec
/// assert!(!is_type_ident("notAType"));    // Begins with lowercase, so not a type
/// assert!(!is_type_ident("_also_not"));   // Begins with underscore, so not a type
/// assert!(!is_type_ident("self"));        // Special object identifier
/// ```
pub fn is_type_ident(ident: &str) -> bool {
    let first = ident.chars().next().expect("identifier cannot be empty");
    'A' <= first && first <= 'Z'
}

fn is_whitespace(ch: char) -> bool {
    ch == ' ' || ch == '\n' || ch == '\x0c' || ch == '\r' || ch == '\t' || ch == '\x0b'
}

/// Determine what kind of identifier a string is.
///
/// This function assumes that the string it has been given represents a valid identifier or
/// keyword.
fn get_ident_kind(ident: &str) -> TokenKind {
    match ident {
        "class" => TokenKind::KeywordClass,
        "else" => TokenKind::KeywordElse,
        "false" => TokenKind::KeywordFalse,
        "fi" => TokenKind::KeywordFi,
        "if" => TokenKind::KeywordIf,
        "in" => TokenKind::KeywordIn,
        "inherits" => TokenKind::KeywordInherits,
        "isvoid" => TokenKind::KeywordIsvoid,
        "let" => TokenKind::KeywordLet,
        "loop" => TokenKind::KeywordLoop,
        "pool" => TokenKind::KeywordPool,
        "then" => TokenKind::KeywordThen,
        "while" => TokenKind::KeywordWhile,
        "case" => TokenKind::KeywordCase,
        "esac" => TokenKind::KeywordEsac,
        "new" => TokenKind::KeywordNew,
        "of" => TokenKind::KeywordOf,
        "not" => TokenKind::KeywordNot,
        "true" => TokenKind::KeywordTrue,
        _ if is_type_ident(ident) => TokenKind::VariableIdentifierType,
        _ => TokenKind::VariableIdentifierObject,
    }
}

/// An unrecoverable error generated while lexing.
#[derive(Debug, PartialEq)]
pub enum Error {
    EOFInsideComment,
    EOFInsideString,
    NewlineInsideString,
    NullInsideString,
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

    fn next_token(&mut self) -> Option<Result<Token, Error>> {
        if let Err(e) = self.skip_ignored_chars() {
            return Some(Err(e));
        }

        let token = match self.chars.next()? {
            '{' => Ok(Token::new(TokenKind::DelimBraceLeft)),
            '}' => Ok(Token::new(TokenKind::DelimBraceRight)),
            ':' => Ok(Token::new(TokenKind::DelimColon)),
            ',' => Ok(Token::new(TokenKind::DelimComma)),
            '(' => Ok(Token::new(TokenKind::DelimParenLeft)),
            ')' => Ok(Token::new(TokenKind::DelimParenRight)),
            ';' => Ok(Token::new(TokenKind::DelimSemicolon)),
            '.' => Ok(Token::new(TokenKind::OperatorDot)),
            '@' => Ok(Token::new(TokenKind::OperatorAt)),
            '~' => Ok(Token::new(TokenKind::OperatorTilde)),
            '*' => Ok(Token::new(TokenKind::OperatorStar)),
            '/' => Ok(Token::new(TokenKind::OperatorSlash)),
            '+' => Ok(Token::new(TokenKind::OperatorPlus)),
            '-' => Ok(Token::new(TokenKind::OperatorMinus)),
            '=' => Ok(Token::new(TokenKind::OperatorEqual)),
            '"' => self.next_string(),

            '<' => match self.peek_char() {
                Some('=') => {
                    self.chars.next();
                    Ok(Token::new(TokenKind::OperatorLessEqual))
                }
                Some('-') => {
                    self.chars.next();
                    Ok(Token::new(TokenKind::OperatorArrow))
                }
                _ => Ok(Token::new(TokenKind::OperatorLess)),
            },

            ch if is_digit(ch) => Ok(self.next_number(ch)),
            ch if is_ident_start(ch) => Ok(self.next_ident(ch)),
            ch => Ok(Token::with_lexeme(TokenKind::Invalid, ch)),
        };

        Some(token)
    }

    /// Skip all whitespace and comments.
    ///
    /// This operation is indeed fallible. Consult [`Self::skip_multi_line_comment`] to see why.
    fn skip_ignored_chars(&mut self) -> Result<(), Error> {
        loop {
            self.skip_whitespace();

            if self.stream_starts_with("--") {
                self.skip_single_line_comment();
            } else if self.stream_starts_with("(*") {
                self.skip_multi_line_comment()?;
            } else {
                break;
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
        while let Some(ch) = self.chars.next()
            && ch != '\n'
        {}
    }

    /// Skip past the next multi line comment.
    ///
    /// This function assumes that the "(*" has already been located at the start of the stream, so
    /// that the consumption of a multi line comment is appropriate. Note that this operation is
    /// fallible, since it is an unrecoverable lexing error to reach EOF while inside of a multi
    /// line comment.
    fn skip_multi_line_comment(&mut self) -> Result<(), Error> {
        self.chars.nth(1);

        let mut nesting_depth = 1;

        while nesting_depth > 0 {
            // All we have to do is check the condition here. Since lexing ends as soon as we
            // encounter this error, there is no state that we need to preserve. Therefore whatever
            // the rest of the function does is not of any concern.
            if self.peek_char().is_none() {
                return Err(Error::EOFInsideComment);
            }

            if self.stream_starts_with("(*") {
                self.chars.nth(1);
                nesting_depth += 1;
            } else if self.stream_starts_with("*)") {
                self.chars.nth(1);
                nesting_depth -= 1;
            } else {
                self.chars.next();
            }
        }

        Ok(())
    }

    /// Consume the next string literal.
    ///
    /// This function assumes that the opening quotation mark has been consumed already.
    fn next_string(&mut self) -> Result<Token, Error> {
        let mut lexeme = String::new();

        loop {
            match self.chars.next() {
                None => return Err(Error::EOFInsideString),
                Some('\n') => return Err(Error::NewlineInsideString),
                Some('\0') => return Err(Error::NullInsideString),
                Some('"') => break,
                Some(ch) => lexeme.push(ch),
            }
        }

        Ok(Token::with_lexeme(TokenKind::VariableString, lexeme))
    }

    fn next_number(&mut self, first: char) -> Token {
        assert!(is_digit(first));

        let mut lexeme = first.to_string();

        while let Some(ch) = self.peek_char()
            && is_digit(ch)
        {
            lexeme.push(ch);
            self.chars.next();
        }

        Token::with_lexeme(TokenKind::VariableInteger, lexeme)
    }

    /// Consume the next identifier or keyword.
    ///
    /// The precondition for this function is that `first` satisfies [`is_ident_start`].
    fn next_ident(&mut self, first: char) -> Token {
        assert!(is_ident_start(first));

        let mut ident = first.to_string();

        while let Some(ch) = self.peek_char() {
            if is_ident_middle(ch) {
                ident.push(ch);
                self.chars.next();
            } else {
                break;
            }
        }

        let kind = get_ident_kind(&ident);

        if kind.is_ident() {
            Token::with_lexeme(kind, ident)
        } else {
            Token::new(kind)
        }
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
    type Item = Result<Token, Error>;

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
pub fn tokenize_source(source: &str) -> Result<Vec<Token>, Error> {
    Lexer::new(source).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_starts_with() {
        let source = "Hello, world!";
        let lexer = Lexer::new(source);

        assert!(lexer.stream_starts_with("Hello"));
        assert!(!lexer.stream_starts_with("Goodbye"));
        assert!(!lexer.stream_starts_with("Ha"));
    }
}
