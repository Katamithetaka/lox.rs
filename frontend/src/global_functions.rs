use common::{heap::{GlobalFunction, Object}, instructions::Instructions, value::Value};
use compiler::{compiler::Compiler};

macro_rules! global_mod {
    ($mod: ident) => {
        GlobalFunction {
            name: $mod::NAME,
            args_count: $mod::NUM_ARGUMENTS,
            call: $mod::execute,
        }
    };
}

macro_rules! global_mods {
    ( $( $mod:ident ),* ) => {
        {
            let mut v = Vec::new();
            $(
                v.push(global_mod!($mod));
            )*
            v
        }
    };
}

pub mod clock;

pub fn register_global_functions(compiler: &mut Compiler) {

    let functions = global_mods!(clock);

    for func in functions {
        let name = func.name;
        let object_id = compiler.heap().alloc(Object::GlobalFunction(func));
        let global = compiler.global_table().predeclare(name);
        let r = compiler.load_value(Value::global_fn(object_id), 0);
        compiler.emit_w16(Instructions::DefGlobal, r, global, 0);

    }
}
