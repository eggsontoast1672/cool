use crate::ast;
use crate::lexer::{Token, TokenKind};

pub fn parse_tokens(tokens: &[Token]) -> ast::Program {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

/// Parse a Cool program from source code.
pub fn parse_source(source: &str) -> Result<ast::Program, ()> {
    todo!()
}

struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn parse_program(&mut self) -> ast::Program {
        let mut classes = Vec::new();

        while !self.is_at_end() {
            classes.push(self.parse_class_declaration());
        }

        ast::Program { classes }
    }

    fn parse_class_declaration(&mut self) -> ast::ClassDeclaration {
        self.consume(TokenKind::KeywordClass, "Expected 'class' keyword");
        let name = self.parse_identifier("Expected class name");
        let parent = if self.matches(TokenKind::KeywordInherits) {
            Some(self.parse_identifier("Expected parent class name after 'inherits'"))
        } else {
            None
        };
        self.consume(TokenKind::DelimBraceLeft, "Expected '{' after class header");

        let mut features = Vec::new();
        while !self.check(TokenKind::DelimBraceRight) && !self.is_at_end() {
            features.push(self.parse_feature_declaration());
        }

        self.consume(TokenKind::DelimBraceRight, "Expected '}' after class body");

        ast::ClassDeclaration {
            name,
            parent,
            features,
        }
    }

    fn parse_feature_declaration(&mut self) -> ast::FeatureDeclaration {
        let name = self.parse_identifier("Expected method name");
        self.consume(TokenKind::DelimParenLeft, "Expected '(' after method name");
        self.consume(
            TokenKind::DelimParenRight,
            "Expected ')' after parameter list",
        );
        self.consume(TokenKind::SymbolColon, "Expected ':' before return type");
        let return_type = self.parse_identifier("Expected return type");
        self.consume(TokenKind::DelimBraceLeft, "Expected '{' before method body");
        let body = self.parse_expression();
        self.consume(TokenKind::DelimBraceRight, "Expected '}' after method body");
        self.consume(
            TokenKind::DelimSemicolon,
            "Expected ';' after method declaration",
        );

        ast::FeatureDeclaration::Method {
            name,
            parameters: Vec::new(),
            return_type,
            body: Box::new(body),
        }
    }

    fn parse_expression(&mut self) -> ast::Expression {
        if self.matches(TokenKind::VariableInteger) {
            let lexeme = self
                .previous()
                .lexeme
                .as_ref()
                .expect("VarInt token should have lexeme");
            let value = lexeme.parse::<i32>().unwrap_or(0);
            ast::Expression::IntLiteral(value)
        } else {
            panic!(
                "Unsupported expression or unexpected token: {:?}",
                self.peek()
            );
        }
    }

    fn parse_identifier(&mut self, error: &str) -> String {
        if self.matches(TokenKind::VariableIdentifierObject) {
            self.previous()
                .lexeme
                .clone()
                .expect("Identifier token should have lexeme")
        } else {
            panic!("{} at {:?}", error, self.peek())
        }
    }

    fn matches(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, kind: TokenKind) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek().kind == kind
        }
    }

    fn advance(&mut self) {
        if !self.is_at_end() {
            self.position += 1;
        }
    }

    fn consume(&mut self, kind: TokenKind, error: &str) {
        if self.matches(kind) {
            return;
        }
        panic!("{} at {:?}", error, self.peek());
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.tokens.len()
    }

    fn peek(&self) -> &Token {
        self.tokens
            .get(self.position)
            .unwrap_or_else(|| panic!("Unexpected end of token stream"))
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.position - 1]
    }
}
