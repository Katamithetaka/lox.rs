use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogicalOp {
    Or,
    And,
}

impl<'a> Display for LogicalOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogicalOp::Or => f.write_str("or"),
            LogicalOp::And => f.write_str("and"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogicalExpression<'a> {
    pub lhs: Box<Expressions<'a>>,
    pub rhs: Box<Expressions<'a>>,
    pub op: LogicalOp,
    line_number: line_type,
}

impl<'a> Display for LogicalExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.op, self.lhs, self.rhs)
    }
}

impl<'a> LogicalExpression<'a> {
    pub fn new(op: LogicalOp, lhs: Box<Expressions<'a>>, rhs: Box<Expressions<'a>>) -> Self {
        return Self {
            line_number: lhs.line_number(),
            lhs,
            rhs,
            op,
        };
    }
}

impl<'a> LineNumber for LogicalExpression<'a> {
    fn line_number(&self) -> line_type{
        self.line_number
    }
}
