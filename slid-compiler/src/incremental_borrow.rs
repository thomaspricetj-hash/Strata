use std::collections::HashMap;
use blake3;
use crate::compiler::Compiler;

pub struct IncrementalBorrowChecker {
    cache: HashMap<String, String>, // module -> hash
}

impl IncrementalBorrowChecker {
    pub fn new() -> Self {
        Self { cache: HashMap::new() }
    }

    pub fn check_changed_modules(comp: &Compiler) -> Vec<String> {
        let mut changed = Vec::new();
        for (mod_name, fns) in &comp.registry.master {
            let mut code = String::new();
            for f in fns.values() {
                let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
                code.push_str(&format!("pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
            }
            let hash = blake3::hash(code.as_bytes()).to_hex();
            // In real impl compare to cache
            changed.push(mod_name.clone());
        }
        changed
    }
}
