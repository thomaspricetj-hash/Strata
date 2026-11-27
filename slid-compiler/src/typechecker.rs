use crate::registry::Registry;
use std::fs;
use std::process::Command;

pub struct TypeChecker;

fn registry_to_rust(reg: &Registry) -> String {
    let mut out = String::from("// Strata type check stub\n");
    for (mod_name, fns) in &reg.master {
        out.push_str(&format!("pub mod {} {{\n", mod_name));
        for f in fns.values() {
            let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
            if f.hot {
                out.push_str("    #[inline(always)]\n");
            }
            out.push_str(&format!("    pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
        }
        out.push_str("}\n");
    }
    out
}

impl TypeChecker {
    pub fn check(reg: &Registry) -> Result<(), String> {
        // Real type checking via rustc
        let rust_code = registry_to_rust(reg);
        let tmp_dir = std::env::temp_dir().join("strata_typecheck");
        let _ = fs::create_dir_all(&tmp_dir);
        let src_path = tmp_dir.join("check.rs");
        fs::write(&src_path, rust_code).map_err(|e| e.to_string())?;
        let out_path = tmp_dir.join("check.rlib");
        let status = Command::new("rustc")
            .arg("--crate-type=lib")
            .arg("-o")
            .arg(&out_path)
            .arg(&src_path)
            .output()
            .map_err(|e| e.to_string())?;
        if status.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&status.stderr);
            Err(format!("Type check failed: {}", err))
        }
    }
}
