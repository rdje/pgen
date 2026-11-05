#!/usr/bin/env python3
"""default_rows.py OLD NEW FILE... — do the rows holding a square / curly group read the same bytes in each default, and the same formals, under 1.0.10 and 1.0.11?
Renders each define's formals (name + default's atoms in source order, white space removed) and its macro text from both trees; prints every define that differs."""
import json, os, subprocess, sys, tempfile
SPELL = {"token_paste": "``", "stringize": '`"', "question": "?", "colon": ":", "comma": ","}
def s(v):
    if isinstance(v, str): return v
    if isinstance(v, list): return "".join(s(x) for x in v)
    return ""
def atom(a):
    k = a.get("kind")
    if k in ("paren_group", "square_group", "curly_group"):
        o, c = {"paren_group": "()", "square_group": "[]", "curly_group": "{}"}[k]
        return o + "".join(atom(x) for x in a.get("atoms", [])) + c
    if k in SPELL: return SPELL[k]
    return s(a.get("body"))
def default(f):
    d = f.get("default") or []
    if not d: return None
    # [ [trivia, "="], {atoms} | [] ]
    atoms = d[1].get("atoms", []) if len(d) > 1 and isinstance(d[1], dict) else []
    return "".join("".join(atom(a) for a in atoms).split())
def defines(items, out):
    for it in items:
        k, b = it.get("kind"), it.get("body") or {}
        if k == "define":
            frag = b.get("body") or {}
            frags = frag.get("fragments", []) if isinstance(frag, dict) else []
            out.append((s(b.get("name")).strip(), [(s(f.get("name")).strip(), default(f)) for f in b.get("formals", [])], [x.get("kind") for x in frags]))
        if k == "conditional":
            for br in [b.get("if_branch")] + (b.get("elsif_branches") or []) + ([b.get("else_branch")] if isinstance(b.get("else_branch"), dict) else []):
                if isinstance(br, dict): defines(br.get("items", []), out)
    return out
def read(probe, path):
    with tempfile.TemporaryDirectory(dir=os.environ.get("SHAPE_TMP", ".")) as d:
        o = os.path.join(d, "t.json")
        subprocess.run([probe, "--parse-dump-ast", "systemverilog_preprocessor", path, o, "--profile", "sv_2017"], check=True, capture_output=True)
        return defines(json.load(open(o, errors="surrogateescape"))["content"]["Json"]["items"], [])
old, new = sys.argv[1], sys.argv[2]; total = diff = 0
for path in sys.argv[3:]:
    a, b = read(old, path), read(new, path)
    assert len(a) == len(b), f"{path}: define count {len(a)} vs {len(b)}"
    total += len(a); moved = [(x, y) for x, y in zip(a, b) if x != y]; diff += len(moved)
    print(f"{path}: defines={len(a)} differ={len(moved)}")
    for x, y in moved[:6]:
        print("   OLD", str(x)[:300]); print("   NEW", str(y)[:300])
print(f"DEFAULT-ROWS: defines={total} differ={diff}")
