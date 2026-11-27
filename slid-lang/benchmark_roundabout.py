"""
Benchmark with Roundabout pipeline
Compare direct pipeline vs roundabout-decoupled pipeline
"""
import sys, time
sys.path.insert(0, 'D:/program language/slid-lang')
from src.window import SlidingWindow
from src.roundabout import Roundabout
from src.parser import parse_source

def generate_source(num_fns):
    lines = ["master mod bench {"]
    for i in range(num_fns):
        lines.append(f"    pub fn f{i}(a: i32, b: i32) -> i32 {{ a + b + {i} }}")
    lines.append("}")
    return "\n".join(lines)

def direct_pipeline(src, window):
    # parse windows directly, no buffering
    start = time.perf_counter()
    for start_idx, chunk in window.parse_incremental(src, (len(src)//2, len(src)//2+200)):
        # simulate tiny work
        pass
    return time.perf_counter() - start

def roundabout_pipeline(src, window, roundabouts):
    # simulate 3 layers with roundabouts
    start = time.perf_counter()
    # Layer0 produce
    for start_idx, chunk in window.parse_incremental(src, (len(src)//2, len(src)//2+200)):
        roundabouts[0].put(('parse', start_idx, chunk))
    # Layer1 consume produce
    for _ in range(10):
        item = roundabouts[0].get()
        if item is None:
            break
        roundabouts[1].put(('type', item))
    # Layer2 consume produce
    for _ in range(10):
        item = roundabouts[1].get()
        if item is None:
            break
        roundabouts[2].put(('borrow', item))
    # drain
    for rb in roundabouts:
        rb.drain()
    return time.perf_counter() - start

def benchmark():
    sizes = [100, 1000, 5000, 10000]
    window = SlidingWindow(size=4096, slide=1024)
    print(f"{'Functions':>10} | {'Direct ms':>12} | {'Roundabout ms':>15} | {'Overhead %':>10}")
    print("-"*60)
    for n in sizes:
        src = generate_source(n)
        # warm up
        direct_pipeline(src, window)
        t0 = time.perf_counter()
        direct_ms = direct_pipeline(src, window) * 1000
        
        rbs = [Roundabout(size=32, name=f"rb{i}") for i in range(3)]
        t0 = time.perf_counter()
        rb_ms = roundabout_pipeline(src, window, rbs) * 1000
        
        overhead = (rb_ms/direct_ms - 1)*100 if direct_ms>0 else 0
        print(f"{n:10d} | {direct_ms:12.3f} | {rb_ms:15.3f} | {overhead:10.1f}%")

if __name__ == '__main__':
    benchmark()
