
use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnaryOp {
    Bang,
    Minus,
}

impl<'a> Display for UnaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bang => f.write_str("!"),
            Self::Minus => f.write_str("-"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnaryExpression<'a> {
    pub rhs: Box<Expressions<'a>>,
    pub op: UnaryOp,
}

impl<'a> Display for UnaryExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {})", self.op, self.rhs)
    }
}

impl<'a> UnaryExpression<'a> {
    pub fn new(op: UnaryOp, rhs: Box<Expressions<'a>>) -> Self {
        return Self { rhs, op };
    }
}

impl<'a> LineNumber for UnaryExpression<'a> {
    fn line_number(&self) -> line_type {
        self.rhs.line_number()
    }
}
