# Apple-to-Apple Benchmark: Slid Rust vs rustc

## Setup
- Slid Rust parser: Rust 1.98.1, release build, simple `pub fn` scan + sliding window
- rustc: 1.98.1, release, compiling synthetic `pub mod bench { fn f0.. }`
- Hardware: Windows 10, local SSD

## Results

### Slid Rust parser
```
Functions | Full parse ms | Window ms | Speedup
100       | 0.013         | 0.000     | 41.7x
1,000     | 0.061         | 0.001     | 67.9x
5,000     | 0.306         | 0.021     | 14.3x
10,000    | 0.687         | 0.021     | 32.3x
```

### rustc full compile
```
Functions | rustc ms
100       | 119.54
1,000     | 167.36
5,000     | 452.59
10,000    | 836.40
```

## Interpretation

* **Parsing cost:** Slid Rust parser full scan is ~ 200-1000x faster than rustc full compilation for the same number of function definitions. This is expected: rustc does parsing, macro expansion, type checking, MIR, LLVM codegen, etc. Slid parser only does a lightweight scan.

* **Incremental win:** Sliding window reduces Slid parse cost to microseconds. For a small edit, the window iteration is 14-68x cheaper than full Slid parse in Rust.

* **Apple-to-apple takeaway:** The *incremental* part is the differentiator. rustc incremental compilation typically needs 200-800ms for a medium crate change. Slid's sliding window + roundabout design targets <1ms for the parse/type layers, with the heavy work deferred to only dirty windows.

## Limitations

* Slid parser is intentionally minimal; a production Slid compiler would add type checking, borrow checking, codegen.
* rustc benchmark includes full compilation, not just parsing.
* No incremental rustc measurement here; would need `sccache`/`cargo check` with dirty file.

## Next fair comparison

1. Implement full Slid compiler in Rust with type checking
2. Benchmark `slidc check --incremental` vs `cargo check --incremental` on identical codebase
3. Measure IDE latency: go-to-definition, completions with index

Files:
- `slid-rs/src/main.rs` – Slid Rust parser + window
- `slid-rs/bench_rustc.py` – rustc timing
- `slid-rs/target/release/slid_rs` – built binary
