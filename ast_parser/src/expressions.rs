



use std::fmt::Debug;

use common::line_type;

use crate::expressions::{get_expression::GetExpression, group::Group, literal::Literal, prelude::{AssignmentExpression, BinaryExpression, CallExpression, EqualityExpression, Identifier, LogicalExpression, RelationalExpression, UnaryExpression}, set_expression::SetExpression, super_expression::Super, this_expression::This};
pub use crate::value::*;

/// Module containing the definition and implementation of assignment expressions.
pub mod assignment_expression;
/// Module containing the definition and implementation of binary expressions.
pub mod binary_expression;
/// Module containing the definition and implementation of equality expressions.
pub mod equality_expression;
/// Module containing the definition and implementation of group expressions.
pub mod group;
/// Module containing the definition and implementation of identifiers.
pub mod identifier;
/// Module containing the definition and implementation of literal values.
pub mod literal;
/// Module containing the definition and implementation of logical expressions.
pub mod logical_expression;
/// Module containing the definition and implementation of relational expressions.
pub mod relation_expression;
/// Module containing the definition and implementation of unary expressions.
pub mod unary_expression;
/// Module containing the definition and implementation of call expressions.
pub mod call_expression;
pub mod get_expression;
pub mod set_expression;
pub mod this_expression;
pub mod super_expression;

/// The `prelude` module re-exports commonly used types and functions from this module.
///
/// This allows for easier imports in other parts of the codebase.
pub mod prelude {
    pub use super::{
        assignment_expression::AssignmentExpression,
        binary_expression::{BinaryExpression, BinaryOp},
        equality_expression::{EqualityExpression, EqualityOp},
        group::Group,
        identifier::Identifier,
        literal::Literal,
        logical_expression::{LogicalExpression, LogicalOp},
        relation_expression::{RelationalExpression, RelationalOp},
        unary_expression::{UnaryExpression, UnaryOp},
        call_expression::CallExpression,
        Expressions,  Value,
    };
}





pub trait LineNumber {
    fn line_number(&self) -> line_type;
}

#[derive(Debug, derive_more::From, derive_more::Display, derive_more::TryInto)]
pub enum Expressions<'a> {
    #[from]
    BinaryExpression(BinaryExpression<'a>),
    #[from]
    EqualityExpression(EqualityExpression<'a>),
    #[from]
    LogicalExpression(LogicalExpression<'a>),
    #[from]
    Group(Group<'a>),
    #[from]
    Identifier(Identifier<'a>),
    #[from]
    Literal(Literal<'a>),
    #[from]
    UnaryExpression(UnaryExpression<'a>),
    #[from]
    RelationalExpression(RelationalExpression<'a>),
    #[from]
    AssignmentExpression(AssignmentExpression<'a>),
    #[from]
    GetExpression(GetExpression<'a>),
    #[from]
    SetExpression(SetExpression<'a>),
    #[from]
    CallExpression(CallExpression<'a>),
    #[from]
    ThisExpression(This<'a>),
    #[from]
    SuperExpression(Super<'a>)
}

impl<'a> LineNumber for Expressions<'a> {
    fn line_number(&self) -> line_type {
        match self {
            Expressions::BinaryExpression(binary_expression) => binary_expression.line_number(),
            Expressions::EqualityExpression(equality_expression) => {
                equality_expression.line_number()
            }
            Expressions::LogicalExpression(expression) => expression.line_number(),
            Expressions::Group(group) => group.line_number(),
            Expressions::Identifier(identifier) => identifier.line_number(),
            Expressions::Literal(literal) => literal.line_number(),
            Expressions::UnaryExpression(unary_expression) => unary_expression.line_number(),
            Expressions::RelationalExpression(relation_expression) => {
                relation_expression.line_number()
            }
            Expressions::AssignmentExpression(assignmpent_expression) => {
                assignmpent_expression.line_number()
            }
            Expressions::CallExpression(call_expression) =>  {
                call_expression.line_number()
            }
            Expressions::GetExpression(get_expression) => {
                get_expression.line_number()
            }
            Expressions::SetExpression(get_expression) => {
                get_expression.line_number()
            },
            Expressions::ThisExpression(this) => this.line_number(),
            Expressions::SuperExpression(this) => this.line_number(),

        }
    }
}
