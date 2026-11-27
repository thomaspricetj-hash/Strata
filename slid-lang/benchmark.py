"""
Benchmark: Slid prototype vs naive full reparse
"""
import sys, time, random
sys.path.insert(0, 'D:/program language/slid-lang')
from src.parser import parse_source
from src.window import SlidingWindow

def generate_source(num_fns):
    lines = ["master mod bench {"]
    for i in range(num_fns):
        lines.append(f"    pub fn f{i}(a: i32, b: i32) -> i32 {{ a + b + {i} }}")
    lines.append("}")
    return "\n".join(lines)

def full_parse(src):
    return parse_source(src)

def incremental_parse(src, window, dirty_start, dirty_len=200):
    # simulate incremental parse using sliding window over dirty region
    dirty_end = dirty_start + dirty_len
    chunks = []
    for start, chunk in window.parse_incremental(src, (dirty_start, dirty_end)):
        chunks.append(chunk)
    # In real implementation we'd only reparse chunks
    # Here we just measure window iteration cost
    return chunks

def benchmark():
    sizes = [100, 1000, 5000, 10000]
    window = SlidingWindow(size=4096, slide=1024)
    print(f"{'Functions':>10} | {'Full parse ms':>14} | {'Window iter ms':>14} | {'Speedup':>8}")
    print("-"*60)
    for n in sizes:
        src = generate_source(n)
        # warm up
        full_parse(src)
        t0 = time.perf_counter()
        mods = full_parse(src)
        t1 = time.perf_counter()
        full_ms = (t1 - t0)*1000
        
        # simulate edit in middle
        dirty = len(src)//2
        t0 = time.perf_counter()
        chunks = incremental_parse(src, window, dirty)
        t1 = time.perf_counter()
        win_ms = (t1 - t0)*1000
        
        speedup = full_ms / win_ms if win_ms>0 else float('inf')
        print(f"{n:10d} | {full_ms:14.2f} | {win_ms:14.2f} | {speedup:8.2f}x")

if __name__ == '__main__':
    benchmark()
