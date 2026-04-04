use crate::expressions::{Expressions, prelude::Identifier};




#[derive(Debug, Clone)]
pub struct DeclareStatement<'a> {
    pub ident: Identifier<'a>,
    pub expr: Option<Expressions<'a>>,
}
impl<'a> DeclareStatement<'a> {
    pub fn new(ident: Identifier<'a>, expr: Option<Expressions<'a>>) -> Self {
        Self { ident, expr }
    }
}
