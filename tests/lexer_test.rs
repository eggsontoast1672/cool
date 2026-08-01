// TODO: Since multiple files compiled together are concatenated, it would be smart to test the
// behavior of the lexer when tokens cross file boundaries.

use cool::lexer::{self, Token, TokenKind};

#[test]
fn test_delimiters() {
    let source = "{}:,();";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::new(TokenKind::DelimBraceLeft),
        Token::new(TokenKind::DelimBraceRight),
        Token::new(TokenKind::DelimColon),
        Token::new(TokenKind::DelimComma),
        Token::new(TokenKind::DelimParenLeft),
        Token::new(TokenKind::DelimParenRight),
        Token::new(TokenKind::DelimSemicolon),
    ];

    assert_eq!(result, expected);
}

#[test]
fn test_integer_literals() {
    let source = "0 69 420 00000321 5230498572093847509238740592384059";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::with_lexeme(TokenKind::VariableInteger, "0"),
        Token::with_lexeme(TokenKind::VariableInteger, "69"),
        Token::with_lexeme(TokenKind::VariableInteger, "420"),
        Token::with_lexeme(TokenKind::VariableInteger, "00000321"),
        Token::with_lexeme(
            TokenKind::VariableInteger,
            "5230498572093847509238740592384059",
        ),
    ];

    assert_eq!(result, expected);
}

#[test]
fn test_invalid_number_literals() {
    let source = "-32 3.14 0x10";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::new(TokenKind::OperatorMinus),
        Token::with_lexeme(TokenKind::VariableInteger, "32"),
        Token::with_lexeme(TokenKind::VariableInteger, "3"),
        Token::new(TokenKind::OperatorDot),
        Token::with_lexeme(TokenKind::VariableInteger, "14"),
        Token::with_lexeme(TokenKind::VariableInteger, "0"),
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "x10"),
    ];

    assert_eq!(result, expected);
}

#[test]
fn test_identifiers() {
    // The specification does not say whether identifiers which begin with underscores should be
    // treated as objects or types, or even if they should be allowed at all:
    //
    //     10.1  Integers, Identifiers, and Special Notation
    //     Identifiers are strings (other than keywords) consisting of letters,
    //     digits, and the underscore character. Type identifiers begin with a
    //     capital letter; object identifiers begin with a lower case letter.
    //
    // I think that interpreting them as object identifiers makes the most sense.

    let source = "_under_score contains123number TypeName";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "_under_score"),
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "contains123number"),
        Token::with_lexeme(TokenKind::VariableIdentifierType, "TypeName"),
    ];

    assert_eq!(result, expected);
}

#[test]
fn test_special_identifiers() {
    let source = "self SELF_TYPE";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "self"),
        Token::with_lexeme(TokenKind::VariableIdentifierType, "SELF_TYPE"),
    ];

    assert_eq!(result, expected);
}

#[test]
fn test_strings() {
    // Are all characters valid? e.g. unprintable characters
    // Is there a length limit?
    // What happens if the string is unterminated?
    // What happens if single quotes are used?

    let source = "\"Hello, world!\"";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![Token::with_lexeme(
        TokenKind::VariableString,
        "Hello, world!",
    )];

    assert_eq!(result, expected);
}

#[test]
fn test_single_quoted_string() {
    let source = "'this is not typescript'";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::with_lexeme(TokenKind::Invalid, "'"),
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "this"),
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "is"),
        Token::new(TokenKind::KeywordNot),
        Token::with_lexeme(TokenKind::VariableIdentifierObject, "typescript"),
        Token::with_lexeme(TokenKind::Invalid, "'"),
    ];

    assert_eq!(result, expected);
}

fn _test_escape_sequences() {
    // Any character that is not one of the ones listed below just translates to itself when
    // escaped. The built-in escape sequences are the following:
    //
    // \b -> Backspace
    // \t -> Tab
    // \n -> Newline
    // \f -> Formfeed
    //
    // The specification does not say whether an escaped newline should appear in the string as a
    // newline or not appear at all. Most programming languages implement the latter behavior, so
    // that is what I do as well.

    let source = "\"\\b\\t\\n\\f\\\n\\c\"";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![Token::with_lexeme(
        TokenKind::VariableString,
        "\x08\t\n\x0cc",
    )];

    assert_eq!(result, expected);
}

#[test]
fn test_unescaped_newline() {
    let source = "\"This will\nnot do\"";
    let result = cool::lexer::tokenize_source(source).unwrap_err();
    let expected = lexer::Error::NewlineInsideString;

    assert_eq!(result, expected);
}

#[test]
fn test_unterminated_string() {
    let source = "\"Bye...";
    let result = cool::lexer::tokenize_source(source).unwrap_err();
    let expected = lexer::Error::EOFInsideString;

    assert_eq!(result, expected);
}

#[test]
fn test_null_character() {
    let source = "\"\0\"";
    let result = cool::lexer::tokenize_source(source).unwrap_err();
    let expected = lexer::Error::NullInsideString;

    assert_eq!(result, expected);
}

#[test]
fn test_single_line_comment() {
    let source = r#"
        -- These should never ever be
        -- detected by the lexer.
    "#;

    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![];

    assert_eq!(result, expected);
}

#[test]
fn test_multi_line_comment() {
    let source = r#"
    (*
        I am invisible!
    *)
    "#;

    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![];

    assert_eq!(result, expected);
}

#[test]
fn test_nested_multi_line_comment() {
    let source = "(* Outer (* Does not end comment -> *) Outer *)";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![];

    assert_eq!(result, expected);
}

#[test]
fn test_keywords() {
    let source = r#"
        class else false fi if in inherits isvoid
        let loop pool then while case esac new of
        not true
    "#;

    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::new(TokenKind::KeywordClass),
        Token::new(TokenKind::KeywordElse),
        Token::new(TokenKind::KeywordFalse),
        Token::new(TokenKind::KeywordFi),
        Token::new(TokenKind::KeywordIf),
        Token::new(TokenKind::KeywordIn),
        Token::new(TokenKind::KeywordInherits),
        Token::new(TokenKind::KeywordIsvoid),
        Token::new(TokenKind::KeywordLet),
        Token::new(TokenKind::KeywordLoop),
        Token::new(TokenKind::KeywordPool),
        Token::new(TokenKind::KeywordThen),
        Token::new(TokenKind::KeywordWhile),
        Token::new(TokenKind::KeywordCase),
        Token::new(TokenKind::KeywordEsac),
        Token::new(TokenKind::KeywordNew),
        Token::new(TokenKind::KeywordOf),
        Token::new(TokenKind::KeywordNot),
        Token::new(TokenKind::KeywordTrue),
    ];

    assert_eq!(result, expected);
}

#[test]
fn test_whitespace() {
    let source = " \n\x0c\r\t\x0b";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![];

    assert_eq!(result, expected);
}

#[test]
fn test_non_keyword_operators() {
    let source = ". @ ~ * / + - <= < = <-";
    let result = cool::lexer::tokenize_source(source).unwrap();
    let expected = vec![
        Token::new(TokenKind::OperatorDot),
        Token::new(TokenKind::OperatorAt),
        Token::new(TokenKind::OperatorTilde),
        Token::new(TokenKind::OperatorStar),
        Token::new(TokenKind::OperatorSlash),
        Token::new(TokenKind::OperatorPlus),
        Token::new(TokenKind::OperatorMinus),
        Token::new(TokenKind::OperatorLessEqual),
        Token::new(TokenKind::OperatorLess),
        Token::new(TokenKind::OperatorEqual),
        Token::new(TokenKind::OperatorArrow),
    ];

    assert_eq!(result, expected);
}
