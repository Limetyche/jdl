mod core;

use std::collections::HashMap;
use std::error::Error;

use core::{Doc, Parser};

fn main() -> Result<(), Box<dyn Error>> {
    let documents: HashMap<String, Vec<Doc>> = Parser::parse_file("./src/example.jdl")?;

    println!("Parsed {} document type(s)\n", documents.len());

    for (doc_type, docs) in &documents {
        println!("doc type = {}", doc_type);

        for (index, doc) in docs.iter().enumerate() {
            println!("  document #{}", index + 1);
            for (key, value) in doc.get_fields() {
                println!("    {} = {:?}", key, value);
            }
            println!();
        }
    }

    Ok(())
}