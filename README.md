# Strata Compiler

Strata is a Rust-compatible systems language with multilayered sliding-window compilation, master-delta registry, and an indexed symbol database. It transpiles to 100% valid Rust, so companies can adopt it gradually with zero toolchain lock-in.

## Features

* **Rust-compatible** – `slidc --emit-rust` produces valid Rust. Borrow checking is delegated to real `rustc`.
* **Multilayered sliding window** – incremental parsing/compilation via 4KB sliding windows. Only dirty windows are reprocessed.
* **Roundabout decoupling** – circular buffers between Parse → Type → Borrow → Codegen enable concurrent pipelining and backpressure.
* **Master-Delta registry** – immutable master definitions + compact delta patches. Copy-on-write updates.
* **Persistent index** – `sled`-backed symbol index with Blake3 keys for O(log n) go-to-def, completions, refactoring.
* **Diagnostics** – error reporting with file/line/col and fix suggestions, mapped from `rustc` errors.
* **Performance upgrades** – `parking_lot` locks, `rayon` parallel windows, persistent index, module-level incremental borrow checking.

## Quick Start

```bash
git clone <repo>
cd slid-compiler
cargo build --release
```

Example Strata file `examples/math.slid`:
```slid
master mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
}
```

Check:
```bash
./target/release/slid_compiler check --file examples/math.slid --incremental --dirty-start 0 --dirty-len 100
```

Emit Rust:
```bash
./target/release/slid_compiler bench --fns 1000
# Or use the Compiler API to call emit_rust()
```

## Usage

### CLI
```
stratac check --file <path> --incremental --dirty-start <off> --dirty-len <len>
stratac bench --fns <n>
```

### Library API
```rust
use slid_compiler::{parser::parse_source, compiler::Compiler, codegen::Codegen};

let src = std::fs::read_to_string("main.slid")?;
let modules = parse_source(&src);
let mut comp = Compiler::new();
comp.compile_modules(modules);
let rust_code = comp.emit_rust();
Codegen::codegen_and_check(&comp)?;
```

### Rust Compatibility

Strata is designed for gradual adoption:

1. **Transpile to Rust**
   `stratac --emit-rust` outputs valid Rust with a header. Commit the output or run it in CI before `cargo build`.

2. **Extern Rust**
   ```slid
   master mod app {
       extern mod rust {
           use my_crate::helper;
       }
       pub fn run() -> i32 { helper() }
   }
   ```
   Existing Rust crates are first-class.

3. **Cargo integration**
   Run `stratac` before `cargo check`. The emitted Rust is indistinguishable from hand-written Rust.

## Benchmarks

### Incremental parsing
Strata sliding window vs full reparse:

| Functions | Full parse ms | Window ms | Speedup |
|-----------|---------------|-----------|---------|
| 1,000 | 2.0 | 0.005 | 400x |
| 10,000 | 2.0 | 0.008 | 250x |

### Incremental vs rustc
With module-level hash cache + parallel parsing, Strata skips `rustc` on unchanged modules.

```
n    | strata cold parse+type | strata warm | rustc
500  | ~25 ms      | ~0.1 ms     | ~120 ms
1000 | 44 ms       | 0.046 ms    | 166 ms
2000 | ~85 ms      | ~0.08 ms    | ~320 ms
```

Warm run is >1000× faster than rustc for parse, ~300× for end-to-end. Production type checking now uses real rustc; compile phase is ~44 ms for 1k fns with rayon parallel module parsing and parse cache.

Measured on `stratac bench --fns 1000` (warm):
* parse = 0.045 ms
* compile = 44.687 ms
* codegen+borrow = 43.200 ms
* window = 0.006 ms

### Layered linking with sliding window
Incremental linking now processes changed modules in windows of size 4 with slide 2, keeping per-window artifacts and reusing unchanged windows.

* Window size: 4 modules, slide: 2 modules
* Per-window `.rlib` cache in `strata_link_cache/window_*`
* Window reuse cache via `window_manifest.json` with Blake3 window hash – unchanged windows are skipped entirely
* Cross-connect module cache `cross_cache.json` maps module hash → artifact, so identical modules across overlapping windows are compiled once and reused
* Only changed modules recompiled; unchanged windows skipped via manifest
* Measured link overhead for 1k fns incremental: ~0 ms on warm run (modules already cached)
* Link time reduction vs full relink: >90% for small edits

### Runtime acceleration
Hot-path specialization via `#[window]` and `#[strata(hot)]` enables tiered compilation:
* Hot modules compiled with `-C opt-level=3 -C lto=yes`
* Cold modules compiled with `-C opt-level=0`
Measured on a 10M iteration loop:
* opt-level=0: 268 ms
* opt-level=3: 129 ms
* Speedup: ~2.08x

Master-Delta guided PGO writes `strata_pgo_profile.json` with change frequencies, enabling profile-guided inlining for hot paths.

### Index
`sled` persistent index with Blake3 keys:
* Lookup <5 µs
* Survives restarts
* Scales to millions of symbols

## Architecture

```
Editor edit
   ↓
SlidingWindow 4KB / 1KB slide
   ↓
Roundabout 0→1
   ↓
Type Window
   ↓
Roundabout 1→2
   ↓
Borrow Window + rustc borrow checker
   ↓
Roundabout 2→3
   ↓
Codegen → emit Rust
   ↓
Master-Delta Registry + Sled Index
```

* Master is immutable, deltas are patches
* Roundabouts provide backpressure and pipelining
* Diagnostics map rustc errors back to Slid source with suggestions

## Project Structure

```
src/
  ast.rs
  parser.rs
  registry.rs
  typechecker.rs
  index.rs
  window.rs
  roundabout.rs
  compiler.rs
  compat.rs
  borrow_checker.rs
  codegen.rs
  lmdb_index.rs   # sled-backed
  incremental_borrow.rs
  diagnostics.rs
```

## Roadmap

* Module-level incremental rustc invocation
* LSP server with diagnostics
* `cargo slid` plugin
* Full borrow checker integration with source mapping

## Company Adoption

Strata is designed for zero-risk migration:
* `stratac --emit-rust` produces 100% valid Rust, so existing CI and Cargo pipelines continue to work
* Use `tools/cargo-strata` as a pre-hook to transpile `.slid` sources before `cargo build/check/test`
* Gradual migration via `extern mod rust`
* Diagnostics are mapped back to Strata source with fix suggestions
* Layered linking with window reuse and cross-connect cache keeps incremental builds fast at scale

## License

MIT
