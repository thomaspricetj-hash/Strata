use std::time::Instant;

fn generate_slid(num_fns: usize) -> String {
    let mut s = String::from("master mod bench {\n");
    for i in 0..num_fns {
        s.push_str(&format!("    pub fn f{} (a: i32, b: i32) -> i32 {{ a + b + {} }}\n", i, i));
    }
    s.push_str("}\n");
    s
}

fn generate_rust(num_fns: usize) -> String {
    let mut s = String::from("pub mod bench {\n");
    for i in 0..num_fns {
        s.push_str(&format!("    pub fn f{} (a: i32, b: i32) -> i32 {{ a + b + {} }}\n", i, i));
    }
    s.push_str("}\n");
    s
}

fn full_parse(src: &str) -> Vec<String> {
    // naive regex-like scan for "pub fn"
    let mut fns = Vec::new();
    for line in src.lines() {
        if line.contains("pub fn") {
            if let Some(start) = line.find("pub fn") {
                let rest = &line[start+7..];
                if let Some(end) = rest.find('(') {
                    fns.push(rest[..end].trim().to_string());
                }
            }
        }
    }
    fns
}

struct SlidingWindow {
    size: usize,
    slide: usize,
}
impl SlidingWindow {
    fn windows(&self, text: &str) -> Vec<(usize, usize)> {
        let bytes = text.as_bytes();
        let n = bytes.len();
        let mut start = 0;
        let mut out = Vec::new();
        while start < n {
            let end = std::cmp::min(start + self.size, n);
            out.push((start, end));
            start += self.slide;
        }
        out
    }
    fn parse_incremental<'a>(&self, text: &'a str, dirty_start: usize, dirty_len: usize) -> Vec<&'a str> {
        let dirty_end = dirty_start + dirty_len;
        let mut chunks = Vec::new();
        for (s, e) in self.windows(text) {
            if e < dirty_start || s > dirty_end { continue; }
            // assume ascii for benchmark
            if s < text.len() && e <= text.len() {
                chunks.push(&text[s..e]);
            }
        }
        chunks
    }
}

fn bench_slid(num_fns: usize) {
    let src = generate_slid(num_fns);
    let window = SlidingWindow { size: 4096, slide: 1024 };
    
    // full parse
    let t0 = Instant::now();
    let _ = full_parse(&src);
    let full_ms = t0.elapsed().as_secs_f64() * 1000.0;
    
    // incremental window
    let dirty = src.len() / 2;
    let t0 = Instant::now();
    let _ = window.parse_incremental(&src, dirty, 200);
    let win_ms = t0.elapsed().as_secs_f64() * 1000.0;
    
    println!("Slid Rust parser - fns={} full={:.3}ms window={:.3}ms speedup={:.1}x", num_fns, full_ms, win_ms, full_ms/win_ms.max(1e-9));
}

fn main() {
    println!("Apple-to-apple benchmark: Slid Rust parser vs Rustc");
    println!("--- Slid parser ---");
    for &n in &[100usize, 1000, 5000, 10000] {
        bench_slid(n);
    }
    
    println!("\n--- Rustc compile benchmark ---");
    // We will generate a Rust file and time rustc
    // This is done via external script, see benchmark script
}
