#!/usr/bin/env python3
import os, time, tempfile, subprocess
from pathlib import Path

def generate_rust(num_fns, out_path):
    lines = ["pub mod bench {"]
    for i in range(num_fns):
        lines.append(f"    pub fn f{i}(a: i32, b: i32) -> i32 {{ a + b + {i} }}")
    lines.append("}\nfn main() {}")
    out_path.write_text("\n".join(lines))

def time_rustc(src_path):
    t0 = time.perf_counter()
    # compile to temp binary
    out = tempfile.mktemp(suffix=".exe")
    subprocess.run(["rustc", str(src_path), "-o", out, "--crate-type", "bin"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    t1 = time.perf_counter()
    os.remove(out)
    return (t1 - t0)*1000

def main():
    tmp = Path(tempfile.mkdtemp())
    sizes = [100, 1000, 5000, 10000]
    print(f"{'Functions':>10} | {'rustc ms':>10}")
    print("-"*30)
    for n in sizes:
        p = tmp/f"bench_{n}.rs"
        generate_rust(n, p)
        ms = time_rustc(p)
        print(f"{n:10d} | {ms:10.2f}")
    # cleanup
    import shutil
    shutil.rmtree(tmp)

if __name__ == "__main__":
    main()
