"""
Simple parser for Slid language.
Supports:
  master mod <name> { ... }
  delta mod <name> { ... }
  pub fn <name>(params) -> type { body }
"""

import re
from dataclasses import dataclass
from typing import List, Dict

@dataclass
class Param:
    name: str
    typ: str

@dataclass
class Function:
    name: str
    params: List[Param]
    ret: str
    body: str
    pub: bool

@dataclass
class Module:
    kind: str  # 'master' or 'delta'
    name: str
    functions: List[Function]

FN_RE = re.compile(
    r'pub\s+fn\s+(\w+)\s*\(([^)]*)\)\s*->\s*([\w\s]+)\s*\{([^}]*)\}',
    re.MULTILINE | re.DOTALL
)

MOD_RE = re.compile(
    r'(master|delta)\s+mod\s+(\w+)\s*\{(.+)\}',
    re.MULTILINE | re.DOTALL
)

def parse_params(s: str) -> List[Param]:
    params = []
    for part in s.split(','):
        part = part.strip()
        if not part:
            continue
        m = re.match(r'(\w+)\s*:\s*(\w+)', part)
        if m:
            params.append(Param(m.group(1), m.group(2)))
    return params

def parse_source(src: str) -> List[Module]:
    modules = []
    for m in MOD_RE.finditer(src):
        kind, name, body = m.group(1), m.group(2), m.group(3)
        funcs = []
        for fm in FN_RE.finditer(body):
            fname = fm.group(1)
            params = parse_params(fm.group(2))
            ret = fm.group(3).strip()
            body_text = fm.group(4).strip()
            funcs.append(Function(fname, params, ret, body_text, pub=True))
        modules.append(Module(kind, name, funcs))
    return modules
