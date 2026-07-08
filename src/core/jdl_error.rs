use std::io;
use std::fmt;
use std::error::Error;

#[derive(Debug)]
pub enum JdlError {
    Io(io::Error),
    Parse(String),
    Line { line: usize, message: String },
}

impl fmt::Display for JdlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JdlError::Io(e) => write!(f, "IO error: {}", e),
            JdlError::Parse(msg) => write!(f, "Parse error: {}", msg),
            JdlError::Line { line, message } => {
                write!(f, "JDL parse error at line {}: {}", line, message)
            }
        }
    }
}

impl Error for JdlError {}

impl From<io::Error> for JdlError {
    fn from(value: io::Error) -> Self {
        JdlError::Io(value)
    }
}