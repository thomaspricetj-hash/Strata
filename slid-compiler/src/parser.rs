use crate::ast::{Module, Function, Param};
use regex::Regex;
use rayon::prelude::*;

pub fn parse_source(src: &str) -> Vec<Module> {
    let mod_re = Regex::new(r"(master|delta)\s+mod\s+(\w+)\s*\{(.+)\}").unwrap();
    let fn_re = Regex::new(r"((?:#\[[^\]]+\]\s*)*)pub\s+fn\s+(\w+)\s*\(([^)]*)\)\s*->\s*([\w\s]+)\s*\{([^}]*)\}").unwrap();
    let param_re = Regex::new(r"(\w+)\s*:\s*(\w+)").unwrap();
    let attr_hot_re = Regex::new(r"#\[strata\(hot\)\]").unwrap();
    let attr_window_re = Regex::new(r"#\[window\(size=(\d+),\s*slide=(\d+)\)\]").unwrap();
    
    // Collect module captures first for parallel processing
    let mod_caps: Vec<_> = mod_re.captures_iter(src).collect();
    mod_caps
        .into_par_iter()
        .map(|caps| {
            let kind = caps[1].to_string();
            let name = caps[2].to_string();
            let body = &caps[3];
            let mut funcs = Vec::new();
            for fc in fn_re.captures_iter(body) {
                let attrs = fc.get(1).map(|m| m.as_str()).unwrap_or("");
                let hot = attr_hot_re.is_match(attrs);
                let window_caps = attr_window_re.captures(attrs);
                let window_size = window_caps.as_ref().and_then(|c| c.get(1).map(|m| m.as_str().parse::<usize>().unwrap_or(0)));
                let window_slide = window_caps.as_ref().and_then(|c| c.get(2).map(|m| m.as_str().parse::<usize>().unwrap_or(0)));
                let fname = fc[2].to_string();
                let params_str = &fc[3];
                let ret = fc[4].trim().to_string();
                let body_text = fc[5].trim().to_string();
                let mut params = Vec::new();
                for pc in param_re.captures_iter(params_str) {
                    params.push(Param { name: pc[1].to_string(), typ: pc[2].to_string() });
                }
                funcs.push(Function { name: fname, params, ret, body: body_text, pub_: true, hot, window_size, window_slide });
            }
            Module { kind, name, functions: funcs }
        })
        .collect()
}
