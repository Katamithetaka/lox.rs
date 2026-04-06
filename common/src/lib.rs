#![allow(non_camel_case_types)]


pub mod error;
pub mod tokens;
pub mod keywords;
pub mod instructions;
pub mod heap;
pub mod value;
pub mod chunk;
pub mod line_info;
pub mod debug_printer;

pub type varint_type = u32;
pub type line_type = u16;
pub type stack_index_type = u8;
pub type stack_pointer_type = u16;
pub type register_index_type = u8;
pub type global_index_type = u16;
pub type constant_index_type = u16;

pub type instruction_length_type = u16;

#[derive(Debug)]
pub enum ValueDebugType {
    Number(f64),
    Null,
    False,
    True,
    String(u32),
    Closure(u32),
    Function(u32),
    GlobalFn(u32),
    Class(u32),
    Instance(u32),
    BoundMethod(u32),

    Cell(u32),
}
