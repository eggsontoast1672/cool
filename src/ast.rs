use crate::lexer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declarator {
    pub identifier: String,
    pub type_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnaryOperator {
    IsVoid,
    Tilde,
    Not,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryOperator {
    Plus,
    Minus,
    Times,
    DividedBy,
    LessThan,
    LessThanOrEquals,
    Equals,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    If {
        cond: Box<Expression>,
        cons: Box<Expression>,
        alt: Box<Expression>,
    },
    While {
        cond: Box<Expression>,
        body: Box<Expression>,
    },
    Block(Vec<Expression>),
    Case {
        expr: Box<Expression>,
        cases: Vec<(Declarator, Expression)>,
    },
    New(String),
    Unary(UnaryOperator, Box<Expression>),
    Binary(BinaryOperator, Box<Expression>, Box<Expression>),
    IntLiteral(i32),
    BooleanLiteral(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeatureDeclaration {
    Method {
        name: String,
        parameters: Vec<Declarator>,
        return_type: String,
        body: Box<Expression>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassDeclaration {
    pub name: String,
    pub parent: Option<String>,
    pub features: Vec<FeatureDeclaration>,
}

impl ClassDeclaration {
    /// Create a class node with the specified name, with no parent or features.
    ///
    /// The name of the class must be a valid type identifier.
    pub fn with_name(name: impl Into<String>) -> Self {
        let name = name.into();
        assert!(lexer::is_type_ident(&name));
        Self {
            name,
            parent: None,
            features: vec![],
        }
    }

    /// Create a class node with the specified name and parent, with no features.
    ///
    /// The name of the class and the parent class must both be valid type identifiers.
    pub fn inheriting(name: impl Into<String>, parent: impl Into<String>) -> Self {
        let name = name.into();
        let parent = parent.into();
        assert!(lexer::is_type_ident(&name));
        assert!(lexer::is_type_ident(&parent));
        Self {
            name,
            parent: Some(parent),
            features: vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub classes: Vec<ClassDeclaration>,
}
