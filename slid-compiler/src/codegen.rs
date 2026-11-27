use crate::compiler::Compiler;
use crate::borrow_checker::BorrowChecker;

pub struct Codegen;

impl Codegen {
    pub fn codegen_and_check(comp: &Compiler) -> Result<String, String> {
        let rust_code = comp.emit_rust();
        BorrowChecker::check_rust_code(&rust_code)?;
        Ok(rust_code)
    }
}
