use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BinaryOp {
    Plus,
    Minus,
    Star,
    Slash,
}

impl<'a> Display for BinaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOp::Plus => f.write_str("+"),
            BinaryOp::Minus => f.write_str("-"),
            BinaryOp::Star => f.write_str("*"),
            BinaryOp::Slash => f.write_str("/"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BinaryExpression<'a> {
    pub lhs: Box<Expressions<'a>>,
    pub rhs: Box<Expressions<'a>>,
    pub op: BinaryOp,
    line_number: line_type,
}

impl<'a> Display for BinaryExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.op, self.lhs, self.rhs)
    }
}

impl<'a> BinaryExpression<'a> {
    pub fn new(op: BinaryOp, lhs: Box<Expressions<'a>>, rhs: Box<Expressions<'a>>) -> Self {
        return Self {
            line_number: lhs.line_number(),
            lhs,
            rhs,
            op,
        };
    }
}

impl<'a> LineNumber for BinaryExpression<'a> {
    fn line_number(&self) -> line_type {
        self.line_number
    }
}
