use strata_compiler::{parser::parse_source, compiler::Compiler};
fn main() {
    let src = std::fs::read_to_string("test_window.slid").unwrap();
    let modules = parse_source(&src);
    println!("{:#?}", modules);
    let mut comp = Compiler::new();
    comp.compile_modules(modules);
    let rust = comp.emit_rust();
    println!("---RUST---\n{}", rust);
}
