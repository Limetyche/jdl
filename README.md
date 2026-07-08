# JDL

**JDL (Document Language)** is a lightweight, human-readable, document-oriented data format for configuration, structured records, and small knowledge snippets.

It is designed as a middle ground between **JSON**, **YAML**, and **TOML**:

* simpler and more document-oriented than JSON
* more explicit and parser-friendly than YAML
* more flexible for repeated records than TOML

JDL uses a **multi-document block syntax**:

```jdl
doc person {
    id = 1
    name = "Mary"
    active = true
}
```

---

# Why JDL?

Traditional data formats each have strengths, but they also have trade-offs:

* **JSON** is simple and widely supported, but lacks comments and becomes awkward for repeated structured records.
* **YAML** is human-friendly, but indentation-sensitive and more complex to parse correctly.
* **TOML** is good for configuration files, but less natural for repeated document-style records.

JDL is built around a simple idea:

> A file should be able to contain multiple typed documents, each with explicit fields, comments, and structured values, while remaining easy to read and easy to parse.

---

# Core Design Goals

JDL is designed with the following goals:

## 1. Multi-document first

A single file can contain multiple documents of the same or different types:

```jdl
doc person {
    id = 1
    name = "Mary"
}

doc person {
    id = 2
    name = "John"
}

doc app {
    version = "1.0"
    debug = true
}
```

This makes JDL suitable not only for configuration, but also for:

* record files
* experiment metadata
* small knowledge bases
* domain-specific structured documents

---

## 2. Human-readable syntax

JDL uses a simple `key = value` style and explicit document blocks:

```jdl
doc app {
    name = "demo"
    version = "1.1"
    debug = true
}
```

The syntax is intentionally compact and predictable.

---

## 3. Built-in comments

JDL supports both full-line and inline comments:

```jdl
// application config
doc app {
    version = "1.1"   // semantic version
    debug = true
    # alternative comment style
}
```

Unlike standard JSON, comments are a first-class part of the format.

---

## 4. Structured values without heavy syntax

JDL supports primitive values, arrays, and inline objects:

```jdl
doc person {
    id = 1
    name = "Mary"
    active = true
    score = 98.5
    skills = ["Rust" @ "Python" @ "AI"]
    info = { gender = "female" @ city = "Changsha" }
}
```

---

# Syntax Overview

## Document blocks

```jdl
doc person {
    id = 1
    name = "Mary"
}
```

Each document has:

* a **document type** (`person`)
* a set of **fields**

---

## Primitive values

```jdl
doc example {
    name = "Alice"
    age = 20
    score = 98.5
    active = true
    middle_name = null
}
```

Supported primitive types:

* `String`
* `Int`
* `Float`
* `Bool`
* `Null`

---

## Arrays

JDL arrays use `@` as the separator:

```jdl
doc person {
    skills = ["Rust" @ "Python" @ "AI"]
    birth = [2028 @ 4 @ 11]
}
```

This keeps JDL consistent with its “no comma between fields” design philosophy.

---

## Inline objects

JDL supports inline object values:

```jdl
doc person {
    info = { gender = "female" @ city = "Changsha" @ level = 3 }
}
```

---

## Comments

```jdl
// full line comment
# another full line comment

doc app {
    version = "1.1" // inline comment
    debug = true    # inline comment
}
```

---

# Example

```jdl
// JDL example

doc app {
    app = "start"
    version = "v1.1"
    debug = true
    max_users = 100
    tags = ["system" @ "service" @ "beta"]
    database = { host = "127.0.0.1" @ port = 3306 @ enabled = true }
}

doc person {
    id = 1
    name = "Mary"
    age = 20
    active = true
    skills = ["Rust" @ "Python" @ "Math"]
    info = { gender = "female" @ city = "Changsha" }
}

doc person {
    id = 2
    name = "John"
    age = 22
    active = false
    skills = ["C++" @ "Linux"]
    info = { gender = "male" @ city = "Wuhan" }
}
```

---

# Comparison with JSON, YAML, and TOML

## JDL vs JSON

### JSON

```json
[
  {
    "type": "person",
    "id": 1,
    "name": "Mary",
    "active": true
  },
  {
    "type": "person",
    "id": 2,
    "name": "John",
    "active": false
  }
]
```

### JDL

```jdl
doc person {
    id = 1
    name = "Mary"
    active = true
}

doc person {
    id = 2
    name = "John"
    active = false
}
```

### JDL advantages over JSON

#### 1. Native multi-document structure

JSON usually forces repeated records into arrays or requires an extra `"type"` field.
JDL treats each record as a first-class document block.

#### 2. Built-in comments

JSON does not officially support comments.
JDL does.

#### 3. Less punctuation noise for repeated records

JDL avoids repeated braces, commas, and quoted keys in many common record-style cases.

#### 4. More natural for mixed document types

JDL can naturally mix different document types in one file:

```jdl
doc app {
    version = "1.1"
}

doc person {
    id = 1
    name = "Mary"
}
```

In JSON, this usually requires a larger wrapper structure or an explicit `type` field.

---

## JDL vs YAML

### YAML

```yaml
person:
  - id: 1
    name: Mary
    active: true
  - id: 2
    name: John
    active: false
```

### JDL

```jdl
doc person {
    id = 1
    name = "Mary"
    active = true
}

doc person {
    id = 2
    name = "John"
    active = false
}
```

### JDL advantages over YAML

#### 1. Explicit block boundaries

YAML relies heavily on indentation and context.
JDL uses explicit `doc ... { ... }` blocks, which are easier to reason about and easier to parse.

#### 2. Lower ambiguity

YAML has many edge cases involving indentation, implicit typing, multiline values, and anchors.
JDL intentionally keeps the grammar smaller and more predictable.

#### 3. Better fit for parser implementation

A custom parser for JDL is much simpler to implement than a full YAML parser.

#### 4. More stable formatting for generated files

Because JDL is block-based rather than indentation-driven, it is often easier to generate programmatically without formatting mistakes.

---

## JDL vs TOML

### TOML

```toml
[[person]]
id = 1
name = "Mary"
active = true

[[person]]
id = 2
name = "John"
active = false
```

### JDL

```jdl
doc person {
    id = 1
    name = "Mary"
    active = true
}

doc person {
    id = 2
    name = "John"
    active = false
}
```

### JDL advantages over TOML

#### 1. Stronger document identity

TOML is primarily a configuration format.
JDL is explicitly document-oriented.

#### 2. Uniform syntax for multiple document types

JDL treats each block as a document rather than a table declaration, which can be more natural for record-like data.

#### 3. Cleaner path toward structured DSL-style extensions

Because JDL already has a document block abstraction, it can be extended toward:

* typed document schemas
* domain-specific record formats
* knowledge/ontology entries
* rule files

#### 4. Less tied to configuration semantics

TOML is excellent for config files.
JDL is intended to be useful for config, records, metadata, and lightweight structured knowledge.

---

# Summary Table

| Feature                         | JSON                | YAML       | TOML     | JDL        |
| ------------------------------- | ------------------- | ---------- | -------- | ---------- |
| Comments                        | No official support | Yes        | Yes      | Yes        |
| Human-readable                  | Medium              | High       | High     | High       |
| Easy to parse manually          | High                | Low–Medium | Medium   | High       |
| Multi-document record style     | Awkward             | Possible   | Possible | Native     |
| Explicit document type blocks   | No                  | No         | No       | Yes        |
| Good for configuration          | Medium              | High       | High     | High       |
| Good for repeated typed records | Medium              | Medium     | Medium   | High       |
| Custom parser complexity        | Low                 | High       | Medium   | Low–Medium |

---

# Current JDL v0.2 Features

The current Rust parser supports:

* multiple `doc ... { ... }` blocks
* document type parsing
* `key = value` fields
* primitive values:

  * string
  * int
  * float
  * bool
  * null
* arrays using `@`
* inline object values
* `//` and `#` comments
* inline comment stripping outside quoted strings

Example supported syntax:

```jdl
doc person {
    id = 1
    name = "Mary"
    active = true
    score = 98.5
    middle_name = null
    skills = ["Rust" @ "Python" @ "AI"]
    info = { gender = "female" @ city = "Changsha" }
}
```

---

# Planned Features

Planned future work for JDL includes:

* multi-line nested objects
* better schema/type validation
* improved error reporting with line/column positions
* serializer / pretty printer
* parser API for both file input and string input
* optional standard library for dates, durations, and UUID-like values
* potential JDL schema definitions for document validation

---

# Example Rust Value Model

The current parser maps JDL values to the following Rust representation:

```rust
pub enum Value {
    String(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Null,
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}
```

A parsed document is represented as:

```rust
pub struct Doc {
    doc_type: String,
    fields: HashMap<String, Value>,
}
```

---

# Project Status

JDL is currently an experimental format and parser project.

The current focus is:

1. stabilize the parser
2. improve value handling and nested structures
3. refine the JDL syntax and specification
4. compare JDL with existing human-readable structured data formats

---

# License

Add your preferred license here.

---

# Notes

JDL is not trying to replace JSON, YAML, or TOML in all cases.
Its purpose is to explore a **document-oriented, human-readable, parser-friendly structured data format** that sits between configuration files and lightweight domain-specific structured documents.
