#!/usr/bin/env python3
"""List rules whose body has no top-level `|` (one alternative) and carry a predicate the engine drops (2026-12-23):
  branch  - a `phase: branch` predicate, wherever it is written;
  inline  - a predicate written at the start of the body, after `:=`, in any phase.

A text scan of an EBNF grammar: a rule starts at column 0 with `name :=`; its text runs to the next column-0 line.
Strings, `#`/`//` comments and `{ ... }` / `( ... )` / `[ ... ]` nesting are skipped when looking for a top-level `|`.
Usage: python3 docs/tasks/artifacts/engine_universal_services/eus202_single_alt_predicate/census.py grammars/*.ebnf
(ENGINE-UNIVERSAL-SERVICES.202; 2026-12-23: 0 rules in the 18 tracked grammars, 1 in the SystemVerilog 1.0.257 candidate g_final3.)
"""
import re, sys

RULE = re.compile(r"^([A-Za-z_][A-Za-z_0-9]*)\s*:=")


def rules(text):
    """(name, annotations written on the lines above the rule, body after `:=`)."""
    lines = text.split("\n")
    cur, above = None, []
    for ln in lines:
        m = RULE.match(ln)
        if m:
            if cur:
                yield cur
            cur = [m.group(1), "\n".join(above), ln[m.end():]]
            above = []
        elif cur is not None and (ln.startswith((" ", "\t")) or not ln.strip()):
            cur[2] += "\n" + ln
        else:
            if cur:
                yield cur
            cur = None
            if ln.startswith("@"):
                above.append(ln)
            elif not ln.startswith(("#", "//")):
                above = []
    if cur:
        yield cur


def strip(body):
    out, i, n = [], 0, len(body)
    while i < n:
        c = body[i]
        if c == '"' or c == "'":
            q = c; i += 1
            while i < n and body[i] != q:
                i += 2 if body[i] == "\\" else 1
            i += 1; out.append(" "); continue
        if c == "#" or body.startswith("//", i):
            while i < n and body[i] != "\n":
                i += 1
            continue
        out.append(c); i += 1
    return "".join(out)


def top_level_bar(body):
    depth = 0
    for c in body:
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "|" and depth == 0:
            return True
    return False


LEAD = re.compile(r'\s*@([a-z_]+):\s*(\{[^{}]*\}|"[^"]*"|\[[^\]]*\]|[^\s]+)')


def leading_annotations(body):
    names, i = [], 0
    while True:
        m = LEAD.match(body, i)
        if not m:
            return names
        names.append(m.group(1)); i = m.end()


def main():
    total = 0
    for path in sys.argv[1:]:
        text = open(path, encoding="utf-8").read()
        hits = []
        for name, above, body in rules(text):
            b = strip(body)
            if top_level_bar(b):
                continue
            why = []
            if "phase: branch" in b or "phase: branch" in strip(above):
                why.append("branch")
            if "predicate" in leading_annotations(body):
                why.append("inline")
            if why:
                hits.append(f"{name} ({', '.join(why)})")
        total += len(hits)
        print(f"{path}: {len(hits)}" + ("".join(f"\n  {h}" for h in hits)))
    print(f"TOTAL {total}")


if __name__ == "__main__":
    main()
