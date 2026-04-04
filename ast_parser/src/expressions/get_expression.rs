
use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber, prelude::Identifier};


#[derive(Debug, Clone)]
pub struct GetExpression<'a> {
    pub lhs: Box<Expressions<'a>>,
    pub rhs: Identifier<'a>,

}

impl<'a> GetExpression<'a> {
    pub fn new(lhs: Box<Expressions<'a>>, rhs: Identifier<'a>) -> Self {
        Self {
            lhs,
            rhs,
        }
    }
}

impl Display for GetExpression<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.lhs, self.rhs)
    }
}

impl<'a> LineNumber for GetExpression<'a> {
    fn line_number(&self) -> line_type {
        self.lhs.line_number()
    }
}
