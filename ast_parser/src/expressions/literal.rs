use std::{fmt::Display};

use common::{keywords::Keyword, line_type, tokens::TokenKind};

use crate::{expressions::LineNumber, scanner::Token};



#[derive(Debug, Clone)]
pub struct Literal<'a> {
    pub token: &'a Token<'a>,
}

impl<'a> Display for Literal<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.token.token {
            TokenKind::Number => write!(f, "{}", self.token.value),
            TokenKind::String => write!(f, "{}", self.token.value),
            TokenKind::Keyword(Keyword::True) => write!(f, "{}", self.token.lexeme),
            TokenKind::Keyword(Keyword::False) => write!(f, "{}", self.token.lexeme),
            TokenKind::Keyword(Keyword::Nil) => f.write_str("nil"),
            _ => f.write_str("GO FUCK YOURSELF"),
        }
    }
}

impl<'a> Literal<'a> {
    pub fn new(token: &'a Token<'a>) -> Self {
        return Self { token: token };
    }
}

impl<'a> LineNumber for Literal<'a> {
    fn line_number(&self) -> line_type {
        self.token.line as line_type
    }
}
