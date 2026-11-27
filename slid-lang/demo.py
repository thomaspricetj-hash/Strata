#!/usr/bin/env python3
"""
Demo of Slid prototype with Roundabout
"""
import sys
sys.path.insert(0, 'D:/program language/slid-lang')
from src.master_delta import Registry
from src.index import Index
from src.roundabout import Roundabout
from src.window import SlidingWindow
from pathlib import Path
import json

def demo():
    reg = Registry()
    reg.load_master(Path('D:/program language/slid-lang/master/math.slid'))
    reg.apply_delta(Path('D:/program language/slid-lang/delta/math_delta.slid'))
    
    print("=== Registry after master + delta ===")
    print(json.dumps(reg.dump(), indent=2))
    
    idx = Index()
    idx.build(reg)
    print("\n=== Index lookup for 'add' ===")
    print(json.dumps(idx.find('add'), indent=2))
    
    # Roundabout demo
    rb = Roundabout(size=8, name="parse->type")
    for i in range(5):
        rb.put({"window": i, "data": f"chunk_{i}"})
    print("\n=== Roundabout stats ===")
    print(rb.stats())
    print("Drained items:", rb.drain())

if __name__ == '__main__':
    demo()
