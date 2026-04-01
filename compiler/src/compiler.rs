use ast_parser::{expressions::{Expressions, LineNumber, prelude::{BinaryOp, EqualityOp, Literal, LogicalOp, RelationalOp, UnaryOp}}, scanner::TokenValue, statements::Statements};
use common::{chunk::Chunk, error::{ParserError, ParserErrorDetails}, heap::{Heap, Object}, instructions::{Instructions, encode, encode_w16, encode_w24}, keywords::Keyword, line_type, tokens::TokenKind, value::{FunctionKind, Value}};

use crate::register_allocator::RegisterAllocator;

pub struct Compiler<'src> {
    // Output
    pub chunk: Chunk,

    // Source
    source: &'src str,

    // Scope
    locals: Vec<Local<'src>>,
    scope_depth: u32,

    // Register allocation
    registers: RegisterAllocator,

    // Upvalue tracking
    upvalues: Vec<UpvalueDesc>,

    // Link to enclosing function for upvalue resolution
    enclosing: Option<*mut Compiler<'src>>,

    // Metadata
    pub name: &'src str,
    pub kind: FunctionKind,
    pub heap: *mut Heap,
}

pub struct Local<'src> {
    pub name: &'src str,
    pub depth: u32,
    pub register: u8,
    pub is_captured: bool,  // needs CLOSE_UPVALUE on scope exit
}

pub struct UpvalueDesc {
    pub index: u8,           // register or upvalue index in enclosing scope
    pub is_local: bool,      // true = capture local, false = capture upvalue
}

pub enum ResolvedVar {
    Local(u8),    // register index
    Upvalue(u8),  // upvalue slot index
    Global(u8),   // constant pool index of the name string
}

impl<'src> Compiler<'src> {
    pub fn new(source: &'src str, name: &'src str, heap: *mut Heap) -> Self {
        Self {
            chunk: Chunk::new(),
            source,
            locals: Vec::with_capacity(16),
            scope_depth: 0,
            registers: RegisterAllocator::new(),
            upvalues: Vec::new(),
            enclosing: None,
            name,
            kind: FunctionKind::Function,
            heap,
        }
    }

    pub fn child(parent: &mut Compiler<'src>, name: &'src str, kind: FunctionKind) -> Self {
        Self {
            chunk: Chunk::new(),
            source: parent.source,
            locals: Vec::with_capacity(8),
            scope_depth: parent.scope_depth + 1,
            registers: RegisterAllocator::new(),
            upvalues: Vec::new(),
            enclosing: Some(parent as *mut _),
            name,
            kind,
            heap: parent.heap
        }
    }

    pub fn heap(&mut self) -> &mut Heap {
        unsafe {
            &mut *self.heap
        }
    }

    pub fn finish(self) -> (Chunk, Vec<UpvalueDesc>) {
        (self.chunk, self.upvalues)
    }

    #[inline]
    pub fn emit(&mut self, op: Instructions, a: u8, b: u8, c: u8, line: line_type) {
        self.chunk.code.push(encode(op, a, b, c));
        self.chunk.lines.push(line);
    }

    #[inline]
    fn emit_w16(&mut self, op: Instructions, a: u8, bx: u16, line: line_type) {
        self.chunk.code.push(encode_w16(op, a, bx));
        self.chunk.lines.push(line);
    }

    #[inline]
    fn emit_w24(&mut self, op: Instructions, ax: u32, line: line_type) {
        self.chunk.code.push(encode_w24(op, ax));
        self.chunk.lines.push(line);
    }

    #[inline]
    fn emit_jump(&mut self, op: Instructions, a: u8) -> usize {
        self.chunk.code.push(encode_w16(op, a, 0xFFFF));
        self.chunk.code.len() - 1
    }

    #[inline]
    fn patch_jump(&mut self, idx: usize) {
        let offset = self.chunk.code.len() - idx - 1;
        debug_assert!(offset <= u16::MAX as usize, "jump too far");
        let op = (self.chunk.code[idx] >> 24) as u8;
        let a  = (self.chunk.code[idx] >> 16) as u8;
        self.chunk.code[idx] = encode_w16(
            unsafe { std::mem::transmute(op) },
            a,
            offset as u16,
        );
    }

    pub fn resolve_variable(&mut self, name: &str) -> ResolvedVar {
        if let Some(local) = self.locals.iter().rfind(|l| l.name == name) {
            return ResolvedVar::Local(local.register);
        }

        if let Some(enclosing) = self.enclosing {
            let resolved = unsafe { &mut *enclosing }.resolve_variable(name);
            return match resolved {
                ResolvedVar::Local(reg) => {
                    unsafe { &mut *enclosing }
                        .locals.iter_mut()
                        .find(|l| l.register == reg)
                        .unwrap()
                        .is_captured = true;
                    ResolvedVar::Upvalue(self.add_upvalue(reg, true))
                }
                ResolvedVar::Upvalue(idx) => {
                    ResolvedVar::Upvalue(self.add_upvalue(idx, false))
                }
                ResolvedVar::Global(id) => ResolvedVar::Global(id),
            };
        }

        let object_id = self.heap().alloc(Object::String(name.to_string()));
        // 3. Must be a global
        ResolvedVar::Global(self.chunk.add_constant(Value::string(object_id)))
    }

    fn add_upvalue(&mut self, index: u8, is_local: bool) -> u8 {
        // Deduplicate — don't add the same upvalue twice
        if let Some(i) = self.upvalues.iter()
            .position(|u| u.index == index && u.is_local == is_local)
        {
            return i as u8;
        }
        let i = self.upvalues.len() as u8;
        self.upvalues.push(UpvalueDesc { index, is_local });
        i
    }

    pub fn compile_literal(&mut self, literal: Literal) -> u8 {
        let line = literal.line_number();
        let dist = self.registers.alloc_temp();
        {
            if literal.token.token == TokenKind::Keyword(Keyword::True) {
                self.emit(Instructions::LoadBool, dist, 1, 0, line);
            }
            else if literal.token.token == TokenKind::Keyword(Keyword::False) {
                self.emit(Instructions::LoadBool, dist, 0, 0, line);
            }
            else {
                match &literal.token.value {
                    TokenValue::Null => {
                        self.emit(Instructions::LoadNil, dist, 1, 0, line);
                    },
                    TokenValue::Number(n) => {
                        if *n == (*n as i16) as f64 {
                            self.emit_w16(Instructions::LoadInt, dist, i16::cast_unsigned(*n as i16), line);
                        }
                        else {
                            let constant = self.chunk.add_constant(Value::number(*n));
                            self.emit(Instructions::LoadConst, dist, constant, 0, line);
                        }
                    },
                    TokenValue::String(cow) => {
                        let object_id = self.heap().alloc(Object::String(cow.to_string()));
                        let constant = self.chunk.add_constant(Value::string(object_id));
                        self.emit(Instructions::LoadConst, dist, constant, 0, line);
                    },
                }
            }

        }

        self.registers.free_temp();

        return dist;
    }

    pub fn compile_expression<'a>(&mut self, expression: Expressions<'a>) -> Result<u8, ParserError> {
        match expression {
            Expressions::Literal(literal) => {
                Ok(self.compile_literal(literal))
            }
            Expressions::Group(group) => {
                self.compile_expression(*group.expr)
            }
            Expressions::UnaryExpression(unary) => {
                let line = unary.line_number();
                let dist = self.registers.alloc_temp();
                let right = self.compile_expression(*unary.rhs)?;
                let op = match unary.op {
                    UnaryOp::Bang => Instructions::Not,
                    UnaryOp::Minus => Instructions::Neg,
                };
                self.emit(op, dist, right, 0, line);
                self.registers.free_temp();
                Ok(dist)
            }
            Expressions::BinaryExpression(binary) => {
                let line = binary.line_number();
                let dist = self.registers.alloc_temp();
                let left = self.compile_expression(*binary.lhs)?;
                self.registers.alloc_temp();
                let right = self.compile_expression(*binary.rhs)?;
                let op = match binary.op {
                    BinaryOp::Plus => Instructions::Add,
                    BinaryOp::Minus => Instructions::Sub,
                    BinaryOp::Star => Instructions::Mul,
                    BinaryOp::Slash => Instructions::Div
                };
                self.emit(op, dist, left, right, line);
                self.registers.free_temp();
                Ok(dist)
            }
            Expressions::EqualityExpression(binary) => {
                let line = binary.line_number();
                let dist = self.registers.alloc_temp();
                let left = self.compile_expression(*binary.lhs)?;
                self.registers.alloc_temp();
                let right = self.compile_expression(*binary.rhs)?;
                let op = match binary.op {
                    EqualityOp::EqualEqual => Instructions::Eq,
                    EqualityOp::BangEqual => Instructions::Neq,
                };
                self.emit(op, dist, left, right, line);
                self.registers.free_temp();
                Ok(dist)
            }
            Expressions::RelationalExpression(binary) => {
                let line = binary.line_number();
                let dist = self.registers.alloc_temp();
                let left = self.compile_expression(*binary.lhs)?;
                self.registers.alloc_temp();
                let right = self.compile_expression(*binary.rhs)?;
                let op = match binary.op {
                    RelationalOp::Less => Instructions::Lt,
                    RelationalOp::LessEqual => Instructions::Lte,
                    RelationalOp::Greater => Instructions::Gt,
                    RelationalOp::GreaterEqual => Instructions::Gte,
                };
                self.emit(op, dist, left, right, line);
                self.registers.free_temp();
                Ok(dist)
            }
            _ => Err(ParserError {
                error: ParserErrorDetails::Unimplemented,
                line: expression.line_number(),
            })
        }
    }

    pub fn compiler_print<'a>(&mut self, expression: Expressions<'a>) -> Result<(), ParserError> {
        let line_number = expression.line_number();
        let register = self.compile_expression(expression)?;
        self.emit(Instructions::Print, register, 0, 0, line_number);
        Ok(())
    }

    pub fn compile_statement<'a>(&mut self, statements: Statements<'a>) -> Result<(), ParserError> {
        match statements {
            Statements::PrintStatement(print_statement) => {
                self.compiler_print(print_statement.expr)
            },
            Statements::ExprStatement(expr_statement) => {
                self.compile_expression(expr_statement.expr)?;
                Ok(())
            }
            _ => Err(ParserError {
                error: ParserErrorDetails::Unimplemented,
                line: 0,
            })
        }
    }
}
