
#[repr(u8)]
#[derive(strum::FromRepr, Debug)]
pub enum Instructions {
    NOP = 0,
    LoadConst,
    LoadBool,
    LoadNil,
    LoadInt,
    Move,
    Add,
    Sub,
    Mul,
    Div,
    AddI8,
    SubI8,
    MulI8,
    DivI8,
    AddI16Assign,
    SubI16Assign,
    MulI16Assign,
    DivI16Assign,
    Neg,
    Not,
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    Jump,
    JumpIfFalse,
    JumpIfTrue,
    DefGlobal,
    GetGlobal,
    SetGlobal,
    GetUpvalue,
    SetUpvalue,
    CloseUpvalue,
    Closure,
    Call,
    CallGlobal,
    CallMethod,
    Return,
    ReturnNil,
    Class,
    GetField,
    SetField,
    DefMethod,
    Inherit,
    GetSuper,
    Print,
}

#[inline]
pub fn unpack_instruction(instruction: u32) -> (Instructions, u8, u8, u8) {
    (
        unsafe { std::mem::transmute((instruction >> 24) as u8) },
        (instruction >> 16) as u8,
        (instruction >> 8)  as u8,
        (instruction)       as u8,
    )
}

#[inline]
pub fn get_w16(instruction: u32) -> (Instructions, u8, u16) {
    (
        unsafe { std::mem::transmute((instruction >> 24) as u8) },
        (instruction >> 16) as u8,
        (instruction)       as u16,  // lower 16 bits, b and c combined
    )
}

#[inline]
pub fn get_w24(instruction: u32) -> (Instructions, u32) {
    (
        unsafe { std::mem::transmute((instruction >> 24) as u8) },
        instruction & 0x00FF_FFFF,   // lower 24 bits
    )
}

#[inline]
pub fn encode(op: Instructions, a: u8, b: u8, c: u8) -> u32 {
    (op as u32) << 24 | (a as u32) << 16 | (b as u32) << 8 | (c as u32)
}

#[inline]
pub fn encode_w16(op: Instructions, a: u8, bx: u16) -> u32 {
    (op as u32) << 24 | (a as u32) << 16 | (bx as u32)
}

#[inline]
pub fn encode_w24(op: Instructions, ax: u32) -> u32 {
    debug_assert!(ax <= 0x00FF_FFFF, "ax overflows 24 bits");
    (op as u32) << 24 | ax
}
