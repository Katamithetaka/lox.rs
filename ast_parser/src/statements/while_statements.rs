use crate::{
    expressions::Expressions, statements::Statements
};

#[derive(Debug, Clone)]
pub struct WhileStatement<'a> {
    pub expression: Expressions<'a>,
    pub statement: Box<Statements<'a>>,
}

impl WhileStatement<'_> {
    pub fn new<'a>(
        expression: Expressions<'a>,
        statement: Box<Statements<'a>>,
    ) -> WhileStatement<'a> {
        WhileStatement {
            expression,
            statement,
        }
    }
}
