use std::collections::HashMap;

use super::JdlError;
use super::util::{split_key_value, split_outside_string, strip_wrapped_string, unescape_string};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Null,
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

impl Value {
    pub fn parse(raw: &str) -> Result<Self, JdlError> {
        let s = raw.trim();

        if s.starts_with('[') && s.ends_with(']') {
            return Self::parse_array(s);
        }

        if s.starts_with('{') && s.ends_with('}') {
            return Self::parse_object(s);
        }

        Ok(Self::parse_atom(s))
    }

    fn parse_atom(s: &str) -> Self {
        if s.is_empty() {
            return Value::String(String::new());
        }

        if let Some(inner) = strip_wrapped_string(s, '"') {
            return Value::String(unescape_string(inner));
        }

        if let Some(inner) = strip_wrapped_string(s, '\'') {
            return Value::String(unescape_string(inner));
        }

        if s.eq_ignore_ascii_case("true") {
            return Value::Bool(true);
        }

        if s.eq_ignore_ascii_case("false") {
            return Value::Bool(false);
        }

        if s.eq_ignore_ascii_case("null") {
            return Value::Null;
        }

        if let Ok(i) = s.parse::<i64>() {
            return Value::Int(i);
        }

        if let Ok(f) = s.parse::<f64>() {
            return Value::Float(f);
        }

        Value::String(s.to_string())
    }

    fn parse_array(s: &str) -> Result<Self, JdlError> {
        let inner = s
            .trim()
            .strip_prefix('[')
            .and_then(|x| x.strip_suffix(']'))
            .unwrap()
            .trim();

        if inner.is_empty() {
            return Ok(Value::Array(Vec::new()));
        }

        let mut values = Vec::new();

        for item in split_outside_string(inner, '@') {
            let item = item.trim();

            if item.is_empty() {
                return Err(JdlError::Parse("empty array element".to_string()));
            }

            values.push(Value::parse(item)?);
        }

        Ok(Value::Array(values))
    }

    fn parse_object(s: &str) -> Result<Self, JdlError> {
        let inner = s
            .trim()
            .strip_prefix('{')
            .and_then(|x| x.strip_suffix('}'))
            .unwrap()
            .trim();

        let mut map = HashMap::new();

        if inner.is_empty() {
            return Ok(Value::Object(map));
        }

        for pair in split_outside_string(inner, '@') {
            let pair = pair.trim();

            if pair.is_empty() {
                continue;
            }

            let Some((key, value)) = split_key_value(pair) else {
                return Err(JdlError::Parse(format!(
                    "malformed object field: `{}`",
                    pair
                )));
            };

            let key = key.trim();

            if key.is_empty() {
                return Err(JdlError::Parse("empty object key".to_string()));
            }

            map.insert(key.to_string(), Value::parse(value.trim())?);
        }

        Ok(Value::Object(map))
    }
}