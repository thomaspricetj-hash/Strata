use crate::ast::{Module, Function, Param};
use regex::Regex;

pub fn parse_source(src: &str) -> Vec<Module> {
    let mod_re = Regex::new(r"(master|delta)\s+mod\s+(\w+)\s*\{(.+)\}").unwrap();
    let fn_re = Regex::new(r"pub\s+fn\s+(\w+)\s*\(([^)]*)\)\s*->\s*([\w\s]+)\s*\{([^}]*)\}").unwrap();
    let param_re = Regex::new(r"(\w+)\s*:\s*(\w+)").unwrap();
    
    let mut modules = Vec::new();
    for caps in mod_re.captures_iter(src) {
        let kind = caps[1].to_string();
        let name = caps[2].to_string();
        let body = &caps[3];
        let mut funcs = Vec::new();
        for fc in fn_re.captures_iter(body) {
            let fname = fc[1].to_string();
            let params_str = &fc[2];
            let ret = fc[3].trim().to_string();
            let body_text = fc[4].trim().to_string();
            let mut params = Vec::new();
            for pc in param_re.captures_iter(params_str) {
                params.push(Param { name: pc[1].to_string(), typ: pc[2].to_string() });
            }
            funcs.push(Function { name: fname, params, ret, body: body_text, pub_: true });
        }
        modules.push(Module { kind, name, functions: funcs });
    }
    modules
}
