use super::expression::ExpressionNode;

#[derive(Debug, Clone)]
pub enum StatementNode {
    Let {
        name: String,
        value: ExpressionNode,
    },
    Return(ExpressionNode),
    Expression(ExpressionNode),
}
