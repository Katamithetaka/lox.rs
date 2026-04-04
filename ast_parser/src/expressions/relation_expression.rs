use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RelationalOp {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl<'a> Display for RelationalOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelationalOp::Less => f.write_str("<"),
            RelationalOp::LessEqual => f.write_str("<="),
            RelationalOp::Greater => f.write_str(">"),
            RelationalOp::GreaterEqual => f.write_str(">="),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RelationalExpression<'a> {
    pub lhs: Box<Expressions<'a>>,
    pub rhs: Box<Expressions<'a>>,
    pub op: RelationalOp,
    line_number: line_type,
}

impl<'a> Display for RelationalExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.op, self.lhs, self.rhs)
    }
}

impl<'a> RelationalExpression<'a> {
    pub fn new(op: RelationalOp, lhs: Box<Expressions<'a>>, rhs: Box<Expressions<'a>>) -> Self {
        return Self {
            line_number: lhs.line_number(),
            lhs,
            rhs,
            op,
        };
    }
}

impl<'a> LineNumber for RelationalExpression<'a> {
    fn line_number(&self) -> line_type {
        self.line_number
    }
}
