pub mod global_functions;

use std::{ffi::OsString, fs, process::{ExitCode, Termination}};

use ast_parser::{
    ast_parser::AstParser,
    expressions::Expressions,
    scanner::{Token, tokenize}, statements::{Statements, prelude::ExprStatement},
};
use clap::{Parser, Subcommand};
use common::{chunk::Chunk, error::{ProgramError, ScanningError}, heap::{Heap}, instructions::Instructions};
use compiler::{compiler::{Compiler, UpvalueDesc}, global_table::GlobalTable};
use common::{debug_printer::dissassemble};
use evaluator::vm::Vm;

use crate::global_functions::register_global_functions;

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

static mut DEBUG_ERROR: bool = false;

pub enum Either<L, R> {
    Left(L),
    Right(R)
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

type EvaluateExpr<'a> = Either<Expressions<'a>, ExprStatement<'a>>;

fn parse_expression<'a, 'b>(tokens: &'a [Token<'b>]) -> Result<EvaluateExpr<'a>, ProgramError> {
    let mut parser1 = AstParser::new(&tokens);
    let mut parser2 = AstParser::new(&tokens);

    let v = parser1.expression().map(Either::Left).or_else(|_| parser2.expr_statement().map(Either::Right))?;

    Ok(v)
}

fn compile_expression<'a, 'b, 'c, 'd>(source: &'a str, name: &'a str, heap: &'c mut Heap, global_table: &'d mut GlobalTable, expression: EvaluateExpr) -> Result<Chunk, ProgramError> {
    unsafe { DEBUG_ERROR = true };

    let mut compiler = Compiler::new(source, name, heap, global_table);
    register_global_functions(&mut compiler);

    match expression {
        Either::Left(e) => compiler.compiler_print(&e)?,
        Either::Right(e) => compiler.compiler_print(&e.expr)?,
    };

    compiler.emit(Instructions::Return, 0, 0, 0, 900);

    Ok(compiler.finish().0)
}

fn evaluate_expression(code: Chunk, heap: Heap, global_table: GlobalTable) -> Result<(), ProgramError> {
    dissassemble(&code, "code");
    eprintln!("");

    let mut vm = Vm::new(heap, global_table.len());

    vm.run(code)?;

    Ok(())
}

fn parse_statements<'a, 'b>(tokens: &'a [Token<'b>]) -> Result<Vec<Statements<'a>>, ProgramError> {
    let mut parser1 = AstParser::new(&tokens);
    let statements = parser1.parse()?;
    Ok(statements)
}

fn compile_statements<'a, 'b, 'c, 'd>(source: &'a str, name: &'a str, heap: &'c mut Heap, global_table: &'d mut GlobalTable, statements: Vec<Statements<'a>>) -> Result<(Chunk, Vec<UpvalueDesc>), ProgramError> {
    unsafe { DEBUG_ERROR = true };

    let mut compiler = Compiler::new(source, name, heap, global_table);
    register_global_functions(&mut compiler);
    Compiler::collect_globals(&statements, global_table);

    compiler.compile_statements(&statements)?;

    compiler.emit(Instructions::Return, 0, 0, 0, 900);

    Ok(compiler.finish())
}

fn run_statements(code: Chunk, _: Vec<UpvalueDesc>, heap: Heap, global_table: GlobalTable) -> Result<(), ProgramError>  {
    dissassemble(&code, "code");
    eprintln!("");
    let mut vm = Vm::new(heap, global_table.len());

    vm.run(code)?;

    Ok(())
}

fn create_global_table(_heap: &mut Heap) -> GlobalTable {
    let global_table = GlobalTable::new();


    global_table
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
            let v = match parse_expression(&tokens)? {
                Either::Left(e) => e,
                Either::Right(e) => e.expr,
            };

            println!("{v}");
        }
        Commands::Evaluate { file_path } => {
            let file_contents = fs::read_to_string(file_path)?;
            let mut heap = Heap::new();
            let mut global_table = create_global_table(&mut heap);
            let tokens = tokens(&file_contents)?;
            let v = parse_expression(&tokens)?;
            let compiled = compile_expression(&file_contents, "expression", &mut heap, &mut global_table, v)?;
            evaluate_expression(compiled, heap, global_table)?;
        }
        Commands::Run { file_path } => {
            let file_contents = fs::read_to_string(file_path)?;
            let mut heap = Heap::new();
            let mut global_table = create_global_table(&mut heap);

            let tokens = tokens(&file_contents)?;
            let v = parse_statements(&tokens)?;
            let compiled = compile_statements(&file_contents, "statements", &mut heap, &mut global_table, v)?;
            run_statements(compiled.0, compiled.1, heap, global_table)?;
        }
    }
    Ok(())
}


fn main() -> ExitCode {
    // You can use print statements as follows for debugging, they'll be visible when running tests.

    let command = Cli::parse();
    match execute_command(command) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            if unsafe { DEBUG_ERROR } {
                eprint!("{e} ");
            }
            let exit_code = e.report();
            if unsafe { DEBUG_ERROR } {
                eprintln!("({exit_code:?}");
            }
            exit_code
        },
    }
}
