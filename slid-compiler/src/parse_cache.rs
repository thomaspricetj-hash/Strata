use blake3;
use sled::Db;
use std::path::Path;
use crate::ast::Module;
use serde_json;

pub struct ParseCache {
    db: Db,
}

impl ParseCache {
    pub fn open(path: &Path) -> Self {
        let db = sled::Config::new().path(path).open().unwrap();
        Self { db }
    }

    pub fn get(&self, src: &str) -> Option<Vec<Module>> {
        let key = blake3::hash(src.as_bytes()).as_bytes().to_vec();
        if let Ok(Some(val)) = self.db.get(key) {
            let modules: Vec<Module> = serde_json::from_slice(&val).ok()?;
            Some(modules)
        } else {
            None
        }
    }

    pub fn put(&self, src: &str, modules: &Vec<Module>) {
        let key = blake3::hash(src.as_bytes()).as_bytes().to_vec();
        if let Ok(bytes) = serde_json::to_vec(modules) {
            let _ = self.db.insert(key, bytes);
        }
    }
}
