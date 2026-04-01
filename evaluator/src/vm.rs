use std::array;

use arrayvec::ArrayVec;
use common::{chunk::Chunk, error::EvaluateError, heap::{Heap, Object, ObjectId}, instructions::{Instructions, get_w16, get_w24, unpack_instruction}, value::Value};

const MAX_FRAMES: usize = 256;
const STACK_SIZE: usize = 256 * MAX_FRAMES; // 64 frames * 256 registers


pub struct CallFrame {
    pub closure: ObjectId,     // 4 — for upvalue access
    pub function: ObjectId,    // 4 — for chunk access
    pub ip: u32,               // 4 — saved on call, restored on return
    pub base: u32,             // 4 — register base in value stack
    pub is_constructor: bool,  // 1
    pub args_count: u8,        // 1
                               // 2 pad
                               // total: 20 bytes
}



pub struct Vm {
    // Call stack — fixed size, no allocation after startup
    frames: Vec<CallFrame>,

    // Value stack — flat array, registers are offsets into this
    stack: Box<[Value; STACK_SIZE]>,
    stack_top: usize,

    // Global variables
    globals: Vec<Value>,

    // Open upvalues — sorted by stack slot, closed on scope exit
    open_upvalues: Vec<ObjectId>,

    // The heap — owns all objects
    heap: Heap,
}

impl Vm {
    pub fn new(heap: Heap) -> Vm {
        Vm {
            heap,
            frames: Vec::with_capacity(MAX_FRAMES),
            stack: Box::new(array::from_fn(|_| Value::null())),
            stack_top: 1,
            globals: Vec::new(),
            open_upvalues: Vec::new(),
        }
    }

    pub fn run(&mut self, chunk: Chunk) -> Result<(), EvaluateError> {
        // Hot state — lives in registers for the duration of the loop
         let mut ip: usize = 0;
         let mut base: usize = 0;
         let mut code: *const u32 = chunk.code.as_ptr();
         let mut constants: *const Value = chunk.constants.as_ptr();

         macro_rules! load_frame {($frame: ident, $chunk: ident) => {
             ip        = $frame.ip;
             base      = $frame.base;
             code      = $chunk.code.as_ptr();
             constants = $chunk.constants.as_ptr();
         }}

         macro_rules! save_frame {() => {
             self.frames.last_mut().unwrap().ip = ip as u32;
         }}

         macro_rules! fetch {() => {{
             let i = unsafe { *code.add(ip) };
             ip += 1;
             i
         }}}

         macro_rules! reg {($r:expr) => {
             self.stack[base + $r as usize]
         }}

         macro_rules! constant {($i:expr) => {
             unsafe { *constants.add($i as usize) }
         }}

         loop {
             let instruction = fetch!();
             match unpack_instruction(instruction) {


                 // Loads
                 (Instructions::LoadConst, dst, bx, _) => {
                     reg!(dst) = constant!(bx);
                 }

                 (Instructions::LoadNil, dst, count, _) => {
                     for i in 0..count as usize {
                         self.stack[base + dst as usize + i] = Value::null();
                     }
                 }

                 (Instructions::LoadBool, dst, b, _) => {
                     reg!(dst) = Value::bool(b != 0);
                 }

                 (Instructions::LoadInt, _, _, _) => {
                     let (_, dst, v) = get_w16(instruction);
                     let v = v.cast_signed();
                     reg!(dst) = Value::number(v as f64);
                 }

                 // Arithmetic

                 (Instructions::Neg, dst, src, _) => {
                     reg!(dst) = Value::number(-reg!(src).as_number()?)
                 }

                 (Instructions::Not, dst, src, _) => {
                     reg!(dst) = Value::bool(reg!(src).is_falsy())
                 }

                 (Instructions::Add, dst, lhs, rhs) => {
                     let lhs = reg!(lhs);
                     let rhs = reg!(rhs);
                     if lhs.is_number() && rhs.is_number() {
                         reg!(dst) = Value::number(lhs.as_number_unchecked() + rhs.as_number_unchecked())
                     }
                     else if lhs.is_string() && rhs.is_string() {

                         let lhs = self.heap.get_string(lhs.unwrap_gc())?;
                         let rhs = self.heap.get_string(rhs.unwrap_gc())?;

                         let s = self.heap.alloc(Object::String(format!("{}{}", lhs, rhs)));
                         reg!(dst) = Value::string(s);
                     }
                     else {
                         Err(lhs.invalid_value_type())?
                     }
                 }

                 (Instructions::Sub, dst, lhs, rhs) => {
                     reg!(dst) = Value::number(reg!(lhs).as_number()? - reg!(rhs).as_number()?)
                 }

                 (Instructions::Mul, dst, lhs, rhs) => {
                     reg!(dst) = Value::number(reg!(lhs).as_number()? * reg!(rhs).as_number()?)
                 }
                 (Instructions::Div, dst, lhs, rhs) => {
                     reg!(dst) = Value::number(reg!(lhs).as_number()? / reg!(rhs).as_number()?)
                 }

                 // Comp
                 (Instructions::Lt, dst, lhs, rhs) => {
                     reg!(dst) = Value::bool(reg!(lhs).as_number()? < reg!(rhs).as_number()?)
                 }
                 (Instructions::Gt, dst, lhs, rhs) => {
                     reg!(dst) = Value::bool(reg!(lhs).as_number()? > reg!(rhs).as_number()?)
                 }
                 (Instructions::Lte, dst, lhs, rhs) => {
                     reg!(dst) = Value::bool(reg!(lhs).as_number()? <= reg!(rhs).as_number()?)
                 }
                 (Instructions::Gte, dst, lhs, rhs) => {
                     reg!(dst) = Value::bool(reg!(lhs).as_number()? >= reg!(rhs).as_number()?)
                 }

                 (Instructions::Eq, dst, lhs, rhs) => {
                     reg!(dst) = Value::bool(reg!(lhs).equals(reg!(rhs), &self.heap))
                 }
                 (Instructions::Neq, dst, lhs, rhs) => {
                     reg!(dst) = Value::bool(!(reg!(lhs).equals(reg!(rhs), &self.heap)))
                 }

                 // Call

                 (Instructions::Return, _, _, _) => {
                     if self.frames.is_empty() {
                         return Ok(());
                     }
                 }


                 // Misc
                 (Instructions::Print, a, _, _) => {
                     println!("{}", reg!(a).to_string(&mut self.heap))
                 }


                 _ => unreachable!(),
             }
         }
    }
}
