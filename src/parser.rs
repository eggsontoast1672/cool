use crate::ast;
use crate::lexer::{self, Token, TokenKind};

type Error = ();
type Result<T> = std::result::Result<T, Error>;

pub fn parse_tokens(tokens: &[Token]) -> Result<ast::Program> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

/// Parse a Cool program from source code.
pub fn parse_source(source: &str) -> Result<ast::Program> {
    let tokens = lexer::tokenize_source(source).map_err(|_| ())?;
    let mut parser = Parser::new(&tokens);
    parser.parse_program()
}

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
        match self.tokens.get(self.position) {
            Some(token) if token.kind == kind => true,
            Some(_) | None => false,
        }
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

    /// Consume a token, and generate an error if it is not present.
    ///
    /// For a function that does not generate an error when the next token does not match specified
    /// kind, consider using [`Self::consume_opt`].
    fn consume(&mut self, kind: TokenKind, message: &str) -> Result<()> {
        if !self.check(kind) {
            eprintln!("[ERROR] {}", message);
            Err(())
        } else {
            if self.has_tokens() {
                self.position += 1;
            }

            Ok(())
        }
    }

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
        self.stream.consume(
            TokenKind::DelimSemicolon,
            "Expected ';' after class declaration",
        )?;
        classes.push(required_first);

        while self.stream.has_tokens() {
            let decl = self.parse_class_decl()?;
            // TODO: There is some duplication here with the error message.
            self.stream.consume(
                TokenKind::DelimSemicolon,
                "Expected ';' after class declaration",
            )?;
            classes.push(decl);
        }

        Ok(ast::Program { classes })
    }

    fn parse_class_decl(&mut self) -> Result<ast::ClassDeclaration> {
        self.stream
            .consume(TokenKind::KeywordClass, "Expected 'class' keyword")?;

        let name = self.parse_type_ident()?;
        let parent = if self.stream.consume_opt(TokenKind::KeywordInherits) {
            Some(self.parse_type_ident()?)
        } else {
            None
        };

        self.stream
            .consume(TokenKind::DelimBraceLeft, "Expected '{' after class header")?;

        let mut features = Vec::new();

        while !self.stream.check(TokenKind::DelimBraceRight) {
            let feature_decl = self.parse_feature_decl()?;
            self.stream
                .consume(TokenKind::DelimSemicolon, "Expected ';' after feature")?;
            features.push(feature_decl);
        }

        self.stream
            .consume(TokenKind::DelimBraceRight, "Expected '}' after class body")?;

        Ok(ast::ClassDeclaration {
            name,
            parent,
            features,
        })
    }

    fn parse_feature_decl(&mut self) -> Result<ast::FeatureDeclaration> {
        let name = self.parse_object_ident()?;

        self.stream
            .consume(TokenKind::DelimParenLeft, "Expected '(' after method name")?;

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

        self.stream.consume(
            TokenKind::DelimParenRight,
            "Expected ')' after parameter list",
        )?;
        self.stream
            .consume(TokenKind::DelimColon, "Expected ':' before return type")?;

        let return_type = self.parse_type_ident()?;

        self.stream
            .consume(TokenKind::DelimBraceLeft, "Expected '{' before method body")?;

        let body = self.parse_expr()?;

        self.stream
            .consume(TokenKind::DelimBraceRight, "Expected '}' after method body");
        self.stream.consume(
            TokenKind::DelimSemicolon,
            "Expected ';' after method declaration",
        );

        Ok(ast::FeatureDeclaration::Method {
            name,
            parameters: Vec::new(),
            return_type,
            body: Box::new(body),
        })
    }

    fn parse_formal(&mut self) -> Result<ast::Declarator> {
        let var_name = self.parse_object_ident()?;
        self.stream
            .consume(TokenKind::DelimColon, "Expected ':' after identifier")?;
        let type_name = self.parse_type_ident()?;
        Ok(ast::Declarator {
            identifier: var_name,
            type_name,
        })
    }

    fn parse_expr(&mut self) -> Result<ast::Expression> {
        todo!()
    }

    fn parse_type_ident(&mut self) -> Result<String> {
        todo!()
    }

    fn parse_object_ident(&mut self) -> Result<String> {
        todo!()
    }
}
