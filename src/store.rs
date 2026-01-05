use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

//In-Memory Store
#[derive(Serialize, Deserialize)]
pub struct Store {
    data: BTreeMap<String, String>,
}

impl Store {
    pub fn new() -> Self {
        Store {
            data: BTreeMap::new(),
        }
    }

    pub fn put(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }
}
