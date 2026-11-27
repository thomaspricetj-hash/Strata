use std::fmt;

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub suggestion: Option<String>,
}

#[derive(Debug, Clone)]
pub enum DiagnosticKind {
    ParseError,
    TypeError,
    BorrowError,
    RegistryError,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}: {:?} - {}", self.file, self.line, self.col, self.kind, self.message)?;
        if let Some(sug) = &self.suggestion {
            write!(f, "\n  suggestion: {}", sug)?;
        }
        Ok(())
    }
}

pub struct Diagnostics {
    pub items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Self { Self { items: Vec::new() } }
    pub fn push(&mut self, d: Diagnostic) { self.items.push(d); }
    pub fn has_errors(&self) -> bool { !self.items.is_empty() }
    pub fn print(&self) {
        for d in &self.items {
            eprintln!("{}", d);
        }
    }
}

pub fn explain_borrow_error(msg: &str) -> String {
    if msg.contains("borrowed data escapes") {
        "A reference is being returned from a function where the data it points to will be dropped. Consider returning an owned value or using Arc.".to_string()
    } else if msg.contains("cannot borrow") {
        "Mutable and immutable borrows conflict. Ensure you don't have overlapping mutable and immutable borrows.".to_string()
    } else {
        "Fix the borrow conflict by adjusting lifetimes or cloning data.".to_string()
    }
}
