"""
Index for fast symbol lookup.
"""

from collections import defaultdict

class Index:
    def __init__(self):
        self.sym_to_loc = defaultdict(list)
        self.module_index = {}

    def build(self, registry):
        dump = registry.dump()
        for mod, fns in dump.items():
            self.module_index[mod] = list(fns.keys())
            for fn_name in fns.keys():
                self.sym_to_loc[fn_name].append({'module': mod, 'kind': 'fn', 'name': fn_name})

    def find(self, symbol: str):
        return self.sym_to_loc.get(symbol, [])

    def uses_of(self, module: str):
        return self.module_index.get(module, [])
