#[derive(Debug, Clone)]
pub enum ExpressionNode {
    Identifier(String),
    IntegerLiteral(i64),
    StringLiteral(String),
}
