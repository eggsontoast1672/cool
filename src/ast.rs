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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub classes: Vec<ClassDeclaration>,
}
