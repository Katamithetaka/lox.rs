use crate::{chunk::Chunk, instructions::{Instructions, get_w16, unpack_instruction}};

fn format_name(name: &str) -> String {
    format!("{name:16}")
}

fn format_single_register(name: &str, r: u8) -> String {
    format!("{} r{r}", format_name(name))
}

fn format_binary(name: &str, dst: u8, a: u8, b: u8) -> String {
    format!("{} r{dst} r{a} r{b}", format_name(name))
}


fn format_unary(name: &str, dst: u8, a: u8) -> String {
    format!("{} r{dst} r{a}", format_name(name))
}


pub fn format_instruction(instruction: u32) -> String {
    match unpack_instruction(instruction).0 {
        Instructions::NOP => {
            let (_, a, b, c) = unpack_instruction(instruction);
            format!("{} {a} {b} {c}", format_name("OP_NOP"))
        }
        Instructions::LoadConst => {
            let (_, a, b) = get_w16(instruction);
            format!("{} r{a} c{b}", format_name("OP_LOADCONST"))
        },
        Instructions::LoadBool => {
            let (_, a, b, _) = unpack_instruction(instruction);
            format!("{} r[{a}] {}", format_name("OP_LOADBOOL"), b != 0)
        },
        Instructions::LoadNil => {
            let (_, a, b, _) = unpack_instruction(instruction);
            format!("{} r[{a}..{b}]", format_name("OP_LOADNIL"))
        },
        Instructions::LoadInt => {
            let (_, r, b) = get_w16(instruction);
            format!("{} r{r} i{b}", format_name("OP_LOADI16"))
        },
        Instructions::Move => {
            let (_, a, b, _) = unpack_instruction(instruction);
            format!("{} r{a} r{b}", format_name("OP_MOVE"))
        },
        Instructions::Add => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_ADD", dst, a, b)
        },
        Instructions::Sub => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_SUB", dst, a, b)
        },
        Instructions::Mul => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_MUL", dst, a, b)
        },
        Instructions::Div => {
            let (_, dst, a, _) = unpack_instruction(instruction);
            format_unary("OP_DIV", dst, a)
        },
        Instructions::AddI8 => {
            let (_, dst, src, imm) = unpack_instruction(instruction);
            format!("{} r{dst} r{src} i{}", format_name("OP_ADD_I8"), u8::cast_signed(imm))
        },
        Instructions::SubI8 => {
            let (_, dst, src, imm) = unpack_instruction(instruction);
            format!("{} r{dst} r{src} i{}", format_name("OP_SUB_I8"), u8::cast_signed(imm))
        },
        Instructions::MulI8 => {
            let (_, dst, src, imm) = unpack_instruction(instruction);
            format!("{} r{dst} r{src} i{}", format_name("OP_MUL_I8"), u8::cast_signed(imm))
        },
        Instructions::DivI8 => {
            let (_, dst, src, imm) = unpack_instruction(instruction);
            format!("{} r{dst} r{src} i{}", format_name("OP_DIV_I8"), u8::cast_signed(imm))
        },
        Instructions::AddI16Assign => {
            let (_, dst, imm) = get_w16(instruction);
            format!("{} r{dst} i{}", format_name("OP_ADD_I16_ASSIGN"), u16::cast_signed(imm))
        },
        Instructions::SubI16Assign => {
            let (_, dst, imm) = get_w16(instruction);
            format!("{} r{dst} i{}", format_name("OP_SUB_I16_ASSIGN"), u16::cast_signed(imm))
        },
        Instructions::MulI16Assign => {
            let (_, dst, imm) = get_w16(instruction);
            format!("{} r{dst} i{}", format_name("OP_MUL_I16_ASSIGN"), u16::cast_signed(imm))
        },
        Instructions::DivI16Assign => {
            let (_, dst, imm) = get_w16(instruction);
            format!("{} r{dst} i{}", format_name("OP_DIV_I16_ASSIGN"), u16::cast_signed(imm))
        },
        Instructions::Neg => {
            let (_, dst, a, _) = unpack_instruction(instruction);
            format_unary("OP_NEG", dst, a)
        },
        Instructions::Not => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_NOT", dst, a, b)
        },
        Instructions::Eq => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_EQ", dst, a, b)
        },
        Instructions::Neq => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_NEQ", dst, a, b)
        },
        Instructions::Lt => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_LT", dst, a, b)
        },
        Instructions::Lte => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_LTE", dst, a, b)
        },
        Instructions::Gt => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_GT", dst, a, b)
        },
        Instructions::Gte => {
            let (_, dst, a, b) = unpack_instruction(instruction);
            format_binary("OP_GTE", dst, a, b)

        },
        Instructions::Jump => {
            let (_, _, a) = get_w16(instruction);
            format!("{} {}", format_name("OP_JMP"), u16::cast_signed(a))
        },
        Instructions::JumpIfFalse => {
            let (_, r, b) = get_w16(instruction);
            format!("{} r{r} {}", format_name("OP_JMP_IF_FALSE"), u16::cast_signed(b))
        },
        Instructions::JumpIfTrue => {
            let (_, r, b) = get_w16(instruction);
            format!("{} r{r} {}", format_name("OP_JMP_IF_FALSE"), u16::cast_signed(b))
        },
        Instructions::DefGlobal => {
            let (_, r, dist) = get_w16(instruction);
            format!("{}  r{r} g{dist} ", format_name("OP_DEF_GLOBAL"))
        }
        Instructions::GetGlobal => {
            let (_, dist, global) = get_w16(instruction);
            format!("{} r{dist} g{global}", format_name("OP_GET_GLOBAL"))
        },
        Instructions::SetGlobal => {
            let (_, r, dist) = get_w16(instruction);
            format!("{} r{r} g{dist}", format_name("OP_SET_GLOBAL"))
        },
        Instructions::GetUpvalue => {
            let (_, dist, upvalue, _) = unpack_instruction(instruction);
            format!("{} r{dist} u{upvalue}", format_name("OP_GET_UPVALUE"))
        },
        Instructions::SetUpvalue => {
            let (_, upvalue , dist, _) = unpack_instruction(instruction);
            format!("{} u{upvalue} r{dist}", format_name("OP_SET_UPVALUE"))
        },
        Instructions::CloseUpvalue => {
            let (_, dist, _, _) = unpack_instruction(instruction);
            format_single_register("OP_CLOSE_UPVALUE", dist)
        },
        Instructions::Closure => {
            let (_, dst, global) = get_w16(instruction);

            format!("{} r{dst} g{global}", format_name("OP_CLOSURE"))
        },
        Instructions::Call => {
            let (_, a, b, c) = unpack_instruction(instruction);

            format!("{} r{a} r[{}..{}] -> r{c}", format_name("OP_CALL"), c + 1, c + b + 1)
        },
        Instructions::CallGlobal => {
            let (_, g, b, c) = unpack_instruction(instruction);

            format!("{} g{g} r[{}..{}] -> r{c}", format_name("OP_CALL_GLOBAL"), c + 1, c + b + 1)
        },
        Instructions::CallMethod => {
            let (_, method, a, b) = unpack_instruction(instruction);
            format!("{} r{method} r{a} r[{}..{}]", format_name("OP_CALL_METHOD"), a + 1, a + b + 1)
        },
        Instructions::Return => {
            let (_, r, _, _) = unpack_instruction(instruction);
            format_single_register("OP_RETURN", r)
        },
        Instructions::ReturnNil => {
            format!("{}", format!("OP_RETURN_NIL"))
        },
        Instructions::Class => {
            let (_, a, b, _) = unpack_instruction(instruction);
            format!("{} r{a} c{b}", format_name("OP_CLASS"))
        },
        Instructions::GetField => {
            let (_, a, b, c) = unpack_instruction(instruction);
            format!("{} r{a} r{b} c{c}", format_name("OP_GET_FIELD"))
        },
        Instructions::SetField => {
            let (_, a, b, c) = unpack_instruction(instruction);
            format!("{} r{a} r{b} c{c}", format_name("OP_SET_FIELD"))
        },
        Instructions::DefMethod => {
            let (_, a, b, c) = unpack_instruction(instruction);
            format!("{} r{a} r{b} c{c}", format_name("OP_DEF_METHOD"))
        },
        Instructions::Inherit => {
            let (_, a, b, _) = unpack_instruction(instruction);
            format!("{} r{a} r{b}", format_name("OP_INHERIT"))
        },
        Instructions::GetSuper => {
            let (_, a, b, c) = unpack_instruction(instruction);
            format!("{} r{a} r{b} c{c}", format_name("OP_SUPER"))
        },
        Instructions::Print => {
            let (_, r, _, _) = unpack_instruction(instruction);

            format_single_register("OP_PRINT", r)
        },
    }
}

pub fn dissassemble(chunk: &Chunk, name: &str) {
    // Hot state — lives in registers for the duration of the loop
    let mut ip: usize = 0;
    let code: *const u32 = chunk.code.as_ptr();

    eprintln!("== {name} ==");

    macro_rules! fetch {() => {{
        let i = unsafe { *code.add(ip) };
        ip += 1;
        i
    }}}

    for (i, constant) in chunk.constants.iter().enumerate() {
        eprintln!("c{} = {constant:?}", i)
    }

    eprintln!("\n");
    while ip < chunk.code.len() {
        eprint!("{ip:04} ");
        let instruction = fetch!();
        eprintln!("{}", format_instruction(instruction))
    }

    eprintln!("== ~{name} ==");

}
