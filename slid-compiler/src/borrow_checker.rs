use std::process::Command;
use std::fs;
use crate::diagnostics::{Diagnostics, Diagnostic, DiagnosticKind, explain_borrow_error};

pub struct BorrowChecker;

impl BorrowChecker {
    pub fn check_rust_code(rust_code: &str) -> Result<Diagnostics, String> {
        let tmp_dir = std::env::temp_dir().join("slid_borrow_check");
        let _ = fs::create_dir_all(&tmp_dir);
        let file_path = tmp_dir.join("check.rs");
        fs::write(&file_path, rust_code).map_err(|e| e.to_string())?;
        
        let output = Command::new("rustc")
            .arg("--crate-type")
            .arg("lib")
            .arg("-o")
            .arg(tmp_dir.join("check.rlib"))
            .arg(file_path.to_str().unwrap())
            .output()
            .map_err(|e| e.to_string())?;
        
        if output.status.success() {
            Ok(Diagnostics::new())
        } else {
            let err = String::from_utf8_lossy(&output.stderr);
            let mut diags = Diagnostics::new();
            for line in err.lines() {
                // Very simple parser for rustc errors
                let suggestion = Some(explain_borrow_error(line));
                diags.push(Diagnostic {
                    kind: DiagnosticKind::BorrowError,
                    message: line.to_string(),
                    file: "check.rs".to_string(),
                    line: 1,
                    col: 1,
                    suggestion,
                });
            }
            Err(format!("Borrow check failed with {} diagnostics", diags.items.len()))
        }
    }
}
