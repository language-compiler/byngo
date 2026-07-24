use super::statement::StatementNode;

#[derive(Debug, Clone)]
pub struct BlockNode {
    pub statements: Vec<StatementNode>,
}
