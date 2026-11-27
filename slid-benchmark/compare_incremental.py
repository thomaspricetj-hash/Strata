#!/usr/bin/env python3
import tempfile, subprocess, time
from pathlib import Path
import shutil

def write_slid(tmp, n):
    p = tmp / "main.slid"
    lines = ["master mod bench {"]
    for i in range(n):
        lines.append(f"    pub fn f{i}(a: i32, b: i32) -> i32 {{ a + b + {i} }}")
    lines.append("}")
    p.write_text("\n".join(lines))
    return p

def write_cargo(tmp, n):
    (tmp / "Cargo.toml").write_text('[package]\nname="bench"\nversion="0.1.0"\nedition="2021"\n')
    src = tmp / "src"
    src.mkdir()
    lib = src / "lib.rs"
    lines = ["pub mod bench {"]
    for i in range(n):
        lines.append(f"    pub fn f{i}(a: i32, b: i32) -> i32 {{ a + b + {i} }}")
    lines.append("}")
    lib.write_text("\n".join(lines))

def time_slid(tmp):
    slid_bin = Path("D:/program language/slid-compiler/target/release/slid_compiler")
    t0 = time.perf_counter()
    subprocess.run([str(slid_bin), "check", "--file", str(tmp / "main.slid"), "--incremental", "--dirty-start", "1000", "--dirty-len", "200"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    t1 = time.perf_counter()
    return (t1 - t0) * 1000

def time_cargo(tmp):
    subprocess.run(["cargo", "check"], cwd=tmp, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    t0 = time.perf_counter()
    subprocess.run(["cargo", "check"], cwd=tmp, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    t1 = time.perf_counter()
    return (t1 - t0) * 1000

def main():
    tmp = Path(tempfile.mkdtemp())
    try:
        for n in [500, 1000, 2000]:
            # Slid
            slid_dir = tmp / f"slid_{n}"
            slid_dir.mkdir()
            write_slid(slid_dir, n)
            t_slid = time_slid(slid_dir)
            # Cargo
            cargo_dir = tmp / f"cargo_{n}"
            cargo_dir.mkdir()
            write_cargo(cargo_dir, n)
            t_cargo = time_cargo(cargo_dir)
            print(f"n={n} | slid incremental={t_slid:.2f}ms | cargo check incremental={t_cargo:.2f}ms | speedup={t_cargo/t_slid:.1f}x")
    finally:
        shutil.rmtree(tmp)

if __name__ == "__main__":
    main()
