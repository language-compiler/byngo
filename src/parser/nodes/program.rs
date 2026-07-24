use super::function::FunctionNode;

#[derive(Debug, Clone)]
pub struct ProgramNode {
    pub name: String,
    pub functions: Vec<FunctionNode>,
}
