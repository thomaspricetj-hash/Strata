use syn::{File, ItemMod, ItemFn};
use std::collections::HashMap;

pub struct LoweringContext {
    pub source_map: HashMap<String, (usize, usize)>,
}

impl LoweringContext {
    pub fn new() -> Self {
        Self { source_map: HashMap::new() }
    }

    pub fn lower_to_syn(rust_code: &str) -> Result<File, syn::Error> {
        syn::parse_file(rust_code)
    }

    pub fn validate_ast(file: &File) -> Result<(), String> {
        // Walk AST and validate Strata-specific invariants
        for item in &file.items {
            if let syn::Item::Mod(m) = item {
                // Check module name
                if m.ident.to_string().is_empty() {
                    return Err("Empty module name".to_string());
                }
            }
        }
        Ok(())
    }
}
