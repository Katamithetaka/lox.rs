use strum::{Display, IntoStaticStr};

use crate::keywords::Keyword;

#[derive(Display, IntoStaticStr, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum TokenKind {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Number,
    String,
    Star,
    Dot,
    Plus,
    Comma,
    Minus,
    Semicolon,
    Slash,
    Equal,
    Less,
    Greater,
    Bang,
    LessEqual,
    GreaterEqual,
    BangEqual,
    EqualEqual,
    Identifier,
    #[strum(to_string = "{0}")]
    Keyword(Keyword),
    #[strum(to_string = "EOF")]
    EOF,
}
