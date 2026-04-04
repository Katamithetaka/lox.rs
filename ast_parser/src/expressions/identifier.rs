use std::{borrow::Cow, fmt::Display};

use common::line_type;

use crate::{expressions::LineNumber, scanner::Token};




#[derive(Debug, Clone)]
pub struct Identifier<'a> {
    pub token: Cow<'a, str>,
    pub line: line_type,
}

impl<'a> Display for Identifier<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token)
    }
}

impl<'a> Identifier<'a> {
    pub fn new(token: &'a Token<'a>) -> Self {
        return Self {
            token: token.lexeme.clone(),
            line: token.line as line_type,
        };
    }
}

impl<'a> LineNumber for Identifier<'a> {
    fn line_number(&self) -> line_type{
        self.line
    }
}
