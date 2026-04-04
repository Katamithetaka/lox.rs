use common::line_type;

use crate::{expressions::Expressions, statements::Statements};



#[derive(Debug, Clone)]
pub struct IfStatement<'a> {
    pub statements: Vec<(Option<Expressions<'a>>, Statements<'a>, line_type)>,
}

impl IfStatement<'_> {
    pub fn new<'a>(
        statements: Vec<(Option<Expressions<'a>>, Statements<'a>, line_type)>,
    ) -> IfStatement<'a> {
        IfStatement { statements }
    }
}
