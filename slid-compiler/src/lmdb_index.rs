use sled::{Db, Config};
use blake3;
use std::path::Path;

pub struct LmdbIndex {
    db: Db,
}

impl LmdbIndex {
    pub fn open(path: &Path) -> Self {
        let db = Config::new().path(path).open().unwrap();
        Self { db }
    }

    pub fn put(&self, symbol: &str, loc: &str) {
        let key = blake3::hash(symbol.as_bytes()).as_bytes().to_vec();
        self.db.insert(key, loc.as_bytes()).unwrap();
    }

    pub fn get(&self, symbol: &str) -> Option<String> {
        let key = blake3::hash(symbol.as_bytes()).as_bytes().to_vec();
        self.db.get(key).unwrap().map(|v| String::from_utf8_lossy(&v).to_string())
    }
}
