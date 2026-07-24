use super::expression::ExpressionNode;

#[derive(Debug, Clone)]
pub enum StatementNode {
    Print(ExpressionNode),
}
