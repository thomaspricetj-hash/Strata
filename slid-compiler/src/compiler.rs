use crate::ast::{Module, Function};
use crate::registry::Registry;
use crate::typechecker::TypeChecker;
use crate::index::Index;
use crate::compat::emit_compat_header;
use crate::parse_cache::ParseCache;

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
        out.push_str("// Strata tiered compilation metadata\n");
        out.push_str(&format!("// delta_counts: {:?}\n", self.registry.delta_counts));
        for (mod_name, fns) in &self.registry.master {
            // Determine module tier based on delta frequency
            let change_freq = *self.registry.delta_counts.get(mod_name).unwrap_or(&0);
            let tier = if change_freq > 5 { "hot" } else if change_freq > 0 { "warm" } else { "cold" };
            out.push_str(&format!("// module {} tier={} change_freq={}\n", mod_name, tier, change_freq));
            out.push_str(&format!("pub mod {} {{\n", mod_name));
            for f in fns.values() {
                let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
                // Selective inlining: only for hot windows to avoid code bloat
                if f.hot || f.window_size.map_or(false, |ws| ws <= 4096) {
                    out.push_str(&format!("    #[inline(always)]\n"));
                }
                if let Some(ws) = f.window_size {
                    out.push_str(&format!("    // window size={} slide={}\n", ws, f.window_slide.unwrap_or(0)));
                    // Hot window specialization hint
                    if ws <= 4096 {
                        out.push_str(&format!("    // #[window(hot)]\n"));
                    } else {
                        out.push_str(&format!("    // #[window(cold)]\n"));
                    }
                }
                out.push_str(&format!("    pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
            }
            out.push_str("}\n");
        }
        out
    }
}
