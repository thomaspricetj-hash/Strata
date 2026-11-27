"""
Master-Delta registry.
Master is immutable. Deltas are applied to produce a view.
"""

import json
from pathlib import Path
from src.parser import Module

class Registry:
    def __init__(self):
        self.master = {}  # module_name -> {fn_name: Function}
        self.deltas = []  # list of applied deltas

    def load_master(self, path: Path):
        src = path.read_text(encoding='utf-8')
        from src.parser import parse_source
        mods = parse_source(src)
        for mod in mods:
            if mod.kind != 'master':
                continue
            self.master.setdefault(mod.name, {})
            for fn in mod.functions:
                self.master[mod.name][fn.name] = fn
        return self

    def apply_delta(self, path: Path):
        src = path.read_text(encoding='utf-8')
        from src.parser import parse_source
        mods = parse_source(src)
        for mod in mods:
            if mod.kind != 'delta':
                continue
            # copy-on-write view
            view = dict(self.master.get(mod.name, {}))
            for fn in mod.functions:
                view[fn.name] = fn
            self.master[mod.name] = view
            self.deltas.append({'module': mod.name, 'file': str(path), 'fns': [f.name for f in mod.functions]})
        return self

    def get_module(self, name: str):
        return self.master.get(name, {})

    def dump(self):
        out = {}
        for mod, fns in self.master.items():
            out[mod] = {n: {'params': [(p.name, p.typ) for p in f.params],
                            'ret': f.ret,
                            'body': f.body}
                        for n, f in fns.items()}
        return out
