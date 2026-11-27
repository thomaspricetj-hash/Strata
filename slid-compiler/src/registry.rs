use crate::ast::{Module, Function};
use std::collections::HashMap;

pub struct Registry {
    pub master: HashMap<String, HashMap<String, Function>>,
    pub deltas: Vec<String>,
    pub delta_counts: HashMap<String, usize>,
}

impl Registry {
    pub fn new() -> Self {
        Self { master: HashMap::new(), deltas: Vec::new(), delta_counts: HashMap::new() }
    }
    
    pub fn load_master(&mut self, modules: Vec<Module>) {
        for m in modules {
            if m.kind != "master" { continue; }
            let entry = self.master.entry(m.name).or_insert_with(HashMap::new);
            for f in m.functions {
                entry.insert(f.name.clone(), f);
            }
        }
    }
    
    pub fn apply_delta(&mut self, modules: Vec<Module>) {
        for m in modules {
            if m.kind != "delta" { continue; }
            let name = m.name.clone();
            let entry = self.master.entry(name.clone()).or_insert_with(HashMap::new);
            for f in m.functions {
                entry.insert(f.name.clone(), f);
            }
            self.deltas.push(name.clone());
            *self.delta_counts.entry(name).or_insert(0) += 1;
        }
    }
}
