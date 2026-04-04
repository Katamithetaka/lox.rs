use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber, prelude::Identifier};



#[derive(Debug, Clone)]
pub struct AssignmentExpression<'a> {
    pub lhs: Identifier<'a>,
    pub rhs: Box<Expressions<'a>>,
    line_number: line_type,
}

impl<'a> Display for AssignmentExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(= {} {})", self.lhs, self.rhs)
    }
}

impl<'a> AssignmentExpression<'a> {
    pub fn new(lhs: Identifier<'a>, rhs: Box<Expressions<'a>>) -> Self {
        return Self {
            line_number: lhs.line_number(),
            lhs,
            rhs,
        };
    }
}

impl<'a> LineNumber for AssignmentExpression<'a> {
    fn line_number(&self) -> line_type{
        self.line_number
    }
}
