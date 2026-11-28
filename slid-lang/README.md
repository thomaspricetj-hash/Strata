# Strata - Rust-Compatible Language with Sliding Windows & Master-Delta

Production-grade implementation of Strata. Rust-compatible systems language with multilayered sliding-window compilation, master-delta registry, tiered hot/cold compilation, and incremental linking.

## Concepts
- **Multilayered Sliding Window**: Incremental parsing/compilation via sliding windows
- **Master-Delta Registry**: Immutable master definitions + delta patches
- **Index for Speed**: Fast symbol lookup
- **Layered Linking**: Sliding window linking size 4 / slide 2 with window reuse manifest and cross-connect module cache for artifact reuse

## Structure
```
slid-lang/
  src/            # core implementation
  master/         # master modules
  delta/          # delta patches
  examples/       # example code
```

## Quick Start
```bash
python src/main.py --parse master/math.slid
python src/main.py --apply-delta delta/math_add.slid
python src/main.py --query idx "add"
```

## Example
```slid
master mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
}
```

See `examples/` for more.
