use std::collections::HashMap;

use crate::parser::Condition;

#[derive(Debug)]
pub struct Store {
    pub data: HashMap<String, String>,
}

impl Store {
    // Constructor
    pub fn new() -> Self {
        Store { data: HashMap::new() }
    }

    // HELPER FN: Gimme/Select
    pub fn get_data(&self, condition: Option<Condition>) -> HashMap<String, String> {
        let mut newmap: HashMap<String, String> = HashMap::new();
        if let Some(c) = condition {
            if c.op == "=" {
                if let Some(v) = self.data.get(&c.field) {
                    newmap.insert(c.field.clone(), v.clone());
                }
            }
        } else {
            newmap = self.data.clone();
        }

        newmap
    }

    // HELPER FN: Shove/Insert
    pub fn insert_data(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    // HELPER FN: Yeet/Delete
    pub fn delete_data(&mut self, condition: Option<Condition>) {
        if let Some(c) = condition {
            if c.op == "=" {
                self.data.remove(&c.field);
            }
        } else {
            self.data.clear();
        }
    }
}
