
use crate::expressions::Expressions;


#[derive(Debug, Clone)]
pub struct ExprStatement<'a> {
    pub expr: Expressions<'a>,
}
impl<'a> ExprStatement<'a> {
    pub fn new(expr: Expressions<'a>) -> Self {
        Self { expr }
    }
}
