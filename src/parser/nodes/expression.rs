#[derive(Debug, Clone)]
pub enum ExpressionNode {

    IntegerLiteral(i64),

    StringLiteral(String),

    Identifier(String),

    Call {
        callee: Box<ExpressionNode>,
        arguments: Vec<ExpressionNode>,
    },
}
