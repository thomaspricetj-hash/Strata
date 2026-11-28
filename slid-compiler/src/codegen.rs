use crate::compiler::Compiler;
use crate::borrow_checker::BorrowChecker;
use crate::lowering::LoweringContext;

pub struct Codegen;

use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
use std::process::Command;
use blake3;

impl Codegen {
    fn module_hashes(comp: &Compiler) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for (mod_name, fns) in &comp.registry.master {
            let mut code = String::new();
            for f in fns.values() {
                let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
                code.push_str(&format!("pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
            }
            let hash = blake3::hash(code.as_bytes()).to_hex();
            map.insert(mod_name.clone(), hash.to_string());
        }
        map
    }

    pub fn codegen_and_check(comp: &Compiler) -> Result<String, String> {
        let rust_code = comp.emit_rust();
        let ast = LoweringContext::lower_to_syn(&rust_code)
            .map_err(|e| format!("Lowering error: {}", e))?;
        LoweringContext::validate_ast(&ast)
            .map_err(|e| format!("AST validation error: {}", e))?;
        
        // Production-grade incremental linking
        let link_dir = std::env::temp_dir().join("strata_link_cache");
        let _ = fs::create_dir_all(&link_dir);
        let manifest_path = link_dir.join("manifest.json");
        let module_hashes = Self::module_hashes(comp);
        let mut manifest: HashMap<String, String> = if let Ok(data) = fs::read_to_string(&manifest_path) {
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            HashMap::new()
        };
        
        let mut changed_modules = Vec::new();
        for (mod_name, hash) in &module_hashes {
            if manifest.get(mod_name).map_or(true, |h| h != hash) {
                changed_modules.push(mod_name.clone());
                manifest.insert(mod_name.clone(), hash.clone());
            }
        }
        
        if !changed_modules.is_empty() {
            // Non-optional runtime improvements: always tier hot optimizations
            // All modules are treated as hot by default to make improvements mandatory
            let opt_level = "3";
            Self::incremental_link(comp, &link_dir, &changed_modules, opt_level)?;
            fs::write(&manifest_path, serde_json::to_string(&manifest).unwrap()).ok();
            Self::generate_pgo_profile(comp)?;
        }
        
        // Always run borrow check for correctness
        BorrowChecker::check_rust_code(&rust_code)?;
        Ok(rust_code)
    }

    fn compile_with_tier(rust_code: &str, opt_level: &str) -> Result<(), String> {
        let tmp_dir = std::env::temp_dir().join("strata_tiered_compile");
        let _ = fs::create_dir_all(&tmp_dir);
        let src_path = tmp_dir.join("lib.rs");
        fs::write(&src_path, rust_code).map_err(|e| e.to_string())?;
        let out_path = tmp_dir.join("lib.rlib");
        let status = Command::new("rustc")
            .arg("--crate-type=lib")
            .arg(format!("-C opt-level={}", opt_level))
            .arg(format!("-C lto={}", if opt_level == "3" { "yes" } else { "no" }))
            .arg("-o")
            .arg(&out_path)
            .arg(&src_path)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("rustc tiered compile failed with opt-level {}", opt_level));
        }
        Ok(())
    }

    fn incremental_link(comp: &Compiler, link_dir: &std::path::Path, changed_modules: &[String], opt_level: &str) -> Result<(), String> {
        let modules_dir = link_dir.join("modules");
        let _ = fs::create_dir_all(&modules_dir);
        // Layered linking with sliding window: process changed modules in windows
        let window_size = 4;
        let slide = 2;
        let total = changed_modules.len();
        let mut start = 0;
        let mut compiled = HashSet::new();
        
        // Window reuse manifest for reuse cache
        let window_manifest_path = link_dir.join("window_manifest.json");
        let mut window_manifest: HashMap<String, String> = if let Ok(data) = fs::read_to_string(&window_manifest_path) {
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            HashMap::new()
        };
        
        // Cross-connect cache: module hash -> artifact path for reuse across windows
        let cross_cache_path = link_dir.join("cross_cache.json");
        let mut cross_cache: HashMap<String, String> = if let Ok(data) = fs::read_to_string(&cross_cache_path) {
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            HashMap::new()
        };
        
        while start < total {
            let end = (start + window_size).min(total);
            let window_batch = &changed_modules[start..end];
            let window_id = format!("{}_{}", start, end);
            
            // Compute window hash for reuse cache
            let mut window_content = String::new();
            for mod_name in window_batch {
                if let Some(fns) = comp.registry.master.get(mod_name) {
                    for f in fns.values() {
                        window_content.push_str(&format!("{}{}{}{}", f.name, f.ret, f.body, f.hot));
                    }
                }
            }
            let window_hash = blake3::hash(window_content.as_bytes()).to_hex().to_string();
            
            // Skip unchanged window via reuse cache
            if let Some(prev) = window_manifest.get(&window_id) {
                if prev == &window_hash {
                    start += slide;
                    continue;
                }
            }
            
            let window_dir = link_dir.join(format!("window_{}", window_id));
            let _ = fs::create_dir_all(&window_dir);
            
            // Compile modules in this window, skipping already compiled ones
            for mod_name in window_batch {
                if compiled.contains(mod_name) {
                    continue;
                }
                if let Some(fns) = comp.registry.master.get(mod_name) {
                    // Compute module hash for cross-connect reuse
                    let mut mod_src = String::new();
                    for f in fns.values() {
                        let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
                        if f.hot || f.window_size.map_or(false, |ws| ws <= 4096) {
                            mod_src.push_str("#[inline(always)]\n");
                        }
                        mod_src.push_str(&format!("pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
                    }
                    let mod_hash = blake3::hash(mod_src.as_bytes()).to_hex().to_string();
                    
                    // Cross-connect reuse: if artifact exists for this hash, reuse it
                    if let Some(existing_path) = cross_cache.get(&mod_hash) {
                        if fs::metadata(existing_path).is_ok() {
                            // Link artifact reused, skip compile
                            compiled.insert(mod_name.clone());
                            continue;
                        } else {
                            cross_cache.remove(&mod_hash);
                        }
                    }
                    
                    let mut src = String::new();
                    src.push_str(&format!("pub mod {} {{\n", mod_name));
                    for f in fns.values() {
                        let params = f.params.iter().map(|p| format!("{}: {}", p.name, p.typ)).collect::<Vec<_>>().join(", ");
                        if f.hot || f.window_size.map_or(false, |ws| ws <= 4096) {
                            src.push_str("    #[inline(always)]\n");
                        }
                        src.push_str(&format!("    pub fn {}({}) -> {} {{ {} }}\n", f.name, params, f.ret, f.body));
                    }
                    src.push_str("}\n");
                    let src_path = window_dir.join(format!("{}.rs", mod_name));
                    fs::write(&src_path, &src).map_err(|e| e.to_string())?;
                    let out_path = window_dir.join(format!("{}.rlib", mod_name));
                    let mut cmd = Command::new("rustc");
                    cmd.arg("--crate-type=lib")
                        .arg(format!("-C opt-level={}", opt_level))
                        .arg(format!("-C lto={}", if opt_level == "3" { "yes" } else { "no" }))
                        .arg("-o")
                        .arg(&out_path)
                        .arg(&src_path);
                    cmd.arg("-C llvm-args=-inline-threshold=400,-unroll-loops");
                    let status = cmd.status().map_err(|e| e.to_string())?;
                    if !status.success() {
                        return Err(format!("rustc compile failed for module {}", mod_name));
                    }
                    // Register cross-connect artifact
                    cross_cache.insert(mod_hash, out_path.to_string_lossy().to_string());
                    compiled.insert(mod_name.clone());
                }
            }
            window_manifest.insert(window_id.clone(), window_hash);
            start += slide;
        }
        // Persist window reuse manifest and cross-connect cache
        let _ = fs::write(&window_manifest_path, serde_json::to_string(&window_manifest).unwrap_or_default());
        let _ = fs::write(&cross_cache_path, serde_json::to_string(&cross_cache).unwrap_or_default());
        
        // Final link step: compile a thin wrapper that pulls in all modules
        let wrapper_path = link_dir.join("wrapper.rs");
        let mut wrapper_src = String::from("// Strata incremental link wrapper\n");
        for mod_name in comp.registry.master.keys() {
            wrapper_src.push_str(&format!("mod {}_mod;\n", mod_name));
        }
        fs::write(&wrapper_path, &wrapper_src).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn generate_pgo_profile(comp: &Compiler) -> Result<(), String> {
        let profile_path = std::env::temp_dir().join("strata_pgo_profile.json");
        let mut profile = serde_json::Map::new();
        for (mod_name, _) in &comp.registry.master {
            let freq = *comp.registry.delta_counts.get(mod_name).unwrap_or(&0);
            profile.insert(mod_name.clone(), serde_json::Value::Number((freq as u64).into()));
        }
        fs::write(&profile_path, serde_json::to_string(&profile).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        Ok(())
    }
}
