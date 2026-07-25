use crate::ast::Block;

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub body: Block,
}
