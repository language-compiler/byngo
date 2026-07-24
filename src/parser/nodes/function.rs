use super::block::BlockNode;

#[derive(Debug, Clone)]
pub struct FunctionNode {
    pub name: String,
    pub body: BlockNode,
}
