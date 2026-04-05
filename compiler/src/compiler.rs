use ast_parser::{expressions::{Expressions, LineNumber, prelude::{BinaryOp, EqualityOp, Identifier, Literal, LogicalExpression, LogicalOp, RelationalOp, UnaryOp}}, scanner::TokenValue, statements::{Statements, prelude::IfStatement}};
use common::{chunk::Chunk, constant_index_type, debug_printer::dissassemble, error::{EvaluateError, ParserError, ParserErrorDetails, ProgramError}, global_index_type, heap::{Function, Heap, Object}, instructions::{Instructions, encode, encode_w16,}, keywords::Keyword, line_type, tokens::TokenKind, value::{FunctionKind, Value}};

use crate::{global_table::GlobalTable, register_allocator::RegisterAllocator};

pub struct Compiler<'src> {
    // Output
    pub chunk: Chunk,

    // Source
    source: &'src str,

    // Globals
    global_table: *mut GlobalTable,

    // Scope
    locals: Vec<Local>,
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

#[derive(Clone, Debug)]
pub struct Local {
    pub name: String,
    pub depth: u32,
    pub register: u8,
    pub is_declared: bool,
    pub is_readable: bool,
    pub is_captured: bool,  // needs CLOSE_UPVALUE on scope exit
}

pub struct UpvalueDesc {
    pub index: u8,           // register or upvalue index in enclosing scope
    pub is_local: bool,      // true = capture local, false = capture upvalue
}

pub enum ResolvedVar {
    Local(Local),    // register index
    Upvalue(u8),  // upvalue slot index
    Global(Option<global_index_type>),   // constant pool index of the name string
}

#[derive(Clone)]
pub enum DeclaredVariable {
    Local(Local),
    Global(global_index_type),
}

impl<'src> Compiler<'src> {
    pub fn new(source: &'src str, name: &'src str, heap: *mut Heap, global_table: *mut GlobalTable) -> Self {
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
            global_table,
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
            heap: parent.heap,
            global_table: parent.global_table,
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
    pub fn emit_w16(&mut self, op: Instructions, a: u8, bx: u16, line: line_type) {
        self.chunk.code.push(encode_w16(op, a, bx));
        self.chunk.lines.push(line);
    }

    fn is_constructor(&self) -> bool {
        match self.kind {
            FunctionKind::Function => false,
            FunctionKind::Method { .. } => self.name == "init",
        }
    }

    // #[inline]
    // fn emit_w24(&mut self, op: Instructions, ax: u32, line: line_type) {
    //     self.chunk.code.push(encode_w24(op, ax));
    //     self.chunk.lines.push(line);
    // }

    #[inline]
    fn emit_jump(&mut self, op: Instructions, a: u8, line: line_type) -> usize {
        self.chunk.code.push(encode_w16(op, a, 0xFFFF));
        self.chunk.lines.push(line);
        self.chunk.code.len() - 1
    }

    #[inline]
    fn jump_to(&mut self, op: Instructions, a: u8, address: usize, line: line_type) -> usize {
        let offset: isize = -(self.chunk.code.len() as isize - address as isize as isize);

        debug_assert!(offset >= i16::MIN as isize && offset <= i16::MAX as isize, "jump too far");

        let offset = offset as i16;


        self.chunk.code.push(encode_w16(op, a, i16::cast_unsigned(offset)));
        self.chunk.lines.push(line);
        self.chunk.code.len() - 1
    }

    #[inline]
    fn get_address(&self) -> usize {
        self.chunk.code.len() - 1
    }

    #[inline]
    fn patch_jump(&mut self, idx: usize) {
        let offset = (self.chunk.code.len() as isize) - (idx as isize) - 1;
        debug_assert!(offset >= i16::MIN as isize && offset <= i16::MAX as isize, "jump too far");
        let offset = offset as i16;

        let op = (self.chunk.code[idx] >> 24) as u8;
        let a  = (self.chunk.code[idx] >> 16) as u8;
        self.chunk.code[idx] = encode_w16(
            unsafe { std::mem::transmute(op) },
            a,
            i16::cast_unsigned(offset),
        );
    }

    pub fn resolve_variable(&mut self, name: &str) -> ResolvedVar {
        if let Some(local) = self.locals.iter().rfind(|l| l.name == name && l.is_declared == true) {
            return ResolvedVar::Local(local.clone());
        }

        if let Some(enclosing) = self.enclosing {
            let resolved = unsafe { &mut *enclosing }.resolve_variable(name);
            return match resolved {
                ResolvedVar::Local(reg) => {
                    unsafe { &mut *enclosing }
                        .locals.iter_mut()
                        .find(|l| l.register == reg.register)
                        .unwrap()
                        .is_captured = true;
                    ResolvedVar::Upvalue(self.add_upvalue(reg.register, true))
                }
                ResolvedVar::Upvalue(idx) => {
                    ResolvedVar::Upvalue(self.add_upvalue(idx, false))
                }
                ResolvedVar::Global(id) => ResolvedVar::Global(id),
            };
        }

        // 2. get a global that HAS already been declared
        if let Some(global) = self.global_table().resolve_declared(name) {
            return ResolvedVar::Global(Some(global));
        }

        // 3. get a local that is a function
        if let Some(function) = self.locals.iter().rfind(|l| l.name == name && l.is_readable) {
            return ResolvedVar::Local(function.clone());

        }

        ResolvedVar::Global(Some(self.global_table().predeclare(name)))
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

    pub fn load_value(&mut self, value: Value, line: line_type) -> u8 {
        let dist = self.registers.alloc_temp();
        if value.is_bool() {
            let v = if value.as_bool_unchecked() { 1 } else { 0 };
            self.emit(Instructions::LoadBool, dist, v, 0, line);
        }
        else if value.is_number() {
            let n = value.as_number_unchecked();
            if n == (n as i16) as f64 {
                self.emit_w16(Instructions::LoadInt, dist, i16::cast_unsigned(n as i16), line);
            }
            else {
                let constant = self.chunk.add_constant(Value::number(n));
                self.emit_w16(Instructions::LoadConst, dist, constant,  line);
            }
        }

        else {
            let constant = self.chunk.add_constant(value);
            self.emit_w16(Instructions::LoadConst, dist, constant,  line);
        }

        self.registers.free_temp();

        dist
    }

    pub fn compile_literal(&mut self, literal: &Literal) -> u8 {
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
                            self.emit_w16(Instructions::LoadConst, dist, constant, line);
                        }
                    },
                    TokenValue::String(cow) => {
                        let object_id = self.heap().alloc(Object::String(cow.to_string()));
                        let constant = self.chunk.add_constant(Value::string(object_id));
                        self.emit_w16(Instructions::LoadConst, dist, constant, line);
                    },
                }
            }

        }

        self.registers.free_temp();

        return dist;
    }

    pub fn compile_if_statement<'a>(&mut self, statement: &'src IfStatement<'a>) -> Result<(), ProgramError> {

        let mut branch_begins = vec![];
        let mut branch_ends = vec![];

        for (expr, statements, line) in statement.statements.iter() {
            if let Some(jmp_index) = branch_begins.last() {
                self.patch_jump(*jmp_index);
            }

            if let Some(expr) = expr {
                let r = self.compile_expression(&expr)?;
                let jmp_index = self.emit_jump(Instructions::JumpIfFalse, r, *line);
                branch_begins.push(jmp_index);
            }
            else {
                let r = self.load_value(Value::bool(true), *line);
                let jmp_index = self.emit_jump(Instructions::JumpIfFalse, r, *line);
                branch_begins.push(jmp_index);
            }


            self.compile_statement(&statements)?;
            let jmp_index = self.emit_jump(Instructions::Jump, 0, *line);
            branch_ends.push(jmp_index);
        }

        if let Some(jmp_index) = branch_begins.last() {
            self.patch_jump(*jmp_index);
        }

        for end in branch_ends {
            self.patch_jump(end);
        }

        Ok(())
    }

    pub fn compile_binary_expression<'a>(&mut self, op: Instructions, left: &Expressions<'a>, right: &Expressions<'a>, line_number: line_type) -> Result<u8, ProgramError> {

        let dist = self.registers.alloc_temp();
        let left = self.compile_expression(left)?;
        self.registers.alloc_temp();
        let right = self.compile_expression(right)?;

        self.emit(op, dist, left, right, line_number);
        self.registers.free_temp();

        Ok(dist)
    }

    pub fn compile_logical_expression<'a>(&mut self, expression: &LogicalExpression<'a>) -> Result<u8, ProgramError> {
        let op = match expression.op {
            LogicalOp::Or => Instructions::JumpIfTrue,
            LogicalOp::And => Instructions::JumpIfFalse,
        };

        let r = self.compile_expression(&expression.lhs)?;
        let j = self.emit_jump(op, r, expression.line_number());
        let rhs = self.compile_expression(&expression.rhs)?;
        self.emit(Instructions::Move, r, rhs, 0, expression.line_number());
        self.patch_jump(j);
        return Ok(r);
    }

    pub fn compile_expression_force_allocate<'a>(&mut self, expression: &Expressions<'a>) -> Result<u8, ProgramError> {
        if let Expressions::Identifier(identifier) = expression {
            if let ResolvedVar::Local(local) = self.resolve_variable(&identifier.token) {
                if !local.is_readable {
                    return Err(ParserError { error: ParserErrorDetails::InvalidAssignementTarget, line: identifier.line_number() })?
                };

                let r = self.registers.alloc_temp();
                self.emit(Instructions::Move, r, local.register, 0, identifier.line);
                self.registers.free_temp();
                Ok(r)
            }
            else {
                self.compile_expression(expression)
            }
        }
        else {
            self.compile_expression(expression)
        }
    }

    pub fn compile_expression<'a>(&mut self, expression: &Expressions<'a>) -> Result<u8, ProgramError> {
        match expression {
            Expressions::Literal(literal) => {
                Ok(self.compile_literal(literal))
            }
            Expressions::Group(group) => {
                self.compile_expression(&group.expr)
            }
            Expressions::Identifier(identifier) => {
                match self.resolve_variable(&identifier.token) {
                    ResolvedVar::Local(local) => {
                        if !local.is_readable {
                            dbg!(&identifier.token);
                            return Err(ParserError { error: ParserErrorDetails::InvalidAssignementTarget, line: identifier.line_number() })?
                        };
                        return Ok(local.register)
                    },
                    ResolvedVar::Upvalue(upvalue) => {
                        let dst = self.registers.alloc_temp();
                        self.emit(Instructions::GetUpvalue, dst, upvalue, 0, identifier.line_number());
                        self.registers.free_temp();
                        return Ok(dst)
                    },
                    ResolvedVar::Global(global) => {
                        let global = global.ok_or_else(|| EvaluateError::UndefinedVariable)?;

                        let dst = self.registers.alloc_temp();
                        self.emit_w16(Instructions::GetGlobal, dst, global, identifier.line_number());
                        self.registers.free_temp();
                        return Ok(dst)
                    },
                }
            }
            Expressions::UnaryExpression(unary) => {
                let line = unary.line_number();
                let dist = self.registers.alloc_temp();
                let right = self.compile_expression(&unary.rhs)?;
                let op = match unary.op {
                    UnaryOp::Bang => Instructions::Not,
                    UnaryOp::Minus => Instructions::Neg,
                };
                self.emit(op, dist, right, 0, line);
                self.registers.free_temp();
                Ok(dist)
            }
            Expressions::BinaryExpression(binary) => {

                let op = match binary.op {
                    BinaryOp::Plus => Instructions::Add,
                    BinaryOp::Minus => Instructions::Sub,
                    BinaryOp::Star => Instructions::Mul,
                    BinaryOp::Slash => Instructions::Div
                };
                self.compile_binary_expression(op, &binary.lhs, &binary.rhs, binary.line_number())

            }
            Expressions::EqualityExpression(binary) => {
                let op = match binary.op {
                    EqualityOp::EqualEqual => Instructions::Eq,
                    EqualityOp::BangEqual => Instructions::Neq,
                };

                self.compile_binary_expression(op, &binary.lhs, &binary.rhs, binary.line_number())
            }
            Expressions::RelationalExpression(binary) => {

                let op = match binary.op {
                    RelationalOp::Less => Instructions::Lt,
                    RelationalOp::LessEqual => Instructions::Lte,
                    RelationalOp::Greater => Instructions::Gt,
                    RelationalOp::GreaterEqual => Instructions::Gte,
                };

                self.compile_binary_expression(op, &binary.lhs, &binary.rhs, binary.line_number())

            }
            Expressions::AssignmentExpression(binary) => {
                let line = binary.line_number();
                self.registers.alloc_temp();
                let right = self.compile_expression(&binary.rhs)?;
                self.registers.free_temp();
                self.set_variable(&binary.lhs.token, right, line)
            },
            Expressions::LogicalExpression(logical) => {
                self.compile_logical_expression(logical)
            },
            Expressions::CallExpression(call_expr) => {
                let callee_src = self.compile_expression_force_allocate(&call_expr.lhs)?;


                let num_args = call_expr.arguments.len() as u8;

                for i in call_expr.arguments.iter() {
                    self.registers.alloc_temp();
                    self.compile_expression_force_allocate(i)?;
                }

                self.emit(Instructions::Call, callee_src, num_args, 0, call_expr.line_number());

                for _ in 0..num_args {
                    self.registers.free_temp();
                }


                Ok(callee_src)
            }
            _ => Err(ParserError {
                error: ParserErrorDetails::Unimplemented,
                line: expression.line_number(),
            })?
        }
    }

    pub fn compiler_print<'a>(&mut self, expression: &Expressions<'a>) -> Result<(), ProgramError> {
        let line_number = expression.line_number();
        let register = self.compile_expression(expression)?;
        self.emit(Instructions::Print, register, 0, 0, line_number);
        Ok(())
    }


    pub fn collect_globals(stmts: &[Statements], table: &mut GlobalTable) {

        for stmt in stmts {
            match stmt {
                Statements::DeclareStatement(v) => table.predeclare(&v.ident.token),
                Statements::FunctionDeclareStatement(f) => table.predeclare(&f.ident.token),
                Statements::ClassDeclareStatement(c) => table.predeclare(&c.ident.token),
                _ => 0
            };
        };
    }

    fn declare_local(&mut self, variable_name: String, declared: bool, readable: bool, line: line_type) -> Result<(), ProgramError> {
        if let Some(_) = self.locals.iter().find(|c| c.depth == self.scope_depth && &c.name == &variable_name) {
            eprintln!("here!");
            Err(ParserError {
                error: ParserErrorDetails::VariableRedeclaration,
                line: line,
            })?
        }
        let local = self.registers.alloc_local();
        let local = Local { name: variable_name.to_string(), depth: self.scope_depth, register: local, is_declared: declared, is_readable: readable, is_captured: false };
        self.locals.push(local);
        Ok(())

    }

    fn collect_locals(&mut self, stmts: &[Statements]) -> Result<usize, ProgramError> {


        return stmts.iter().map(|stmt| match stmt {
                Statements::DeclareStatement(v) => {
                    self.declare_local(v.ident.token.to_string(), false, false, v.ident.line)?;
                    Ok(1)
                },
                Statements::FunctionDeclareStatement(f) => {
                    self.declare_local(f.ident.token.to_string(), false, true, f.ident.line)?;
                    Ok(1)
                },
                Statements::ClassDeclareStatement(c) => {
                    self.declare_local(c.ident.token.to_string(), false, false, c.ident.line)?;
                    Ok(1)
                },
                _ => Ok(0)
            }).sum();
    }

    pub fn global_table(&mut self) -> &mut GlobalTable {
        unsafe { &mut *self.global_table }
    }

    fn create_variable(&mut self, variable_name: &str) -> DeclaredVariable {
        if self.scope_depth == 0 {
            return DeclaredVariable::Global(self.global_table().resolve(variable_name).unwrap())
        }
        else {
            eprintln!("creating variable {} for scope {}", variable_name, self.scope_depth);
            let local = self.locals.iter_mut().find(|c| &c.name == variable_name && c.depth == self.scope_depth).expect("Locals should be pre-declared per scope!");
            let return_val = local.clone();
            local.is_declared = true;
            return DeclaredVariable::Local(return_val);
        }
    }

    fn set_variable(&mut self, variable_name: &str, r: u8, line: line_type) -> Result<u8, ProgramError> {
        match self.resolve_variable(&variable_name) {
            ResolvedVar::Local(local) => {
                if !local.is_declared {
                    return Err(ParserError { error: ParserErrorDetails::InvalidAssignementTarget, line: line })?
                };

                self.emit(Instructions::Move, local.register, r, 0, line);
            },
            ResolvedVar::Upvalue(upvalue) => {
                self.emit(Instructions::SetUpvalue, upvalue, r, 0, line);
            }
            ResolvedVar::Global(global) => {
                let global = global.ok_or_else(|| EvaluateError::UndefinedVariable)?;
                self.emit_w16(Instructions::SetGlobal, r, global, line);
            },
        };
        return Ok(r);
    }

    fn init_variable(&mut self, variable: DeclaredVariable, register: u8, line: line_type) -> Result<(), ProgramError> {
        match variable {
            DeclaredVariable::Local(local) => {
                eprintln!("init variable {} for scope {}", local.name, self.scope_depth);

                if local.is_declared {
                    // This isn't supposed to happen!
                    Err(ParserError {
                        error: ParserErrorDetails::VariableRedeclaration,
                        line,
                    })?;
                }

                self.locals.iter_mut().rfind(|c| c.name == local.name && c.depth == local.depth).expect("Init a local that wasn't declared? (unreachable)").is_readable = true;
                if local.register != register {
                    self.emit(Instructions::Move, local.register, register, 0, line);
                }
            },
            DeclaredVariable::Global(global) => {
                self.global_table().declare(global as usize);
                self.emit_w16(Instructions::DefGlobal,  register, global, line);
            },
        }

        Ok(())
    }

    fn end_scope(&mut self, line: line_type) {
        // Walk locals backwards, pop everything from current scope
        while let Some(local) = self.locals.last() {
            if local.depth < self.scope_depth {
                break;
            }
            let local = self.locals.pop().unwrap();
            if local.is_captured {
                self.emit(Instructions::CloseUpvalue, local.register, 0, 0, line);
            }
            self.registers.free_local();
        }
        self.scope_depth -= 1;
    }

    pub fn compile_function_body<'a>(&mut self,name: &'src str, arguments: &'src [Identifier<'a>], statements: &'src [Statements<'a>], function_kind: FunctionKind, line: line_type) -> Result<(Chunk, Vec<UpvalueDesc>), ProgramError> {
        let mut compiler = Compiler::child(self, name, function_kind);

        match function_kind {
            FunctionKind::Method { is_derived: true } => {
                compiler.declare_local("this".to_string(), true, true, line)?;
                compiler.declare_local("super".to_string(), true, true, line)?;
            }
            FunctionKind::Method { is_derived: false } => {
                compiler.declare_local("this".to_string(), true, true, line)?;
            }
            FunctionKind::Function => {
            }
        };

        for arg in arguments {

            compiler.declare_local(arg.token.to_string(), true, true, arg.line_number())?;
        }

        compiler.collect_locals(statements)?;
        let mut has_return = false;
        for stmt in statements {
            compiler.compile_statement(stmt)?;
            if stmt.is_return() {
                has_return = true;
                break;
            }
        }

        if !has_return {
            eprintln!("Adding manual return!");
            if compiler.is_constructor() {
                let r = compiler.locals.iter().rfind(|f| f.name == "this").unwrap().register;
                // TODO: replace with global compiler line number later
                compiler.emit_return(Instructions::Return, r, line);
            }
            else {

                compiler.emit_return(Instructions::ReturnNil, 0, line);
            }
        }

        Ok(compiler.finish())
    }
    pub fn emit_closure(&mut self, variable: DeclaredVariable, function: constant_index_type, upvalues: &[UpvalueDesc], line: line_type) -> u8 {
        let dst = match &variable {
            DeclaredVariable::Local(local) => local.register,
            DeclaredVariable::Global(_) => self.registers.alloc_temp(),
        };

        self.emit_w16(Instructions::Closure, dst, function, line);

        for uv in upvalues {
            // one word per upvalue descriptor
            // is_local in byte 1 (the 'a' field)
            // index    in byte 2 (the 'b' field)
            let is_local = if uv.is_local {
                1
            } else {
                0
            };
            self.emit(Instructions::NOP, is_local, uv.index, 0, line);
        }

        dst
    }

    pub fn emit_return(&mut self, instruction: Instructions, register: u8, line: line_type) {
        for local in self.locals.clone().iter().rev() {
            if local.is_captured {
                self.emit(Instructions::CloseUpvalue, local.register, 0, 0, line);
            }
        }
        self.emit(instruction, register, 0, 0, line);
    }


    pub fn compile_statement<'a>(&mut self, statements: &'src Statements<'a>) -> Result<(), ProgramError> {
        match statements {
            Statements::PrintStatement(print_statement) => {
                self.compiler_print(&print_statement.expr)
            },
            Statements::ExprStatement(expr_statement) => {
                self.compile_expression(&expr_statement.expr)?;
                Ok(())
            },
            Statements::DeclareStatement(declare_statement) => {
                let line = declare_statement.ident.line_number();

                let variable = self.create_variable(&declare_statement.ident.token);
                let r = if let Some(expression) = &declare_statement.expr {
                    let r = self.compile_expression(expression)?;
                    r
                }
                else {
                    self.load_value(Value::null(), line)
                };

                self.init_variable(variable, r, line)?;
                Ok(())
            },
            Statements::BlockStatement(block_statement) => {
                self.scope_depth += 1;
                let _locals_count = self.collect_locals(&block_statement.statements)?;

                self.compile_statements(&block_statement.statements)?;
                self.end_scope(block_statement.end_line);
                Ok(())
            },
            Statements::WhileStatement(while_statement) => {
                let addr = self.get_address();
                let r = self.compile_expression(&while_statement.expression)?;
                let idx = self.emit_jump(Instructions::JumpIfFalse, r, while_statement.expression.line_number());
                self.compile_statement(&while_statement.statement)?;
                self.jump_to(Instructions::Jump, 0, addr, while_statement.expression.line_number());
                self.patch_jump(idx);

                Ok(())
            },
            Statements::ForStatement(for_statement) => {
                self.scope_depth += 1;

                if let Some(dec) = &for_statement.variable_declare {
                    self.collect_locals(&[*dec.clone()])?;
                    self.compile_statement(&dec)?;
                }

                let addr = self.get_address();
                let r = if let Some(cmp) = &for_statement.test {
                    self.compile_expression(&cmp)?
                }
                else {
                    self.load_value(Value::bool(true), for_statement.begin_line)
                };
                let idx = self.emit_jump(Instructions::JumpIfFalse, r, for_statement.begin_line);


                self.compile_statement(&for_statement.statement)?;

                if let Some(inc) = &for_statement.inc {
                    self.compile_expression(&inc)?;
                }
                self.jump_to(Instructions::Jump, 0, addr, for_statement.end_line);
                self.patch_jump(idx);
                self.end_scope(for_statement.end_line);
                Ok(())
            },
            Statements::IfStatement(if_statement) => {
                self.compile_if_statement(if_statement)
            }
            Statements::FunctionDeclareStatement(function_declare_statement) => {
                let line = function_declare_statement.ident.line_number();

                let variable = self.create_variable(&function_declare_statement.ident.token);

                let (chunk, upvalues) = self.compile_function_body(&function_declare_statement.ident.token,
                    &function_declare_statement.args,
                    &function_declare_statement.statements,
                    function_declare_statement.function_kind,
                    function_declare_statement.ident.line_number()
                )?;

                dissassemble(&chunk, &function_declare_statement.ident.token);

                let func = self.heap().alloc(Object::Function(Function  {
                    name: function_declare_statement.ident.token.to_string(),
                    args_count: function_declare_statement.args.len() as u8,
                    upvalue_count: upvalues.len() as u8,
                    chunk,
                    kind: function_declare_statement.function_kind,
                }));

                let constant = self.chunk.add_constant(Value::function(func));
                let r = self.emit_closure(variable.clone(), constant, &upvalues, line);
                self.init_variable(variable, r, line)?;

                Ok(())
            }
            Statements::ReturnStatement(return_statement) => {
                if let None = self.enclosing {
                    Err(ParserError {
                        error: ParserErrorDetails::InvalidReturnStatement,
                        line: return_statement.line_number,
                    })?;
                }

                match (self.is_constructor(), &return_statement.expr) {
                    (true, Some(_)) =>  Err(ParserError {
                        error: ParserErrorDetails::InvalidReturnStatement,
                        line: return_statement.line_number,
                    })?,
                    _ => {}
                }



                if self.is_constructor() {
                    let r = self.locals.iter().rfind(|f| f.name == "this").unwrap().register;
                    self.emit_return(Instructions::Return, r,   return_statement.line_number);
                }
                else {
                    if let Some(expr) = &return_statement.expr {
                        let r = self.compile_expression(expr)?;
                        self.emit_return(Instructions::Return, r,   return_statement.line_number);
                    }
                    else {
                        self.emit_return(Instructions::ReturnNil,  0,  return_statement.line_number);
                    }
                }



                Ok(())
            }
            _ => Err(ParserError {
                error: ParserErrorDetails::Unimplemented,
                line: 0,
            })?
        }
    }

    pub fn compile_statements(&mut self, statements: &'src [Statements<'_>]) -> Result<(), ProgramError> {
        for instruction in statements {
            self.compile_statement(instruction)?
        }
        Ok(())
    }
}
