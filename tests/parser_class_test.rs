//! ```text
//! class <type> [ inherits <type> ] {
//!     <feature_list>
//! };
//! ```

use cool::ast;
use cool::lexer::{self, Token, TokenKind};
use cool::parser;

fn parse_source(source: &str) -> parser::Result<ast::Program> {
    let tokens = lexer::tokenize_source(source).unwrap();
    parser::parse_tokens(&tokens)
}

#[test]
fn test_single_class() {
    let source = "class Main {};";
    let result = parse_source(source).unwrap();
    let expected = ast::Program {
        classes: vec![ast::ClassDeclaration::with_name("Main")],
    };

    assert_eq!(result, expected);
}

#[test]
fn test_multiple_classes() {
    let source = r#"
        class First {};
        class Second {};
    "#;

    let result = parse_source(source).unwrap();
    let expected = ast::Program {
        classes: vec![
            ast::ClassDeclaration::with_name("First"),
            ast::ClassDeclaration::with_name("Second"),
        ],
    };

    assert_eq!(result, expected);
}

#[test]
fn test_parent_class() {
    let source = "class Child inherits Parent {};";
    let result = parse_source(source).unwrap();
    let expected = ast::Program {
        classes: vec![ast::ClassDeclaration::inheriting("Child", "Parent")],
    };

    assert_eq!(result, expected);
}

#[test]
fn test_failing_nontype_ident() {
    let source = "class lowercase_name {};";
    let result = parse_source(source).unwrap_err();
    let expected = parser::Error::UnexpectedToken(Token {
        kind: TokenKind::VariableIdentifierObject,
        lexeme: Some(String::from("lowercase_name")),
    });

    assert_eq!(result, expected);
}
