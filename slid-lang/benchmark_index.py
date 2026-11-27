"""
Benchmark index vs linear scan
"""
import sys, time, random
sys.path.insert(0, 'D:/program language/slid-lang')
from src.master_delta import Registry
from src.index import Index
from pathlib import Path
import tempfile, os

def make_registry(num_mods, fns_per_mod):
    reg = Registry()
    # generate in-memory modules
    # We'll just simulate via direct master dict
    for m in range(num_mods):
        mod_name = f"mod{m}"
        # create fake functions
        # Use registry.dump structure
        # For speed we directly populate master
        pass
    return reg

def benchmark_index():
    # Build a large registry
    reg = Registry()
    # create temp files
    tmpdir = tempfile.mkdtemp()
    master_dir = Path(tmpdir)/'master'
    master_dir.mkdir()
    for m in range(100):
        p = master_dir/f"mod{m}.slid"
        mod_name = f"mod{m}"
        lines = ["master mod " + mod_name + " {"] 
        for i in range(100):
            lines.append(f"    pub fn f{i}(a:i32)->i32{{a}}")
        lines.append("}")
        p.write_text("\n".join(lines))
        reg.load_master(p)
    
    # Build index
    t0 = time.perf_counter()
    idx = Index()
    idx.build(reg)
    t1 = time.perf_counter()
    build_ms = (t1-t0)*1000
    
    # Index lookup
    t0 = time.perf_counter()
    for _ in range(10000):
        idx.find('f50')
    t1 = time.perf_counter()
    idx_ms = (t1-t0)*1000
    
    # Linear scan
    dump = reg.dump()
    t0 = time.perf_counter()
    for _ in range(10000):
        found = None
        for mod,fns in dump.items():
            if 'f50' in fns:
                found = mod
                break
    t1 = time.perf_counter()
    lin_ms = (t1-t0)*1000
    
    print(f"Registry modules: 100, functions per module: 100, total ~10k")
    print(f"Index build: {build_ms:.2f} ms")
    print(f"10k index lookups: {idx_ms:.2f} ms  ~{idx_ms/10000*1e6:.2f} µs per lookup")
    print(f"10k linear scans: {lin_ms:.2f} ms  ~{lin_ms/10000*1e6:.2f} µs per lookup")
    print(f"Speedup: {lin_ms/idx_ms:.1f}x")
    # cleanup
    import shutil
    shutil.rmtree(tmpdir)

if __name__ == '__main__':
    benchmark_index()
