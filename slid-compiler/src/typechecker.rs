use crate::registry::Registry;

pub struct TypeChecker;

impl TypeChecker {
    pub fn check(reg: &Registry) -> Result<(), String> {
        let known = ["i32", "usize", "Vec<i32>", "str"];
        for (mod_name, fns) in &reg.master {
            for (fn_name, f) in fns {
                for p in &f.params {
                    if !known.contains(&p.typ.as_str()) {
                        return Err(format!("Unknown type {} in {}.{}", p.typ, mod_name, fn_name));
                    }
                }
                if !known.contains(&f.ret.as_str()) {
                    return Err(format!("Unknown return type {} in {}.{}", f.ret, mod_name, fn_name));
                }
            }
        }
        Ok(())
    }
}
