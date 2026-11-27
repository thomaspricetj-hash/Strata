use crate::ast::{Module, Function};
use crate::registry::Registry;
use crate::typechecker::TypeChecker;
use crate::index::Index;
use crate::compat::emit_compat_header;

pub struct Compiler {
    pub registry: Registry,
    pub index: Option<Index>,
}

impl Compiler {
    pub fn new() -> Self {
        Self { registry: Registry::new(), index: None }
    }
    
    pub fn compile_modules(&mut self, modules: Vec<Module>) {
        for m in modules {
            if m.kind == "master" {
                self.registry.load_master(vec![m]);
            } else {
                self.registry.apply_delta(vec![m]);
            }
        }
        // type check
        TypeChecker::check(&self.registry).expect("type check failed");
        self.index = Some(Index::build(&self.registry));
    }
    
    pub fn emit_rust(&self) -> String {
        let mut out = emit_compat_header();
        for (mod_name, fns) in &self.registry.master {
            out.push_str(&format!("pub mod {} {{\n", mod_name));
            for f in fns.values() {
                let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
                out.push_str(&format!("    pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
            }
            out.push_str("}\n");
        }
        out
    }
}
