use common::line_type;

use crate::{expressions::Expressions, statements::Statements};


#[derive(Debug, Clone)]
pub struct ForStatement<'a> {
    pub variable_declare:  Option<Box<Statements<'a>>>,
    pub test: Option<Expressions<'a>>,
    pub inc: Option<Expressions<'a>>,
    pub statement: Box<Statements<'a>>,
    pub begin_line: line_type,
    pub end_line: line_type,
}

impl ForStatement<'_> {
    pub fn new<'a>(
        variable_declare: Option<Box<Statements<'a>>>,
        test: Option<Expressions<'a>>,
        inc: Option<Expressions<'a>>,
        statement: Box<Statements<'a>>,
        begin_line: line_type,
        end_line: line_type,
    ) -> ForStatement<'a> {
        ForStatement {
            variable_declare,
            test,
            inc,
            statement,
            begin_line,
            end_line
        }
    }
}
