
use std::{ fmt::{Debug}};

use crate::{ValueDebugType, error::EvaluateError, heap::{Class, Closure, Function, GlobalFunction, Heap, Instance, LoxString, Object, ObjectId, Upvalue}};





/// Represents a value in the interpreter, which can be one of several types.
#[derive(Copy, Clone, PartialEq)]
pub struct Value(u64);





const QNAN: u64     = 0x7FFC_0000_0000_0000;
const SIGN_BIT: u64 = 0x8000_0000_0000_0000;

// Non-GC types: QNAN set, sign bit clear, low bits used as tag
const TAG_NULL:    u64 = QNAN | 1;
const TAG_FALSE:   u64 = QNAN | 2;
const TAG_TRUE:    u64 = QNAN | 3;

// GC types: QNAN set, sign bit ALSO set, low 3 bits = type tag
const TAG_STRING:      u64 = SIGN_BIT | QNAN | 0;
const TAG_CLOSURE:     u64 = SIGN_BIT | QNAN | 1;
const TAG_FUNCTION:    u64 = SIGN_BIT | QNAN | 2;
const TAG_GLOBAL_FN:   u64 = SIGN_BIT | QNAN | 3;
const TAG_CLASS:       u64 = SIGN_BIT | QNAN | 4;
const TAG_INSTANCE:    u64 = SIGN_BIT | QNAN | 5;
const TAG_CELL:        u64 = SIGN_BIT | QNAN | 6;
const TAG_BOUND_METHOD:u64 = SIGN_BIT | QNAN | 7;
const IDX_SHIFT: u64 = 3;

impl Value {
    #[inline(always)]
    pub fn number(n: f64) -> Self {
        Value(n.to_bits())
    }

    #[inline(always)]
    pub fn is_number(self) -> bool {

        (self.0 & QNAN) != QNAN
    }

    #[inline(always)]
    pub fn as_number_unchecked(self) -> f64 {
        f64::from_bits(self.0)
    }

    pub fn invalid_value_type(self) -> EvaluateError {
        return EvaluateError::InvalidValueType(self.as_debug_type())
    }

    pub fn as_number(self) -> Result<f64, EvaluateError> {
        self.is_number().then(|| self.as_number_unchecked()).ok_or_else(|| self.invalid_value_type())
    }



    #[inline(always)]
    pub fn null() -> Self { Value(TAG_NULL) }

    #[inline(always)]
    pub fn bool(b: bool) -> Self {
        if b { Value(TAG_TRUE) } else { Value(TAG_FALSE) }
    }

    #[inline(always)]
    pub fn is_bool(self) -> bool {
        self.0 == TAG_TRUE || self.0 == TAG_FALSE
    }

    #[inline(always)]
    pub fn as_bool_unchecked(self) -> bool {
        self.0 == TAG_TRUE
    }

    pub fn as_bool(self) -> Result<bool, EvaluateError> {
        self.is_bool().then(|| self.as_bool_unchecked()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline(always)]
    pub fn is_null(self) -> bool { self.0 == TAG_NULL }

    #[inline(always)]
    fn object_id(tag: u64, gc: ObjectId) -> Self {
        Value(tag | ((gc.0 as u64) << IDX_SHIFT))
    }

    #[inline(always)]
    fn as_object_id(self) -> ObjectId {
        ObjectId(((self.0 >> IDX_SHIFT) & 0xFFFF_FFFF) as u32)
    }


    #[inline(always)]
    pub fn string(gc: ObjectId) -> Self   { Self::object_id(TAG_STRING, gc) }

    #[inline(always)]
    pub fn closure(gc: ObjectId) -> Self  { Self::object_id(TAG_CLOSURE, gc) }

    #[inline(always)]
    pub fn function(gc: ObjectId) -> Self { Self::object_id(TAG_FUNCTION, gc) }

    #[inline(always)]
    pub fn global_fn(gc: ObjectId) -> Self { Self::object_id(TAG_GLOBAL_FN, gc) }

    #[inline(always)]
    pub fn class(gc: ObjectId) -> Self    { Self::object_id(TAG_CLASS, gc) }

    #[inline(always)]
    pub fn instance(gc: ObjectId) -> Self { Self::object_id(TAG_INSTANCE, gc) }

    #[inline(always)]
    pub fn cell(gc: ObjectId) -> Self     { Self::object_id(TAG_CELL, gc) }

    #[inline(always)]
    pub fn bound_method(gc: ObjectId) -> Self { Self::object_id(TAG_BOUND_METHOD, gc) }

    #[inline(always)]
    pub fn tag(self) -> u64 {
        self.0 & (SIGN_BIT | QNAN | 0x7)
    }

    #[inline(always)]
    pub fn is_string(self) -> bool   { self.tag() == TAG_STRING }

    #[inline]
    pub fn as_string(self) -> Result<ObjectId, EvaluateError> {
        self.is_string().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_string<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f LoxString, EvaluateError> where 'h: 'f {
        let obj_id = self.as_string()?;
        match heap.get(obj_id) {
            Object::String(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_closure(self) -> bool  { self.tag() == TAG_CLOSURE }

    #[inline]
    pub fn as_closure(self) -> Result<ObjectId, EvaluateError> {
        self.is_closure().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_closure<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f Closure, EvaluateError> where 'h: 'f {
        let obj_id = self.as_closure()?;
        match heap.get(obj_id) {
            Object::Closure(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_function(self) -> bool { self.tag() == TAG_FUNCTION }

    #[inline]
    pub fn as_function(self) -> Result<ObjectId, EvaluateError> {
        self.is_function().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_function<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f Function, EvaluateError> where 'h: 'f {
        let obj_id = self.as_function()?;
        match heap.get(obj_id) {
            Object::Function(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_global_function(self) -> bool { self.tag() == TAG_GLOBAL_FN }

    #[inline]
    pub fn as_global_function(self) -> Result<ObjectId, EvaluateError> {
        self.is_global_function().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_global_function<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f GlobalFunction, EvaluateError> where 'h: 'f {
        let obj_id = self.as_global_function()?;
        match heap.get(obj_id) {
            Object::GlobalFunction(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_class(self) -> bool    { self.tag() == TAG_CLASS }

    #[inline]
    pub fn as_class(self) -> Result<ObjectId, EvaluateError> {
        self.is_class().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_class<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f Class, EvaluateError> where 'h: 'f {
        let obj_id = self.as_class()?;
        match heap.get(obj_id) {
            Object::Class(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_instance(self) -> bool { self.tag() == TAG_INSTANCE }

    #[inline]
    pub fn as_instance(self) -> Result<ObjectId, EvaluateError> {
        self.is_instance().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_instance<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f Instance, EvaluateError> where 'h: 'f {
        let obj_id = self.as_instance()?;
        match heap.get(obj_id) {
            Object::Instance(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_cell(self) -> bool     { self.tag() == TAG_CELL }

    #[inline]
    pub fn as_cell(self) -> Result<ObjectId, EvaluateError> {
        self.is_cell().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    #[inline]
    pub fn fetch_upvalue<'h, 'f>(&self, heap: &'h Heap) -> Result<&'f Upvalue, EvaluateError> where 'h: 'f {
        let obj_id = self.as_cell()?;
        match heap.get(obj_id) {
            Object::Upvalue(s) => Ok(s),
            _ => Err(self.invalid_value_type())
        }
    }

    #[inline(always)]
    pub fn is_bound_method(self) -> bool { self.tag() == TAG_BOUND_METHOD }

    #[inline]
    pub fn as_bound_method(self) -> Result<ObjectId, EvaluateError> {
        self.is_bound_method().then(|| self.as_object_id()).ok_or_else(|| self.invalid_value_type())
    }

    pub fn unwrap_gc(self) -> ObjectId { self.as_object_id() }

    pub fn as_debug_type(self) -> ValueDebugType {
        if self.is_number() {
            return ValueDebugType::Number(self.as_number_unchecked());
        };

        if self.is_null() {
            return ValueDebugType::Null;
        };

        if self.is_bool() {
            return match self.as_bool_unchecked() {
                true => ValueDebugType::True,
                false => ValueDebugType::False,
            }
        };


        let gc = self.as_object_id();
        match self.tag() {
            _ if self.is_string() => ValueDebugType::String(gc.0),
            _ if self.is_closure() => ValueDebugType::Closure(gc.0),
            _ if self.is_function() => ValueDebugType::Function(gc.0),
            _ if self.is_class() => ValueDebugType::Class(gc.0),
            _ if self.is_instance() => ValueDebugType::Instance(gc.0),
            _ if self.is_bound_method() => ValueDebugType::BoundMethod(gc.0),
            _ if self.is_cell() => ValueDebugType::Cell(gc.0),
            _ if self.is_global_function() => ValueDebugType::GlobalFn(gc.0),

            _ => unreachable!()
        }
    }

    pub fn is_falsy(self) -> bool {
        if self.is_null() {
            return true;
        }
        if self.is_bool() {
            return !self.as_bool_unchecked()
        }
        return false;
    }

    pub fn to_string(self, heap: &mut Heap) -> String {
        if self.is_number() {
            self.as_number_unchecked().to_string()
        }
        else if self.is_bool() {
            self.as_bool_unchecked().to_string()
        }
        else if self.is_null() {
            return "nil".to_string()
        }
        else {
            match heap.get(self.as_object_id()) {
                Object::String(s) => s.to_string(),
                Object::Function(n) => format!("<fn {}>", n.name),
                Object::Closure(closure) => format!("<fn {}>", heap.get_function(closure.function).unwrap().name),
                Object::Class(class) => class.name.clone(),
                Object::Instance(instance) => {
                    let class_name = heap
                        .get_class(instance.class)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|_| "<instance>".to_string());
                    format!("{} instance", class_name)
                }
                Object::BoundMethod(bound) => {
                    let method_name = heap
                        .get_closure(bound.method)
                        .and_then(|c| heap.get_function(c.function))
                        .map(|f| f.name.clone())
                        .unwrap_or_else(|_| "<method>".to_string());
                    format!("<fn {}>", method_name)
                }
                Object::Upvalue(_) => "<upvalue>".to_string(),
                Object::GlobalFunction(global_fn) => format!("<native fn {}>", global_fn.name),
            }
        }
    }

    pub fn equals(self, rhs: Value, heap: &Heap) -> bool {
        if self.0 == rhs.0 {
            true
        }
        else {
            if self.is_string() && rhs.is_string() {
                let lhs = heap.get_string(self.unwrap_gc()).unwrap();
                let rhs = heap.get_string(rhs.unwrap_gc()).unwrap();
                return lhs == rhs;
            }
            else {
                false
            }
        }
    }
}

impl Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Value").field(&self.as_debug_type()).finish()
    }
}

// impl Display for Value {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             Value::Number(s) => write!(f, "{}", s),
//             Value::String(s) => write!(f, "{}", s),
//             Value::Null => f.write_str("nil"),
//             Value::Boolean(s) => write!(f, "{}", s),
//             Value::Function(s) => write!(f, "{}", s),
//             Value::GlobalFunction(s) => write!(f, "{}", s),
//             Value::Cell(s) => write!(f, "{}", s.borrow()),
//             Value::Closure(closure) => {
//                 match closure {
//                     Callable::LoxFunction(closure) => write!(f, "{}", closure.function.borrow()),
//                     Callable::BindedLoxFunction(_, closure) => write!(f, "{}", closure.function.borrow()),
//                 }
//             },
//             Value::Class(class) => write!(f, "{}", class),
//             Value::Instance(class) => write!(f, "{}", class),

//         }
//     }
// }

impl Default for Value {
    fn default() -> Self {
        Value::null()
    }
}


#[derive(Debug, Clone, Copy)]
pub enum FunctionKind {
    Function, Method {
        is_derived: bool
    }
}
