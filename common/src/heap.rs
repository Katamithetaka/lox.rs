use crate::error::EvaluateError;

pub struct ObjectId(pub u32);


pub type LoxString = String;
pub type Function = ();
pub type Closure = ();
pub type Class = ();
pub type Instance = ();
pub type BoundMethod = ();
pub type Upvalue = ();
pub type GlobalFunction = ();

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
    pub fn get_mut(&mut self, id: ObjectId) -> &mut Object {
        unsafe { self.objects.get_unchecked_mut(id.0 as usize) }
    }
}
