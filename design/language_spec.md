# Strata - Language Design Spec

**Goal:** A production-grade Rust-compatible systems language with multilayered sliding-window compilation, master-delta registry, and runtime acceleration via hot-path specialization.

## Core Pillars

### 1. Rust-like Safety
- Ownership, borrowing, lifetimes
- Compile-time borrow checker delegated to rustc
- Zero-cost abstractions, no GC
- Explicit error handling with `Result`/`Option`

### 2. Runtime Acceleration
- Hot-path specialization via `#[window(size, slide)]` and `#[strata(hot)]`
- Tiered compilation: hot windows compiled with `-C opt-level=3 -C lto=yes`, cold with `-C opt-level=0`
- Master-Delta guided PGO: delta change frequency feeds profile to rustc
- Custom LLVM hints via `#[inline(always)]` and target features
- Incremental linking via module Blake3 hashes
- Layered linking with sliding window size 4 / slide 2, window reuse manifest and cross-connect module cache for artifact reuse across overlapping windows

### 2. Multilayered Sliding Window + Roundabout
Compilation and analysis happen in layered windows that slide over the code, decoupled by roundabouts:

- **Layer 0 - Lex/Parse Window**: 4KB sliding window over source for fast incremental lexing/parsing
- **Roundabout 0→1**: Circular buffer decouples Parse from Type
- **Layer 1 - Type Window**: Window over AST slices for type inference
- **Roundabout 1→2**: Circular buffer decouples Type from Borrow
- **Layer 2 - Borrow Window**: Window over MIR for borrow checking
- **Roundabout 2→3**: Circular buffer decouples Borrow from Codegen
- **Layer 3 - Codegen Window**: Window over LLVM IR for incremental codegen

Each layer maintains a sliding window of dirty regions. Roundabouts provide backpressure and pipelining, allowing layers to run concurrently. Changes propagate only through affected windows, enabling O(window) incremental rebuilds instead of O(file).

### 3. Master-Delta Registry
- **Master**: Immutable registry of definitions, types, and symbols. Stored as a content-addressed Merkle tree.
- **Delta**: A compact patch describing changes to the master. Deltas are chained and indexed.
- **Index**: A persistent inverted index for symbols, types, uses. Enables O(log n) lookup for completions, go-to-definition, refactoring.

Workflow:
```text
source edit -> parse delta -> type delta -> borrow delta -> codegen delta
master is never mutated in-place; new master = master + delta
```

## Syntax - Rust-like

```slid
// module with master registry annotation
master mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}

// delta file - changes to master
delta mod math {
    // adds a new variant without touching master
    pub fn sub(a: i32, b: i32) -> i32 {
        a - b
    }
}

// ownership
fn borrow_example(s: &str) -> usize {
    s.len()
}

// sliding window attribute for incremental compilation
#[window(size=4kb, slide=1kb)]
fn hot_path(x: Vec<i32>) -> i32 {
    x.iter().sum()
}
```

## Index for Speed
- Global `idx` database built from master + deltas
- Symbol table with versioned pointers
- Fast queries: `idx.find("add")`, `idx.uses_of(type_id)`
- Editor integration: instant completions from index, not re-parse

## Memory Model
- Master data is immutable and shared
- Delta patches reference master nodes by index
- Runtime uses copy-on-write via delta pointers

## Tooling
- `slidc` compiler with sliding window server
- `slid idx` builds/maintains index
- `slid delta` applies/reverts deltas
- IDE LSP uses index directly

## Next Steps
1. Define AST and IR for sliding windows
2. Design master-delta storage format
3. Prototype parser with windowed incremental parsing
4. Implement index schema

Want me to prototype a parser skeleton or generate a sample project structure?
