use crate::ast::Expression;

#[derive(Debug, Clone)]
pub enum Statement {

    Let {
        name: String,
        value: Expression,
    },

    Return(Expression),

    Expression(Expression),
}
