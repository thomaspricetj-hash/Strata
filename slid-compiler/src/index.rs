use crate::registry::Registry;
use std::collections::HashMap;

pub struct Index {
    pub sym_to_loc: HashMap<String, Vec<String>>,
}

impl Index {
    pub fn build(reg: &Registry) -> Self {
        let mut map = HashMap::new();
        for (mod_name, fns) in &reg.master {
            for fn_name in fns.keys() {
                let key = fn_name.clone();
                let loc = format!("{}::{}", mod_name, fn_name);
                map.entry(key).or_insert_with(Vec::new).push(loc);
            }
        }
        Self { sym_to_loc: map }
    }
    
    pub fn find(&self, symbol: &str) -> Option<&Vec<String>> {
        self.sym_to_loc.get(symbol)
    }
}
