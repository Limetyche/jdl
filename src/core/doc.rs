use std::collections::HashMap;

use super::Value;

#[derive(Debug, Clone)]
pub struct Doc {
    doc_type: String,
    fields: HashMap<String, Value>,
}

impl Doc {
    pub fn new(doc_type: String) -> Self {
        Self {
            doc_type,
            fields: HashMap::new(),
        }
    }

    pub fn add_field(&mut self, key: String, value: Value) {
        self.fields.insert(key, value);
    }

    pub fn get_doc_type(&self) -> &str {
        &self.doc_type
    }

    pub fn get_fields(&self) -> &HashMap<String, Value> {
        &self.fields
    }
}

