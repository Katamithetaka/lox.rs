
use common::value::FunctionKind;

use crate::{expressions::prelude::Identifier, statements::Statements};



#[derive(Debug, Clone)]
pub struct FunctionDeclareStatement<'a> {
    pub ident: Identifier<'a>,
    pub args: Vec<Identifier<'a>>,
    pub statements: Vec<Statements<'a>>,
    pub function_kind: FunctionKind,

}
impl<'a> FunctionDeclareStatement<'a> {
    pub fn new(
        ident: Identifier<'a>,
        args: Vec<Identifier<'a>>,
        statements: Vec<Statements<'a>>,
        function_kind: FunctionKind,
    ) -> Self {
        Self {
            ident,
            args,
            statements,
            function_kind,
        }
    }
}
