use std::{borrow::Cow, fmt::Display};

use common::line_type;

use crate::{expressions::{LineNumber, prelude::Identifier}, scanner::Token};




#[derive(Debug, Clone)]
pub struct Super<'a> {
    pub token: Cow<'a, str>,
    pub line: line_type,
    pub identifier: Identifier<'a>
}

impl<'a> Display for Super<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token)
    }
}

impl<'a> Super<'a> {
    pub fn new(token: &'a Token<'a>, identifier: Identifier<'a>) -> Self {
        return Self {
            token: token.lexeme.clone(),
            line: token.line as line_type,
            identifier
        };
    }
}

impl<'a> LineNumber for Super<'a> {
    fn line_number(&self) -> line_type{
        self.line
    }
}
