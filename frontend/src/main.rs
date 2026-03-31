use std::{ffi::OsString, fs, process::{ExitCode, Termination}};

use ast_parser::{
    ast_parser::AstParser,
    expressions::Expressions,
    scanner::{Token, tokenize},
};
use clap::{Parser, Subcommand};
use common::error::{ProgramError, ScanningError};

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Tokenize a lox file
    Tokenize { file_path: OsString },
    /// Parse a lox file
    Parse { file_path: OsString },
    /// Interpret a run file
    Run { file_path: OsString },
    /// Evaluate a expression in a lox file
    Evaluate { file_path: OsString },
}

#[derive(Debug, Parser)] // requires `derive` feature
#[command(name = "rlox")]
#[command(about = "A codecrafters reimplementation of a compiler and vm for lox", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

fn tokens<'a>(file: &'a str) -> Result<Vec<Token<'a>>, ProgramError> {
    let tokens = tokenize(&file).into_iter().collect::<Result<Vec<_>, _>>()?;

    Ok(tokens)
}

fn parse_expression<'a, 'b>(tokens: &'a [Token<'b>]) -> Result<Expressions<'a>, ProgramError> {
    let mut parser = AstParser::new(&tokens);
    let v = parser.expression()?;

    Ok(v)
}

pub fn execute_command(command: Cli) -> Result<(), ProgramError> {
    match command.command {
        Commands::Tokenize { file_path } => {
            let file_contents = fs::read_to_string(file_path)?;
            let mut error: Option<ScanningError> = None;
            for token in tokenize(&file_contents).into_iter() {
                match token {
                    Ok(v) => {
                        println!("{}", v);
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        if let None = error {
                            error = Some(e.clone());
                        }
                    }
                }
            }

            match error {
                Some(e) => Err(e)?,
                _ => {}
            };
        }
        Commands::Parse { file_path } => {
            let file_contents = fs::read_to_string(file_path)?;

            let tokens = tokens(&file_contents)?;
            let v = parse_expression(&tokens)?;

            println!("{v}");
        }
        Commands::Evaluate { file_path } => {
            let file_contents = fs::read_to_string(file_path)?;

            let tokens = tokens(&file_contents)?;
            let _v = parse_expression(&tokens)?;
        }
        Commands::Run { file_path } => {
            let file_contents = fs::read_to_string(file_path)?;

            let _tokens = tokens(&file_contents)?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    // You can use print statements as follows for debugging, they'll be visible when running tests.

    let command = Cli::parse();
    match execute_command(command) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => e.report(),
    }
}
