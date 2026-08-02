use crate::ast;
use crate::lexer::{self, Token, TokenKind};

#[derive(Debug, PartialEq)]
pub enum Error {
    UnexpectedToken(Token),
    UnexpectedEOF,
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn parse_tokens(tokens: &[Token]) -> Result<ast::Program> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

/// Parse a Cool program from source code.
pub fn parse_source(source: &str) -> Result<ast::Program> {
    let tokens = lexer::tokenize_source(source).expect("todo");
    let mut parser = Parser::new(&tokens);
    parser.parse_program()
}

/// A wrapper around an array of tokens which supports stream-like operations.
struct TokenStream<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl<'a> TokenStream<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    /// Return true if there are more tokens in the stream, false otherwise.
    fn has_tokens(&self) -> bool {
        self.position < self.tokens.len()
    }

    /// Return true if the next token has the specified kind, false otherwise.
    fn check(&self, kind: TokenKind) -> bool {
        matches!(self.tokens.get(self.position), Some(token) if token.kind == kind)
    }

    /// Advance the stream to the next token.
    fn advance(&mut self) {
        // We will only advance the cursor if the position has not exceeded the length of the tokens
        // slice. After all, why keep incrementing it ad infinitum if there is no more data to
        // consume?
        if self.has_tokens() {
            self.position += 1;
        }
    }

    /// Consume the next token in the stream and return it if its kind matches the given kind, or
    /// generate an error if the kinds do not match.
    ///
    /// For a function that does not generate an error when the next token does not match specified
    /// kind, consider using [`Self::consume_opt`].
    fn consume(&mut self, kind: TokenKind) -> Result<&'a Token> {
        let Some(token) = self.tokens.get(self.position) else {
            return Err(Error::UnexpectedEOF);
        };

        if token.kind == kind {
            self.advance();
            Ok(token)
        } else {
            let token = token.clone();
            Err(Error::UnexpectedToken(token))
        }
    }

    /// If the kind of the next token in the stream matches the kind given, consume the token and
    /// return `true`. If not, leave the stream unchanged and return `false`.
    ///
    /// This function is marked as `must_use` since it is typically an error to optionally consume a
    /// token but not act on the information of whether or not it was consumed. For a version that
    /// consumes a token of a particular kind but generates an error if it is not present, refer to
    /// [`Self::consume`].
    #[must_use]
    fn consume_opt(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }
}

struct Parser<'a> {
    stream: TokenStream<'a>,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self {
            stream: TokenStream::new(tokens),
        }
    }

    fn parse_program(&mut self) -> Result<ast::Program> {
        let mut classes = Vec::new();
        let required_first = self.parse_class_decl()?;
        self.stream.consume(TokenKind::DelimSemicolon)?;
        classes.push(required_first);

        while self.stream.has_tokens() {
            let decl = self.parse_class_decl()?;
            // TODO: There is some duplication here with the error message.
            self.stream.consume(TokenKind::DelimSemicolon)?;
            classes.push(decl);
        }

        Ok(ast::Program {
            classes,
        })
    }

    fn parse_class_decl(&mut self) -> Result<ast::ClassDeclaration> {
        self.stream.consume(TokenKind::KeywordClass)?;

        let name = self.parse_type_ident()?;
        let parent = if self.stream.consume_opt(TokenKind::KeywordInherits) {
            let parent = self.parse_type_ident()?;
            Some(parent)
        } else {
            None
        };

        self.stream.consume(TokenKind::DelimBraceLeft)?;

        let features = Vec::new();

        // while !self.stream.check(TokenKind::DelimBraceRight) {
        //     let feature_decl = self.parse_feature_decl()?;
        //     self.stream.consume(TokenKind::DelimSemicolon, "Expected ';' after feature")?;
        //     features.push(feature_decl);
        // }

        self.stream.consume(TokenKind::DelimBraceRight)?;

        Ok(ast::ClassDeclaration {
            name,
            parent,
            features,
        })
    }

    fn parse_feature_decl(&mut self) -> Result<ast::FeatureDeclaration> {
        let name = self.parse_object_ident()?;

        self.stream.consume(TokenKind::DelimParenLeft)?;

        let params = if !self.stream.consume_opt(TokenKind::DelimParenRight) {
            let mut params = Vec::new();
            let first = self.parse_formal()?;
            params.push(first);

            while self.stream.consume_opt(TokenKind::DelimComma) {}

            while !self.stream.check(TokenKind::DelimParenRight) {
                let param = self.parse_formal()?;
                params.push(param);
            }
            params
        } else {
            Vec::new()
        };

        self.stream.consume(TokenKind::DelimParenRight)?;
        self.stream.consume(TokenKind::DelimColon)?;

        let return_type = self.parse_type_ident()?;

        self.stream.consume(TokenKind::DelimBraceLeft)?;

        let body = self.parse_expr()?;

        self.stream.consume(TokenKind::DelimBraceRight)?;
        self.stream.consume(TokenKind::DelimSemicolon)?;

        Ok(ast::FeatureDeclaration::Method {
            name,
            parameters: Vec::new(),
            return_type,
            body: Box::new(body),
        })
    }

    fn parse_formal(&mut self) -> Result<ast::Declarator> {
        let var_name = self.parse_object_ident()?;
        self.stream.consume(TokenKind::DelimColon)?;
        let type_name = self.parse_type_ident()?;
        Ok(ast::Declarator {
            identifier: var_name,
            type_name,
        })
    }

    fn parse_expr(&mut self) -> Result<ast::Expression> {
        Ok(ast::Expression::IntLiteral(69))
    }

    fn parse_type_ident(&mut self) -> Result<String> {
        let token = self.stream.consume(TokenKind::VariableIdentifierType)?;
        // FIXME: Our first clone of the project. Scary! This could get expensive if the type
        // identifiers get really long in the source code, but I do not forsee that becoming an
        // issue for a very long time.
        let lexeme = token.lexeme.clone().expect("type identifiers should have lexemes");
        Ok(lexeme)
    }

    fn parse_object_ident(&mut self) -> Result<String> {
        Ok(String::from("peepee poopoo"))
    }
}
