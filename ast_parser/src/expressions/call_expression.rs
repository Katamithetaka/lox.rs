use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};


#[derive(Debug, Clone)]
pub struct CallExpression<'a> {
    pub lhs: Box<Expressions<'a>>,
    pub arguments: Vec<Expressions<'a>>,

}

impl<'a> CallExpression<'a> {
    pub fn new(lhs: Box<Expressions<'a>>, arguments: Vec<Expressions<'a>>) -> Self {
        Self {
            lhs,
            arguments,
        }
    }
}

impl Display for CallExpression<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(", self.lhs)?;
        for argument in &self.arguments {
            write!(f, "{argument},")?;
        }
        write!(f, ")")
    }
}

impl<'a> LineNumber for CallExpression<'a> {
    fn line_number(&self) -> line_type {
        self.lhs.line_number()
    }
}
