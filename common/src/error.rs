use std::{fmt::Display, process::{ExitCode, Termination}};


use crate::{ValueDebugType, line_type, tokens::TokenKind};

#[derive(thiserror::Error, Debug, Clone)]
pub enum ScanningError {
    #[error("[line {0}] Error: Unterminated string.")]
    UnterminatedString(usize),
    #[error("[line {0}] Error: Parsing number literal failed")]
    InvalidNumber(usize),
    #[error("[line {0}] Error: Unexpected character: {1}")]
    LexicalError(usize, char),
}

impl Termination for ScanningError {
    fn report(self) -> std::process::ExitCode {
        ExitCode::from(65)
    }
}

#[derive(thiserror::Error, Debug)]
/// Represents an error encountered during parsing.
///
/// This struct contains details about the error and the line number where it occurred.
pub struct ParserError {
    /// The specific details of the parsing error.
    pub error: ParserErrorDetails,
    /// The line number where the error occurred.
    pub line: line_type,
}

impl Termination for ParserError {
    fn report(self) -> std::process::ExitCode {
        ExitCode::from(65)
    }
}

impl Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[line {}] Error: {}", self.line, self.error)
    }
}

/// Enum representing the various types of errors that can occur during parsing.
#[derive(thiserror::Error, Debug)]
pub enum ParserErrorDetails {
    /// Error for attempting to redefine a variable in the local scope.
    #[error("Tried to redefine variable {0} in local scope")]
    RedefinedVariableInLocalScope(String),
    /// Error for encountering an unexpected end of file.
    #[error("Expected token, got EOF")]
    UnexpectedEof,
    /// Error for encountering an unexpected token.
    #[error("Unexpecpected token {0}, expected {1}")]
    UnexpectedToken(TokenKind, String),
    /// Error for encountering an invalid token.
    #[error("Unexpecpected token {0}, expected {1}")]
    InvalidToken(TokenKind, TokenKind),
    /// Error for an invalid assignment target.
    #[error("Invalid assignment target")]
    InvalidAssignementTarget,
    #[error("Variable redeclaration")]
    VariableRedeclaration,
    #[error("Return statement in top-level code")]
    InvalidReturnStatement,
    #[error("This used in top-level code")]
    InvalidThisUsage,
    #[error("Super used in top-level code")]
    InvalidSuperUsage,
    #[error("Class cannot inherit from themselves!")]
    InvalidInheritance,


    #[error("Unimplemented")]
    Unimplemented
}

#[derive(thiserror::Error, Debug)]
pub enum EvaluateError {
    #[error("Invalid value type: {0:?}")]
    InvalidValueType(ValueDebugType),
    #[error("Invalid arg count")]
    InvalidArgCount,
    #[error("Invalid heap type")]
    InvalidHeapType,
    #[error("Undefined variable")]
    UndefinedVariable
}

impl Termination for EvaluateError {
    fn report(self) -> ExitCode {
        ExitCode::from(70)
    }
}


#[derive(thiserror::Error, Debug)]
pub enum ProgramError {
    #[error("{0}")]
    ScanningError(#[from] ScanningError),
    #[error("{0}")]
    ParserError(#[from] ParserError),
    #[error("{0}")]
    RuntimeError(#[from] EvaluateError),
    #[error("{0}")]
    IOError(#[from] std::io::Error)
}

impl Termination for ProgramError {
    fn report(self) -> ExitCode {
        match self {
            ProgramError::ScanningError(scanning_error) => scanning_error.report(),
            ProgramError::ParserError(parser_error) => parser_error.report(),
            ProgramError::RuntimeError(runtime_error) => runtime_error.report(),
            ProgramError::IOError(_) => ExitCode::FAILURE,
        }
    }
}
