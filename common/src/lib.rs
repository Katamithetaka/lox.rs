#![allow(non_camel_case_types)]


pub mod error;
pub mod tokens;
pub mod keywords;

pub type varint_type = u32;
pub type line_type = usize;
pub type stack_index_type = u8;
pub type stack_pointer_type = u16;
pub type register_index_type = u8;
pub type global_index_type = u8;
pub type instruction_length_type = u16;
