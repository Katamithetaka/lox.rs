use crate::expressions::Expressions;



#[derive(Debug, Clone)]
pub struct PrintStatement<'a> {
    pub expr: Expressions<'a>,
}
impl<'a> PrintStatement<'a> {
    pub fn new(expr: Expressions<'a>) -> Self {
        Self { expr }
    }
}
