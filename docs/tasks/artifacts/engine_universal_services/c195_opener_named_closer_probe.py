#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.195: a closer that repeats what its opener chose, many times in one parse.

The cases are GRAMORPH's `upstream-bug-reports/pgen/repeated-opener-closer/cases.tsv` (gramorph commit 94cb118dd),
19 Lua chunks of long comments and spaces, each verdict checked by GRAMORPH with Lua 5.4.9; copied here so the probe
needs nothing outside this repository. `\\n` in a case stands for a line break.

The grammar is the lexical-scope idiom of the platform book's *The Semantic Store* (`visibility: lexical`,
ENGINE-UNIVERSAL-SERVICES.89): the opener opens a scope and emits the level into it, the body stops at a closer whose
level is a fact of the open scope, and the closer closes the scope. The control is the same grammar with the kind's
visibility `store`, the monotone store of the quantifiers page's idiom 2.

usage (from the repo root): python3 docs/tasks/artifacts/engine_universal_services/c195_opener_named_closer_probe.py
Reads with the interpreter of the debug ast_pipeline (run); writes only under rust/target/opener_closer/ (ignored).
Exits 1 if the lexical grammar disagrees with a case.
"""
import os, re, subprocess, sys

REPO = os.getcwd()
B = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")
OUT = os.path.join(REPO, "rust", "target", "opener_closer")

CASES = """accept	--[[a]]
accept	--[=[a]=]
accept	--[==[a]==]
accept	--[=================[a]=================]
accept	--[=[a]=] --[==[b]==]
accept	--[==[b]==] --[=[a]=]
accept	--[=[a]=] --[=[b]=]
accept	--[=[a]=] --[[b]] --[==[c]==] --[=[d]=]
accept	--[==[ ]] ]=] ]==]
accept	--[[ ]=] ]==] ]]
accept	--[=[\\n]==]\\n]=]
accept	--[==[a]==] --[=[ ]==] ]=]
reject	--[[a
reject	--[=[a]==]
reject	--[==[a]=]
reject	--[=[a]=] --[==[b]=]
reject	--[==[a]==] --[=[b]==]
reject	--[=[a]=] --[==[b
reject	--[[a]] --[=[b]]
"""

GRAMMAR = """@fact_kind: { name: lb_level, attributes: [family], visibility: VISIBILITY, description: "The level of the long bracket open here." }
@whitespace_sensitive: true
@entry: true
chunk := sp* (comment sp*)*
sp := /[ \\n]/
comment := lb_open lb_level lb_body lb_end
@open_scope: { kind: lb }
lb_open := "--["
@emit_fact: { kind: lb_level, name: $body, family: d }
lb_level := /=*/ "[" -> { body: $1 }
lb_body := (!lb_close builtin_any_char)*
@close_scope: { kind: lb }
lb_end := lb_close
@predicate: { name: has_fact, args: [lb_level, $body], phase: post }
lb_close := "]" /=*/ "]" -> { body: $2 }
"""


def verdicts(visibility):
    d = os.path.join(OUT, visibility)
    os.makedirs(d, exist_ok=True)
    g = os.path.join(d, "long_brackets.ebnf")
    with open(g, "w", encoding="utf-8") as f:
        f.write(GRAMMAR.replace("VISIBILITY", visibility))
    rows = []
    for n, line in enumerate(CASES.strip().splitlines(), 1):
        want, text = line.split("\t", 1)
        i = os.path.join(d, f"case{n:02d}.lua")
        with open(i, "w", encoding="utf-8") as f:
            f.write(text.replace("\\n", "\n"))
        p = subprocess.run([B, g, "--interpret-entry-rule", "chunk", "--interpret-parse", i],
                           capture_output=True, text=True, timeout=300, errors="replace")
        m = re.search(r"^INTERPRET-PARSE: .*?accepted=(true|false)", p.stdout + p.stderr, re.M)
        got = "none" if m is None else ("accept" if m.group(1) == "true" else "reject")
        rows.append((n, text, want, got, p.returncode))
    return rows


def main():
    lexical, store = verdicts("lexical"), verdicts("store")
    print("case\ttext\tLua (GRAMORPH)\tlexical\tstore (control)")
    for (n, text, want, got, _), (_, _, _, sgot, _) in zip(lexical, store):
        print(f"{n}\t{text}\t{want}\t{got}{'' if got == want else ' DISAGREES'}\t{sgot}{'' if sgot == want else ' DISAGREES'}")
    bad = sum(got != want for _, _, want, got, _ in lexical)
    sbad = sum(got != want for _, _, want, got, _ in store)
    print(f"lexical: {bad} of {len(lexical)} disagree; store: {sbad} of {len(store)} disagree")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
