use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;

use super::Doc;
use super::JdlError;
use super::Value;

use super::util::{is_doc_start, parse_doc_type, split_key_value, strip_inline_comment};

pub struct Parser {
    docs: HashMap<String, Vec<Doc>>,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            docs: HashMap::new(),
        }
    }

    fn parse_object_block(
        &self,
        lines: &[String],
        start_idx: usize,
        line_no: usize,
    ) -> Result<(Value, usize), JdlError> {
        let mut fields = HashMap::new();
        let mut idx = start_idx;

        while idx < lines.len() {
            let raw_line = &lines[idx];
            let line = strip_inline_comment(raw_line.trim());

            if line.is_empty() {
                idx += 1;
                continue;
            }

            if line == "}" {
                return Ok((Value::Object(fields), idx + 1));
            }

            let Some((key, value)) = split_key_value(line) else {
                return Err(JdlError::Line {
                    line: line_no + idx - start_idx,
                    message: format!("malformed object field: `{}`", line),
                });
            };

            let key = key.trim();
            let value = value.trim();

            if key.is_empty() {
                return Err(JdlError::Line {
                    line: line_no + idx - start_idx,
                    message: "empty object key".to_string(),
                });
            }

            if value.is_empty() {
                return Err(JdlError::Line {
                    line: line_no + idx - start_idx,
                    message: format!("empty value for key `{}`", key),
                });
            }

            let parsed_value = if value == "{" {
                let (nested, next_idx) = self.parse_object_block(lines, idx + 1, line_no + idx - start_idx + 1)?;
                idx = next_idx;
                nested
            } else {
                let parsed = Value::parse(value).map_err(|e| JdlError::Line {
                    line: line_no + idx - start_idx,
                    message: e.to_string(),
                })?;
                idx += 1;
                parsed
            };

            fields.insert(key.to_string(), parsed_value);
        }

        Err(JdlError::Parse(
            "EOF reached while an object value was still open".to_string(),
        ))
    }

    pub fn parse_file(path: &str) -> Result<HashMap<String, Vec<Doc>>, JdlError> {
        let file = fs::File::open(path)?;
        let reader = io::BufReader::new(file);
        let mut parser = Parser::new();
        parser.read(reader)?;
        Ok(parser.docs)
    }

    pub fn read<R: BufRead>(&mut self, reader: R) -> Result<(), JdlError> {
        self.docs.clear();

        let mut current_doc: Option<Doc> = None;
        let mut brace_depth = 0usize;
        let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

        let mut idx = 0usize;

        while idx < lines.len() {
            let line_no = idx + 1;
            let raw_line = &lines[idx];
            let line = strip_inline_comment(raw_line.trim());

            if line.is_empty() {
                idx += 1;
                continue;
            }

            if is_doc_start(&line) {
                if current_doc.is_some() {
                    return Err(JdlError::Line {
                        line: line_no,
                        message: "cannot start a new doc before closing the previous doc"
                            .to_string(),
                    });
                }

                let doc_type = parse_doc_type(&line).ok_or_else(|| JdlError::Line {
                    line: line_no,
                    message: format!("invalid doc declaration: `{}`", line),
                })?;

                current_doc = Some(Doc::new(doc_type));
                brace_depth = 1;
                idx += 1;
                continue;
            }

            if line == "}" {
                if brace_depth <= 1 {
                    let Some(doc) = current_doc.take() else {
                        return Err(JdlError::Line {
                            line: line_no,
                            message: "unexpected `}` without an open doc".to_string(),
                        });
                    };

                    self.docs.entry(doc.get_doc_type().to_string()).or_default().push(doc);
                    brace_depth = 0;
                    idx += 1;
                    continue;
                }

                brace_depth = brace_depth.saturating_sub(1);
                idx += 1;
                continue;
            }

            let Some(doc) = current_doc.as_mut() else {
                return Err(JdlError::Line {
                    line: line_no,
                    message: format!("field outside doc: `{}`", line),
                });
            };

            let Some((key, value)) = split_key_value(line) else {
                return Err(JdlError::Line {
                    line: line_no,
                    message: format!("malformed field: `{}`", line),
                });
            };

            let key = key.trim();
            let value = value.trim();

            if key.is_empty() {
                return Err(JdlError::Line {
                    line: line_no,
                    message: "empty field key".to_string(),
                });
            }

            if value.is_empty() {
                return Err(JdlError::Line {
                    line: line_no,
                    message: format!("empty value for key `{}`", key),
                });
            }

            let parsed_value = if value == "{" {
                let (nested, next_idx) = self.parse_object_block(&lines, idx + 1, line_no + 1)?;
                idx = next_idx;
                nested
            } else {
                let parsed = Value::parse(value).map_err(|e| JdlError::Line {
                    line: line_no,
                    message: e.to_string(),
                })?;
                idx += 1;
                parsed
            };

            doc.add_field(key.to_string(), parsed_value);
        }

        if current_doc.is_some() {
            return Err(JdlError::Parse(
                "EOF reached while a doc is still open".to_string(),
            ));
        }

        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_objects_and_special_values() {
        let docs = Parser::parse_file("src/example.jdl").unwrap();
        let app_docs = docs.get("app").unwrap();
        let app = app_docs.first().unwrap();

        assert_eq!(
            app.get_fields().get("url"),
            Some(&Value::String("https://192.168.0.1:5768".to_string()))
        );
        assert_eq!(app.get_fields().get("token"), Some(&Value::String("abc#123".to_string())));
        assert_eq!(
            app.get_fields().get("tags"),
            Some(&Value::Array(vec![
                Value::String("system".to_string()),
                Value::String("service".to_string()),
                Value::String("beta".to_string()),
            ]))
        );
        assert_eq!(
            app.get_fields().get("birth"),
            Some(&Value::Array(vec![
                Value::Int(2028),
                Value::Int(4),
                Value::Int(11),
            ]))
        );
    }
}