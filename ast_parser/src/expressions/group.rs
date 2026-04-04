
use std::fmt::Display;

use common::line_type;

use crate::expressions::{Expressions, LineNumber};


#[derive(Debug, Clone)]
pub struct Group<'a> {
    pub expr: Box<Expressions<'a>>,
}

impl<'a> Display for Group<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(group {})", self.expr)
    }
}

impl<'a> Group<'a> {
    pub fn new(expr: Box<Expressions<'a>>) -> Self {
        return Self { expr };
    }
}

impl<'a> LineNumber for Group<'a> {
    fn line_number(&self) -> line_type {
        self.expr.line_number()
    }
}
