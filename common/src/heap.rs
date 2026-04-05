use crate::{chunk::Chunk, error::EvaluateError, value::{FunctionKind, Value}};

#[derive(Debug, Clone, Copy)]
pub struct ObjectId(pub u32);


pub type LoxString = String;

pub struct Function {
    pub name: String,
    pub args_count: u8,
    pub upvalue_count: u8,
    pub chunk: Chunk,
    pub kind: FunctionKind,
}
pub struct Closure {
    pub function: ObjectId,
    pub upvalues: Vec<ObjectId>
}

pub type Class = ();
pub type Instance = ();
pub type BoundMethod = ();

pub enum UpvalueState {
    Open(u32),
    Closed(Value)
}

pub struct Upvalue {
    pub state: UpvalueState
}
pub struct GlobalFunction {
    pub name: &'static str,
    pub args_count: u8,
    pub call: fn(arguments: &[Value], stack: &mut [Value], heap: &mut Heap) -> Value
}

pub enum Object {
    String(LoxString),
    Function(Function),
    Closure(Closure),
    Class(Class),
    Instance(Instance),
    BoundMethod(BoundMethod),
    Upvalue(Upvalue),
    GlobalFunction(GlobalFunction),
}

pub struct Heap {
    objects: Vec<Object>,
    marks: Vec<bool>,
}

impl Heap {
    pub fn new() -> Heap {
        Heap {
            objects: vec![],
            marks: vec![],
        }
    }
    pub fn alloc(&mut self, obj: Object) -> ObjectId {
        let id = ObjectId(self.objects.len() as u32);
        self.objects.push(obj);
        self.marks.push(false);
        id
    }

    #[inline]
    pub fn get(&self, id: ObjectId) -> &Object {
        unsafe { self.objects.get_unchecked(id.0 as usize) }
    }

    #[inline]
    pub fn get_string(&self, id: ObjectId) -> Result<&LoxString, EvaluateError> {
        match self.get(id) {
            Object::String(s) => Some(s),
            _ => None
        }.ok_or_else(|| EvaluateError::InvalidHeapType)
    }

    #[inline]
    pub fn get_function(&self, id: ObjectId) -> Result<&Function, EvaluateError> {
        match self.get(id) {
            Object::Function(s) => Some(s),
            _ => None
        }.ok_or_else(|| EvaluateError::InvalidHeapType)
    }


    #[inline]
    pub fn get_closure(&self, id: ObjectId) -> Result<&Closure, EvaluateError> {
        match self.get(id) {
            Object::Closure(s) => Some(s),
            _ => None
        }.ok_or_else(|| EvaluateError::InvalidHeapType)
    }

    #[inline]
    pub fn get_global_function(&self, id: ObjectId) -> Result<&GlobalFunction, EvaluateError> {
        match self.get(id) {
            Object::GlobalFunction(s) => Some(s),
            _ => None
        }.ok_or_else(|| EvaluateError::InvalidHeapType)
    }

    #[inline]
    pub fn get_upvalue(&self, id: ObjectId) -> Result<&Upvalue, EvaluateError> {
        match self.get(id) {
            Object::Upvalue(s) => Some(s),
            _ => None
        }
        .ok_or_else(|| EvaluateError::InvalidHeapType)
    }


    #[inline]
    pub fn get_upvalue_mut(&mut self, id: ObjectId) -> Result<&mut Upvalue, EvaluateError> {
        match self.get_mut(id) {
            Object::Upvalue(s) => Some(s),
            _ => None
        }
        .ok_or_else(|| EvaluateError::InvalidHeapType)
    }

    #[inline]
    pub fn get_mut(&mut self, id: ObjectId) -> &mut Object {
        unsafe { self.objects.get_unchecked_mut(id.0 as usize) }
    }
}
