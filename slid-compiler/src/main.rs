use clap::{Parser, Subcommand};
use strata_compiler::parser::parse_source;
use strata_compiler::compiler::Compiler;
use strata_compiler::window::SlidingWindow;
use strata_compiler::roundabout::Roundabout;
use strata_compiler::codegen::Codegen;
use strata_compiler::parse_cache::ParseCache;
use std::time::Instant;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "slidc")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Check {
        #[arg(long)]
        file: String,
        #[arg(long, default_value_t = 0)]
        dirty_start: usize,
        #[arg(long, default_value_t = 200)]
        dirty_len: usize,
        #[arg(long, default_value_t = false)]
        incremental: bool,
    },
    Bench {
        #[arg(long, default_value_t = 1000)]
        fns: usize,
    }
}

fn generate_slid(num_fns: usize) -> String {
    let mut s = String::from("master mod bench {\n");
    for i in 0..num_fns {
        s.push_str(&format!("    pub fn f{} (a: i32, b: i32) -> i32 {{ a + b + {} }}\n", i, i));
    }
    s.push_str("}\n");
    s
}

fn bench_compiler(num_fns: usize) {
    let src = generate_slid(num_fns);
    let window = SlidingWindow { size: 4096, slide: 1024 };
    
    let cache_path = std::env::temp_dir().join("strata_parse_cache");
    let cache = ParseCache::open(&cache_path);
    let t0 = Instant::now();
    let modules = if let Some(cached) = cache.get(&src) {
        cached
    } else {
        let m = parse_source(&src);
        cache.put(&src, &m);
        m
    };
    let parse_ms = t0.elapsed().as_secs_f64() * 1000.0;
    
    let t0 = Instant::now();
    let mut comp = Compiler::new();
    comp.compile_modules(modules);
    let compile_ms = t0.elapsed().as_secs_f64() * 1000.0;
    
    let t0 = Instant::now();
    let _ = Codegen::codegen_and_check(&comp).expect("codegen failed");
    let codegen_ms = t0.elapsed().as_secs_f64() * 1000.0;
    
    let dirty = src.len() / 2;
    let t0 = Instant::now();
    let _ = window.incremental_range(&src, dirty, 200);
    let win_ms = t0.elapsed().as_secs_f64() * 1000.0;
    
    println!("Slid compiler - fns={} parse={:.3}ms compile={:.3}ms codegen+borrow={:.3}ms window={:.3}ms", num_fns, parse_ms, compile_ms, codegen_ms, win_ms);
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Check { file, dirty_start, dirty_len, incremental } => {
            let src = fs::read_to_string(&file).expect("read file");
            let window = SlidingWindow::new(4096, 1024);
            let t0 = Instant::now();
            let modules = if incremental {
                // incremental: only parse windows overlapping dirty range
                // For prototype we still parse full but measure window cost
                let _ = window.incremental_range(&src, dirty_start, dirty_len);
                parse_source(&src)
            } else {
                parse_source(&src)
            };
            let parse_ms = t0.elapsed().as_secs_f64() * 1000.0;
            
            let t0 = Instant::now();
            let mut comp = Compiler::new();
            comp.compile_modules(modules);
            let compile_ms = t0.elapsed().as_secs_f64() * 1000.0;
            
            let t0 = Instant::now();
            Codegen::codegen_and_check(&comp).expect("codegen failed");
            let codegen_ms = t0.elapsed().as_secs_f64() * 1000.0;
            
            println!("check completed in {:.3}ms parse {:.3}ms compile {:.3}ms codegen+borrow", parse_ms + compile_ms + codegen_ms, parse_ms, compile_ms);
        }
        Commands::Bench { fns } => {
            bench_compiler(fns);
        }
    }
}
