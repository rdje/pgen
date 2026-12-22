#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.189 census: where an inline group's alternative meets its rule's branch template.

Both backends look a template up by (rule, alternative index) for EVERY Or in a rule, so the alternative i of an Or
nested inside rule R takes R's branch template i. Only R's own top-level Or should. This lists, per grammar, each
inline Or and the alternative indices that meet a non-null template of their rule.

usage: c189_inline_or_census.py GRAMMAR.ebnf [...]   (from the repo root)
  Reads the gen-AST of the parser path: the debug ast_pipeline, --generate-parser --dump-gen-ast, under
  scripts/run_with_memory_guard.sh (budget PGEN_C189_BUDGET_MB, default 4096). Writes only under
  rust/target/eus189/ (ignored). Prints one line per hit, then a summary line per grammar with the peak memory
  that /usr/bin/time -l reports.
"""
import json, os, re, subprocess, sys

REPO = os.getcwd()
B = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")
OUT = os.path.join(REPO, "rust", "target", "eus189")
BUDGET = os.environ.get("PGEN_C189_BUDGET_MB", "4096")

def ors(node, path, top, found):
    """Collect every Or below `node`; `top` is True while only single-child wrappers lie above it."""
    if isinstance(node, dict):
        for kind, body in node.items():
            if kind == "Or" and isinstance(body, dict):
                alts = body.get("alternatives", [])
                if not top:
                    found.append((path, len(alts)))
                for i, a in enumerate(alts):
                    ors(a, path + [f"Or[{i}]"], False, found)
            elif kind == "Sequence" and isinstance(body, dict):
                els = body.get("elements", [])
                for i, e in enumerate(els):
                    ors(e, path + [f"Seq[{i}]"], top and len(els) == 1, found)
            else:
                ors(body, path + [kind], top and kind in ("Group",), found)
    elif isinstance(node, list):
        for i, x in enumerate(node):
            ors(x, path + [str(i)], False, found)

def census(g):
    name = os.path.splitext(os.path.basename(g))[0]
    os.makedirs(OUT, exist_ok=True)
    gen = os.path.join(OUT, f"{name}.gen.json"); rs = os.path.join(OUT, f"{name}.rs")
    tl = os.path.join(OUT, f"{name}.time.log"); gl = os.path.join(OUT, f"{name}.guard.log")
    for f in (gen, rs):
        if os.path.exists(f): os.remove(f)
    cmd = ["bash", "scripts/run_with_memory_guard.sh", "--budget-mb", BUDGET, "--timeout-s", "1800", "--log", gl, "--",
           "/usr/bin/time", "-l", "-o", tl, B, g, "--generate-parser", "-o", rs, "--dump-gen-ast", gen]
    r = subprocess.run(cmd, capture_output=True, text=True)
    peak = "?"
    if os.path.exists(tl):
        m = re.search(r"(\d+)\s+maximum resident set size", open(tl).read())
        if m: peak = f"{int(m.group(1)) // (1024 * 1024)}MB"
    if r.returncode != 0 or not os.path.exists(gen):
        print(f"{name}: LOAD FAILED rc={r.returncode} peak={peak} {(r.stderr or r.stdout).strip().splitlines()[-1:]}")
        return
    d = json.load(open(gen))
    tree = d["grammar_tree"]; bra = d["annotations"].get("branch_return_annotations", {})
    hits = 0; rules_hit = set(); inline_total = 0
    for rule, body in tree.items():
        found = []; ors(body, [], True, found)
        inline_total += len(found)
        templates = bra.get(rule) or []
        for path, n in found:
            idx = [i for i in range(n) if i < len(templates) and templates[i] is not None]
            if idx:
                hits += len(idx); rules_hit.add(rule)
                shown = "; ".join(f"{i}:{templates[i].get('annotation_content', '')[:60]}" for i in idx)
                print(f"{name}\t{rule}\t{'/'.join(path)}\talts={n}\tmeets={idx}\t{shown}")
    os.remove(rs)
    print(f"SUMMARY {name}: rules={len(tree)} inline_ors={inline_total} rules_hit={len(rules_hit)} alternative_hits={hits} peak={peak}")

if __name__ == "__main__":
    for g in sys.argv[1:]:
        census(g)
