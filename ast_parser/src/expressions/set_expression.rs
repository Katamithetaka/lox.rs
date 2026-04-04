
use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber, get_expression::GetExpression};


#[derive(Debug, Clone)]
pub struct SetExpression<'a> {
    pub lhs: GetExpression<'a>,
    pub rhs: Box<Expressions<'a>>,

}

impl<'a> SetExpression<'a> {
    pub fn new(lhs: GetExpression<'a>, rhs: Box<Expressions<'a>>) -> Self {
        Self {
            lhs,
            rhs,
        }
    }
}

impl Display for SetExpression<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.lhs, self.rhs)
    }
}

impl<'a> LineNumber for SetExpression<'a> {
    fn line_number(&self) -> line_type {
        self.lhs.line_number()
    }
}
