use crate::{constant_index_type, line_info::LineInfo, value::Value};

#[derive(Default)]
pub struct Chunk {
    pub code:      Vec<u32>,
    pub constants: Vec<Value>,
    pub lines:     LineInfo,
}


impl Chunk {
    pub fn new() -> Chunk {
        Default::default()
    }

    pub fn add_constant(&mut self, value: Value) ->  constant_index_type {
        // Deduplicate — only for numbers and strings, not objects
        if let Some(idx) = self.constants.iter().position(|v| *v == value) {
            return idx as constant_index_type;
        }
        let idx = self.constants.len();
        debug_assert!(idx < 256, "constant pool overflow");
        self.constants.push(value);
        idx as constant_index_type
    }
}
