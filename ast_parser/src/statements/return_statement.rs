use common::line_type;

use crate::expressions::Expressions;



#[derive(Debug, Clone)]
pub struct ReturnStatement<'a> {
    pub expr: Option<Expressions<'a>>,
    pub line_number: line_type,
}
impl<'a> ReturnStatement<'a> {
    pub fn new(expr: Option<Expressions<'a>>, line_number: line_type) -> Self {
        Self { expr, line_number }
    }
}
