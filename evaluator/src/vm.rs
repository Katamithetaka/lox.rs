use std::{array};

use common::{
    chunk::Chunk, debug_printer::format_instruction, error::EvaluateError, heap::{BoundMethod, Class, Closure, Function, Heap, Instance, Object, ObjectId, Upvalue, UpvalueState}, instructions::{Instructions, get_w16, unpack_instruction}, value::{FunctionKind, Value}
};


const MAX_FRAMES: usize = 256;
const STACK_SIZE: usize = 256 * MAX_FRAMES; // 64 frames * 256 registers
const DEBUG_PRINT_INSTRUCTION: bool = false;

pub struct CallFrame {
    pub closure: ObjectId,    // 4 — for upvalue access
    pub function: ObjectId,   // 4 — for chunk access
    pub ip: u32,              // 4 — saved on call, restored on return
    pub base: u32,            // 4 — register base in value stack
    pub call_dst: u8,         // 1 - where to put the return value in the caller
    // pub is_constructor: bool, // 1
    pub args_count: u8,       // 1
                              // total: 20 bytes
}

#[allow(unused)]
pub struct Vm {
    // Call stack — fixed size, no allocation after startup
    frames: Vec<CallFrame>,

    // Value stack — flat array, registers are offsets into this
    stack: Box<[Value; STACK_SIZE]>,

    // Global variables
    globals: Box<[Option<Value>]>,

    // Open upvalues — sorted by stack slot, closed on scope exit
    open_upvalues: Vec<ObjectId>,

    // The heap — owns all objects
    heap: Heap,
}

impl Vm {
    pub fn new(heap: Heap, globals_count: usize) -> Vm {
        Vm {
            heap,
            frames: Vec::with_capacity(MAX_FRAMES),
            stack: Box::new(array::from_fn(|_| Value::null())),
            globals: vec![None; globals_count].into_boxed_slice(),
            open_upvalues: Vec::new(),
        }
    }

    fn capture_upvalue(&mut self, stack_slot: usize) -> ObjectId {
        if let Some(&id) = self.open_upvalues.iter().find(|&&id| {
            matches!(
                self.heap.get_upvalue(id).map(|uv| &uv.state),
                Ok(UpvalueState::Open(s)) if *s == stack_slot as u32
            )
        }) {
            return id;
        }

        let id = self.heap.alloc(Object::Upvalue(Upvalue {
            state: UpvalueState::Open(stack_slot as u32),
        }));
        let pos = self.open_upvalues.partition_point(|&id| {
            matches!(
                self.heap.get_upvalue(id).map(|uv| &uv.state),
                Ok(UpvalueState::Open(s)) if (*s as usize) < stack_slot
            )
        });
        self.open_upvalues.insert(pos, id);
        id
    }

    fn close_upvalues(&mut self, from_slot: usize) {
        for &id in &self.open_upvalues {
            let uv = self.heap.get_upvalue_mut(id).unwrap();
            if let UpvalueState::Open(slot) = uv.state {
                if slot as usize >= from_slot {
                    // Copy value off the stack into the upvalue itself
                    uv.state = UpvalueState::Closed(self.stack[slot as usize]);
                }
            }
        }
        // Remove closed upvalues from the open list
        self.open_upvalues.retain(|&id| {
            matches!(
                self.heap.get_upvalue(id).map(|uv| &uv.state),
                Ok(UpvalueState::Open(_))
            )
        });
    }

    fn object_name_eq(&self, lhs: ObjectId, rhs: ObjectId) -> bool {
        match (self.heap.get_string(lhs), self.heap.get_string(rhs)) {
            (Ok(lhs), Ok(rhs)) => lhs == rhs,
            _ => false,
        }
    }

    fn find_method_in_class(&self, class_id: ObjectId, name_id: ObjectId) -> Option<ObjectId> {
        let class = self.heap.get_class(class_id).ok()?;
        class
            .methods
            .iter()
            .rfind(|(method_name, _)| self.object_name_eq(*method_name, name_id))
            .map(|(_, method)| *method)
    }

    fn find_instance_field(&self, instance_id: ObjectId, name_id: ObjectId) -> Option<Value> {
        let instance = self.heap.get_instance(instance_id).ok()?;
        instance
            .fields
            .iter()
            .rfind(|(field_name, _)| self.object_name_eq(*field_name, name_id))
            .map(|(_, value)| *value)
    }

    fn set_instance_field(&mut self, instance_id: ObjectId, name_id: ObjectId, value: Value) -> Result<(), EvaluateError> {
        let existing_idx = {
            let instance = self.heap.get_instance(instance_id)?;
            instance
                .fields
                .iter()
                .position(|(field_name, _)| self.object_name_eq(*field_name, name_id))
        };

        let instance = self.heap.get_instance_mut(instance_id)?;
        if let Some(idx) = existing_idx {
            instance.fields[idx].1 = value;
        } else {
            instance.fields.push((name_id, value));
        }
        Ok(())
    }

    fn set_class_method(&mut self, class_id: ObjectId, name_id: ObjectId, closure_id: ObjectId) -> Result<(), EvaluateError> {
        let existing_idx = {
            let class = self.heap.get_class(class_id)?;
            class
                .methods
                .iter()
                .position(|(method_name, _)| self.object_name_eq(*method_name, name_id))
        };

        let class = self.heap.get_class_mut(class_id)?;
        if let Some(idx) = existing_idx {
            class.methods[idx].1 = closure_id;
        } else {
            class.methods.push((name_id, closure_id));
        }
        Ok(())
    }

    fn shift_call_args_right(&mut self, args_start: usize, args_count: usize) {
        for i in (0..args_count).rev() {
            self.stack[args_start + i + 1] = self.stack[args_start + i];
        }
    }

    #[allow(unused_mut, unused)]
    pub fn run(&mut self, chunk: Chunk) -> Result<(), EvaluateError> {
        let func_id = self.heap.alloc(Object::Function(Function {
            name: "<script>".to_string(),
            args_count: 0,
            upvalue_count: 0,
            chunk,
            kind: FunctionKind::Function,
        }));

        let closure_id = self.heap.alloc(Object::Closure(Closure {
            function: func_id,
            upvalues: vec![],
        }));

        self.frames.push(CallFrame {
            closure: closure_id,
            function: func_id,
            ip: 0,
            base: 0,
            call_dst: 0,
            // is_constructor: false,
            args_count: 0,
        });

        // Hot state — lives in registers for the duration of the loop
        let mut ip: usize = 0;
        let mut base: usize = 0;
        let mut code: *const u32;
        let mut constants: *const Value;

        macro_rules! load_frame {
            () => {
                let frame = self.frames.last().unwrap();
                let func = self
                    .heap
                    .get_function(frame.function)?;

                load_frame_with!(frame, func);
            };
        }

        macro_rules! load_frame_with {
            ($frame: ident, $func: ident) => {

                ip = $frame.ip as usize;

                base = $frame.base as usize;
                code = $func.chunk.code.as_ptr();
                constants = $func.chunk.constants.as_ptr();
            };
        }

        macro_rules! load_frame_with_func {
            ($func: ident) => {

                let frame = self.frames.last().unwrap();

                load_frame_with!(frame, $func);
            };
        }

        macro_rules! save_frame {
            () => {
                self.frames.last_mut().unwrap().ip = ip as u32;
            };
        }

        macro_rules! fetch {
            () => {{
                let i = unsafe { *code.add(ip) };
                ip += 1;
                i
            }};
        }

        macro_rules! reg {
            ($r:expr) => {
                self.stack[base + $r as usize]
            };
        }

        macro_rules! reg_range {
            ($begin: expr, $end: expr) => {
                &self.stack[base + $begin as usize..base + $end as usize]

            }
        }

        macro_rules! constant {
            ($i:expr) => {
                unsafe { *constants.add($i as usize) }
            };
        }

        macro_rules! global {
            ($r:expr) => {
                self.globals[$r as usize]
            };
        }

        macro_rules! global_ref {
            ($r:expr) => {
                *global!($r).as_mut().ok_or_else(|| EvaluateError::UndefinedVariable)?
            };
        }

        macro_rules! invoke_call {
            ($src:expr, $num_args:expr, $ret:expr) => {{
                let v = reg!($src);
                if v.is_global_function() {
                    let arguments = reg_range!($ret + 1, $ret + $num_args + 1).to_vec();
                    let f = self.heap.get_global_function(v.unwrap_gc())?;
                    let v = (f.call)(&arguments, &mut self.stack[..], &mut self.heap);
                    reg!($ret) = v;
                }
                else if v.is_closure() {
                    let c = self.heap.get_closure(v.unwrap_gc())?;
                    let f = self.heap.get_function(c.function)?;

                    if f.args_count != $num_args {
                        return Err(EvaluateError::InvalidArgCount);
                    }

                    save_frame!();


                    self.frames.push(CallFrame {
                        closure: v.unwrap_gc(),
                        function: c.function,
                        ip: 0,
                        base: (base + $ret  as usize) as u32 + 1,
                        call_dst: $ret,
                        args_count: $num_args
                    });

                    load_frame_with_func!(f);

                }
                else if v.is_bound_method() {
                    let bound = self.heap.get_bound_method(v.as_bound_method()?)?;
                    let closure_id = bound.method;
                    let receiver = bound.receiver;

                    let (function_id, args_count) = {
                        let closure = self.heap.get_closure(closure_id)?;
                        let function = self.heap.get_function(closure.function)?;
                        (closure.function, function.args_count)
                    };

                    if args_count != $num_args {
                        return Err(EvaluateError::InvalidArgCount);
                    }

                    let args_start = base + $ret as usize + 1;
                    self.shift_call_args_right(args_start, $num_args as usize);
                    self.stack[args_start] = receiver;

                    save_frame!();

                    self.frames.push(CallFrame {
                        closure: closure_id,
                        function: function_id,
                        ip: 0,
                        base: (base + $ret as usize) as u32 + 1,
                        call_dst: $ret,
                        args_count: $num_args,
                    });

                    let function = self.heap.get_function(function_id)?;
                    load_frame_with_func!(function);
                }
                else if v.is_class() {
                    let class_id = v.as_class()?;
                    let instance_id = self.heap.alloc(Object::Instance(Instance {
                        class: class_id,
                        fields: vec![],
                    }));
                    reg!($ret) = Value::instance(instance_id);

                    let init_name = self.heap.alloc(Object::String("init".to_string()));
                    if let Some(method_id) = self.find_method_in_class(class_id, init_name) {
                        let (function_id, args_count) = {
                            let closure = self.heap.get_closure(method_id)?;
                            let function = self.heap.get_function(closure.function)?;
                            (closure.function, function.args_count)
                        };

                        if args_count != $num_args {
                            return Err(EvaluateError::InvalidArgCount);
                        }

                        let args_start = base + $ret as usize + 1;
                        self.shift_call_args_right(args_start, $num_args as usize);
                        self.stack[args_start] = Value::instance(instance_id);

                        save_frame!();

                        self.frames.push(CallFrame {
                            closure: method_id,
                            function: function_id,
                            ip: 0,
                            base: (base + $ret as usize) as u32 + 1,
                            call_dst: $ret,
                            args_count: $num_args,
                        });

                        let function = self.heap.get_function(function_id)?;
                        load_frame_with_func!(function);
                    } else if $num_args != 0 {
                        return Err(EvaluateError::InvalidArgCount);
                    }
                }
                else {
                    return Err(EvaluateError::InvalidValueType(v.as_debug_type()));
                }
            }};
        }

        load_frame!();
        loop {
            let instruction = fetch!();
            if DEBUG_PRINT_INSTRUCTION {
                eprintln!("{}", format_instruction(instruction))
            }
            match unpack_instruction(instruction) {
                // Loads
                (Instructions::LoadConst, ..) => {
                    let (_, dst, bx) = get_w16(instruction);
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

                // Move
                (Instructions::Move, dst, src, _) => reg!(dst) = reg!(src),

                // Arithmetic
                (Instructions::Neg, dst, src, _) => {
                    reg!(dst) = Value::number(-reg!(src).as_number()?)
                }

                (Instructions::Not, dst, src, _) => reg!(dst) = Value::bool(reg!(src).is_falsy()),

                (Instructions::Add, dst, lhs, rhs) => {
                    let lhs = reg!(lhs);
                    let rhs = reg!(rhs);
                    if lhs.is_number() && rhs.is_number() {
                        reg!(dst) =
                            Value::number(lhs.as_number_unchecked() + rhs.as_number_unchecked())
                    } else if lhs.is_string() && rhs.is_string() {
                        let lhs = self.heap.get_string(lhs.unwrap_gc())?;
                        let rhs = self.heap.get_string(rhs.unwrap_gc())?;

                        let s = self.heap.alloc(Object::String(format!("{}{}", lhs, rhs)));
                        reg!(dst) = Value::string(s);
                    } else {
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

                (Instructions::AddI8, dst, src, imm) => {
                    let imm = u8::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(src).as_number()? + imm)
                }
                (Instructions::SubI8, dst, src, imm) => {
                    let imm = u8::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(src).as_number()? - imm)
                }
                (Instructions::MulI8, dst, src, imm) => {
                    let imm = u8::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(src).as_number()? * imm)
                }
                (Instructions::DivI8, dst, src, imm) => {
                    let imm = u8::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(src).as_number()? / imm)
                }

                (Instructions::AddI16Assign, ..) => {
                    let (_, dst, imm) = get_w16(instruction);
                    let imm = u16::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(dst).as_number()? + imm)
                }
                (Instructions::SubI16Assign, ..) => {
                    let (_, dst, imm) = get_w16(instruction);
                    let imm = u16::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(dst).as_number()? - imm)
                }
                (Instructions::MulI16Assign, ..) => {
                    let (_, dst, imm) = get_w16(instruction);
                    let imm = u16::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(dst).as_number()? * imm)
                }
                (Instructions::DivI16Assign, ..) => {
                    let (_, dst, imm) = get_w16(instruction);
                    let imm = u16::cast_signed(imm) as f64;
                    reg!(dst) = Value::number(reg!(dst).as_number()? / imm)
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

                // Jumps

                (Instructions::JumpIfTrue, ..) => {
                    let (_, r, a) = get_w16(instruction);
                    if !(reg!(r).is_falsy()) {
                        let offset = (u16::cast_signed(a));
                        ip = ip.wrapping_add_signed(offset as isize);
                    }
                }

                (Instructions::JumpIfFalse, ..) => {
                    let (_, r, a) = get_w16(instruction);
                    if reg!(r).is_falsy() {
                        let offset = (u16::cast_signed(a));
                        ip =  ip.wrapping_add_signed(offset as isize);
                    }
                }
                (Instructions::Jump, ..) => {
                    let (_, _, a) = get_w16(instruction);
                    let offset = (u16::cast_signed(a));
                    ip = ip.wrapping_add_signed(offset as isize);

                }

                // Global

                (Instructions::DefGlobal, ..) => {
                    let (_, r, global_index) = get_w16(instruction);
                    global!(global_index) = Some(reg!(r))
                },

                (Instructions::SetGlobal, ..) => {
                    let (_, r, global_index) = get_w16(instruction);
                    global_ref!(global_index) = reg!(r)}
                ,

                (Instructions::GetGlobal, ..) => {
                    let (_, dist, global) = get_w16(instruction);
                    reg!(dist) = global_ref!(global)
                }

                // Class / instance

                (Instructions::Class, ..) => {
                    let (_, dst, name_idx) = get_w16(instruction);
                    let name_value = constant!(name_idx);
                    let name = name_value.fetch_string(&self.heap)?.to_string();
                    let class_id = self.heap.alloc(Object::Class(Class {
                        name,
                        methods: vec![],
                        parent: None,
                    }));
                    reg!(dst) = Value::class(class_id);
                }

                (Instructions::GetField, dst, object_reg, name_reg) => {
                    let object = reg!(object_reg);
                    let name_id = reg!(name_reg).as_string()?;

                    if object.is_instance() {
                        let instance_id = object.as_instance()?;
                        if let Some(field) = self.find_instance_field(instance_id, name_id) {
                            reg!(dst) = field;
                        } else {
                            let class_id = self.heap.get_instance(instance_id)?.class;
                            if let Some(method) = self.find_method_in_class(class_id, name_id) {
                                let bound_id = self.heap.alloc(Object::BoundMethod(BoundMethod {
                                    receiver: object,
                                    method,
                                }));
                                reg!(dst) = Value::bound_method(bound_id);
                            } else {
                                return Err(EvaluateError::UndefinedVariable);
                            }
                        }
                    } else {
                        return Err(EvaluateError::InvalidValueType(object.as_debug_type()));
                    }
                }

                (Instructions::SetField, object_reg, name_reg, value_reg) => {
                    let object = reg!(object_reg);
                    if !object.is_instance() {
                        return Err(EvaluateError::InvalidValueType(object.as_debug_type()));
                    }

                    let instance_id = object.as_instance()?;
                    let name_id = reg!(name_reg).as_string()?;
                    let value = reg!(value_reg);
                    self.set_instance_field(instance_id, name_id, value)?;
                }

                (Instructions::DefMethod, class_reg, method_reg, name_reg) => {
                    let class_id = reg!(class_reg).as_class()?;
                    let method_id = reg!(method_reg).as_closure()?;
                    let name_id = reg!(name_reg).as_string()?;
                    self.set_class_method(class_id, name_id, method_id)?;
                }

                (Instructions::Inherit, subclass_reg, superclass_reg, _) => {
                    let subclass_id = reg!(subclass_reg).as_class()?;
                    let superclass_id = reg!(superclass_reg).as_class()?;

                    let inherited_methods = self.heap.get_class(superclass_id)?.methods.clone();
                    let subclass = self.heap.get_class_mut(subclass_id)?;
                    subclass.parent = Some(superclass_id);
                    subclass.methods.extend(inherited_methods);
                }

                (Instructions::GetSuper, dst, super_reg, name_reg) => {
                    let super_class_id = reg!(super_reg).as_class()?;
                    let name_id = reg!(name_reg).as_string()?;

                    if let Some(method) = self.find_method_in_class(super_class_id, name_id) {
                        let receiver = self.stack[base];
                        let bound_id = self.heap.alloc(Object::BoundMethod(BoundMethod {
                            receiver,
                            method,
                        }));
                        reg!(dst) = Value::bound_method(bound_id);
                    } else {
                        return Err(EvaluateError::UndefinedVariable);
                    }
                }


                // Upvalues

                (Instructions::Closure, _, _, _) => {
                    let (_, dst, idx) = get_w16(instruction);
                    let func_id = constant!(idx).as_function()?;
                    let func = self.heap.get_function(func_id)?;
                    let upvalues_count = func.upvalue_count as usize;
                    let mut upvalues = Vec::with_capacity(upvalues_count);
                    for _ in 0..upvalues_count {
                        let instruction = fetch!();
                        let (_, local, index, _) = unpack_instruction(instruction);
                        let is_local = local != 0;

                        let upvalue_id = if is_local {
                            self.capture_upvalue((base + index as usize))
                        }
                        else {
                            let frame_closure = self.heap.get_closure(self.frames.last().unwrap().closure)?;
                            frame_closure.upvalues[index as usize]
                        };

                        upvalues.push(upvalue_id)
                    }

                    let closure_id = self.heap.alloc(Object::Closure(Closure {
                        function: func_id,
                        upvalues,
                    }));
                    reg!(dst) = Value::closure(closure_id);
                }

                (Instructions::CloseUpvalue, src, _, _) => {
                    let slot = base + src as usize;
                    self.close_upvalues(slot);
                }
                (Instructions::GetUpvalue, dst, src, _) => {
                    let frame_closure = self.heap.get_closure(self.frames.last().unwrap().closure)?;
                    let uv_id = frame_closure.upvalues[src as usize];
                    let uv = self.heap.get_upvalue(uv_id)?;
                    reg!(dst) = match uv.state {
                        UpvalueState::Open(slot)  => {
                            self.stack[slot as usize]
                        }
                        UpvalueState::Closed(val) => val,
                    };
                }

                (Instructions::SetUpvalue, dst, src, _) => {
                    let frame_closure = self.heap.get_closure(self.frames.last().unwrap().closure)?;
                    let uv_id = frame_closure.upvalues[dst as usize];
                    let uv = self.heap.get_upvalue_mut(uv_id)?;
                    match &mut uv.state {
                        UpvalueState::Open(slot)   => self.stack[*slot as usize] = reg!(src),
                        UpvalueState::Closed(val)  => *val = reg!(src),
                    };
                }

                // Call

                (Instructions::Call, src, num_args, ret) => {
                    invoke_call!(src, num_args, ret);
                }

                (Instructions::CallGlobal, global_idx, num_args, ret) => {
                    let callee = global_ref!(global_idx);
                    reg!(ret) = callee;
                    invoke_call!(ret, num_args, ret);
                }

                (Instructions::CallMethod, src, name_reg, num_args) => {
                    let receiver = reg!(src);
                    let name_id = reg!(name_reg).as_string()?;

                    if !receiver.is_instance() {
                        return Err(EvaluateError::InvalidValueType(receiver.as_debug_type()));
                    }

                    let instance_id = receiver.as_instance()?;
                    if let Some(field_value) = self.find_instance_field(instance_id, name_id) {
                        reg!(src) = field_value;
                        invoke_call!(src, num_args, src);
                    } else {
                        let class_id = self.heap.get_instance(instance_id)?.class;
                        if let Some(method_id) = self.find_method_in_class(class_id, name_id) {
                            let (function_id, args_count) = {
                                let closure = self.heap.get_closure(method_id)?;
                                let function = self.heap.get_function(closure.function)?;
                                (closure.function, function.args_count)
                            };

                            if args_count != num_args {
                                return Err(EvaluateError::InvalidArgCount);
                            }

                            let args_start = base + src as usize + 1;
                            self.shift_call_args_right(args_start, num_args as usize);
                            self.stack[args_start] = receiver;

                            save_frame!();

                            self.frames.push(CallFrame {
                                closure: method_id,
                                function: function_id,
                                ip: 0,
                                base: (base + src as usize) as u32 + 1,
                                call_dst: src,
                                args_count: num_args,
                            });

                            let function = self.heap.get_function(function_id)?;
                            load_frame_with_func!(function);
                        } else {
                            return Err(EvaluateError::UndefinedVariable);
                        }
                    }
                }

                (Instructions::Return, src, _, _) => {
                    let result = reg!(src);
                    let dst = self.frames.last().unwrap().call_dst;
                    self.frames.pop();

                    if self.frames.is_empty() {
                        return Ok(());
                    }

                    load_frame!();

                    reg!(dst) = result;
                }

                (Instructions::ReturnNil, ..) => {
                    let dst = self.frames.last().unwrap().call_dst;
                    self.frames.pop();
                    if self.frames.is_empty() {
                        return Ok(());
                    }
                    load_frame!();
                    reg!(dst) = Value::null();

                }

                // Misc
                (Instructions::Print, a, _, _) => {
                    println!("{}", reg!(a).to_string(&mut self.heap))
                }

                a => {
                    dbg!(a);
                    unreachable!()
                }
            }
        }
    }
}
