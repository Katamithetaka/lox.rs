use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EqualityOp {
    EqualEqual,
    BangEqual,
}

impl<'a> Display for EqualityOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EqualityOp::EqualEqual => f.write_str("=="),
            EqualityOp::BangEqual => f.write_str("!="),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EqualityExpression<'a> {
    pub lhs: Box<Expressions<'a>>,
    pub rhs: Box<Expressions<'a>>,
    pub op: EqualityOp,
    line_number: line_type,
}

impl<'a> Display for EqualityExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.op, self.lhs, self.rhs)
    }
}

impl<'a> EqualityExpression<'a> {
    pub fn new(op: EqualityOp, lhs: Box<Expressions<'a>>, rhs: Box<Expressions<'a>>) -> Self {
        return Self {
            line_number: lhs.line_number(),
            lhs,
            rhs,
            op,
        };
    }
}

impl<'a> LineNumber for EqualityExpression<'a> {
    fn line_number(&self) -> line_type{
        self.line_number
    }
}
