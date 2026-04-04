use common::line_type;

use crate::{
    statements::{Statements},
};

#[derive(Debug, Clone)]
pub struct BlockStatement<'a> {
    pub statements: Vec<Statements<'a>>,
    pub begin_line: line_type,
    pub end_line: line_type,
}

impl BlockStatement<'_> {
    pub fn new<'a>(
        statements: Vec<Statements<'a>>,
        begin_line: line_type,
        end_line: line_type,
    ) -> BlockStatement<'a> {
        BlockStatement {
            statements,
            begin_line,
            end_line,
        }
    }
}
