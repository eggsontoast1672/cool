use cool::ast;
use cool::parser;

#[test]
fn test_empty_source() {
    let source = "";
    let result = cool::parser::parse_source(source).unwrap_err();
    let expected = parser::Error::UnexpectedEOF;

    assert_eq!(result, expected);
}

fn _test_method_declaration() {
    let source = "class Main { main() : Int { 0 }; };";
    let result = cool::parser::parse_source(source).unwrap();
    let expected = ast::Program {
        classes: vec![ast::ClassDeclaration {
            name: String::from("Main"),
            parent: None,
            features: vec![ast::FeatureDeclaration::Method {
                name: String::from("main"),
                parameters: vec![],
                return_type: String::from("Int"),
                body: Box::new(ast::Expression::IntLiteral(0)),
            }],
        }],
    };

    assert_eq!(result, expected);
}
