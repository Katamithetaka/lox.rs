
use crate::{expressions::prelude::Identifier, statements::prelude::FunctionDeclareStatement};



#[derive(Debug, Clone)]
pub struct ClassDeclareStatement<'a> {
    pub ident: Identifier<'a>,
    pub functions: Vec<FunctionDeclareStatement<'a>>,
    pub inherited_class: Option<Identifier<'a>>
}
impl<'a> ClassDeclareStatement<'a> {
    pub fn new(
        ident: Identifier<'a>,
        functions: Vec<FunctionDeclareStatement<'a>>,
        inherited_class: Option<Identifier<'a>>
    ) -> Self {
        Self {
            ident,
            functions,
            inherited_class
        }
    }
}
