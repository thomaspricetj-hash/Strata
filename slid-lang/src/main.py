"""
CLI entrypoint for Slid prototype.
"""

import argparse
import sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from src.master_delta import Registry
from src.index import Index
from src.window import SlidingWindow
from src.parser import parse_source

def cmd_parse(path):
    src = Path(path).read_text()
    mods = parse_source(src)
    print(json.dumps([{'kind': m.kind, 'name': m.name, 'fns': [f.name for f in m.functions]} for m in mods], indent=2))

def cmd_build_idx(master_dir, delta_dir):
    reg = Registry()
    for p in Path(master_dir).glob('*.slid'):
        reg.load_master(p)
    for p in Path(delta_dir).glob('*.slid'):
        reg.apply_delta(p)
    idx = Index()
    idx.build(reg)
    print(json.dumps(idx.sym_to_loc, indent=2))
    return reg, idx

def cmd_query(idx, symbol):
    res = idx.find(symbol)
    print(json.dumps(res, indent=2))

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--parse', type=str)
    ap.add_argument('--build-idx', nargs=2, metavar=('MASTER_DIR','DELTA_DIR'))
    ap.add_argument('--query', type=str)
    args = ap.parse_args()

    if args.parse:
        cmd_parse(args.parse)
    elif args.build_idx:
        reg, idx = cmd_build_idx(args.build_idx[0], args.build_idx[1])
        print("\nRegistry dump:")
        print(json.dumps(reg.dump(), indent=2))
    elif args.query:
        # build default
        reg, idx = cmd_build_idx('master', 'delta')
        cmd_query(idx, args.query)
    else:
        print("Use --parse, --build-idx, or --query")

if __name__ == '__main__':
    main()
