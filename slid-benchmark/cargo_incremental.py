#!/usr/bin/env python3
import tempfile, subprocess, time, os
from pathlib import Path
import shutil

def write_cargo_project(tmp, n):
    cargo_toml = tmp / "Cargo.toml"
    cargo_toml.write_text('[package]\nname="bench"\nversion="0.1.0"\nedition="2021"\n')
    src = tmp / "src"
    src.mkdir()
    lib_rs = src / "lib.rs"
    lines = ["pub mod bench {"]
    for i in range(n):
        lines.append(f"    pub fn f{i}(a: i32, b: i32) -> i32 {{ a + b + {i} }}")
    lines.append("}")
    lib_rs.write_text("\n".join(lines))

def cargo_check_time(tmp):
    # warm up
    subprocess.run(["cargo", "check"], cwd=tmp, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    t0 = time.perf_counter()
    subprocess.run(["cargo", "check"], cwd=tmp, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    t1 = time.perf_counter()
    return (t1 - t0) * 1000

def main():
    tmp = Path(tempfile.mkdtemp())
    try:
        for n in [500, 1000, 2000]:
            proj = tmp / f"proj_{n}"
            proj.mkdir()
            write_cargo_project(proj, n)
            # touch one file to force incremental
            (proj / "src" / "lib.rs").write_text((proj / "src" / "lib.rs").read_text().replace("a + b + 0", "a + b + 9999"))
            t = cargo_check_time(proj)
            print(f"cargo check incremental {n} fns: {t:.2f} ms")
    finally:
        shutil.rmtree(tmp)

if __name__ == "__main__":
    main()
