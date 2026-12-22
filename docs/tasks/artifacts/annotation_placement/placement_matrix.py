#!/usr/bin/env python3
"""ANNOTATION-PLACEMENT.1: the (directive x placement) matrix, measured.

For every directive in rust/src/ast_pipeline/semantic_directive_registry.rs, one valid payload is written in each of
three placements on one base grammar, and compared with the base grammar without it:

  before   on its own line above `item`
  branch   at the start of `item`'s first alternative
  mid      inside that alternative, between "a" and `word`

Each cell is compared with a PLACEBO in the same placement, `@type: "x_type"`, a metadata directive. Any annotation on
`item` changes the generated source (the rule is no longer inlined), so the grammar without one is no baseline. The
placebos `@type`, `@category` and `@effect` give byte-identical output at each placement (measured 2026-12-22).

Each cell runs the debug ast_pipeline twice:
  --generate-parser --trace      the exit code, the generated source (sha256), the diagnostics it prints
  --generate-stimuli --count 20 --seed 1   the samples (sha256)

Verdicts:
  rejected     generation exits non-zero
  reaches      the generated source or the samples differ from the placebo's in the same placement
  warned       nothing differs, and a diagnostic code appears that the placebo does not print
  SILENT       nothing differs and nothing is said: the cell the director's rule forbids
A directive whose `before` cell is rejected or warned has no valid payload here; its other cells are not judged.

usage (from the repo root): python3 docs/tasks/artifacts/annotation_placement/placement_matrix.py [NAME ...]
Writes only under rust/target/annotation_placement/ (ignored). Prints one TSV row per cell, then the counts.
"""
import hashlib, os, re, subprocess, sys

REPO = os.getcwd()
B = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")
OUT = os.path.join(REPO, "rust", "target", "annotation_placement", "matrix")
REG = os.path.join(REPO, "rust", "src", "ast_pipeline", "semantic_directive_registry.rs")

# One payload per directive: a shipped grammar's first use where one exists (see the leaf), else the user guide's form.
PAYLOAD = {
    "transform": "str::parse::<usize>().unwrap_or(1)",
    "type": '"x_type"', "category": '"x_category"', "effect": '"x_effect"', "deprecated": "true",
    "sample": '"ab"', "precedence": "[1, 9]", "associativity": "right", "priority": "[1, 9]", "weight": "[1, 9]",
    "operator_levels": '["left: plus"]', "branch_policy": "priority_first",
    "recover": "true", "recover_budget": "2", "recover_parse_budget": "2", "recover_global_budget": "2",
    "sync": '[";"]', "panic_until": '["}"]',
    "range": "0..255", "enum": '["aa", "bb"]', "regex": '"^a"', "len": "[1, 3]",
    "constraint": '"$1 != $2"', "requires": '["$1"]', "implies": '"$1 => $2"',
    "token_class": "upper", "charset": "[a-f]", "pattern": "^ab$",
    "coverage_target": "4", "critical_path": "true", "invalid_case": "true", "negative": "true",
    "seed_group": '"stable.expr"', "deterministic_group": "true",
    "profiles": '["p_one", "p_two"]',
    "emit_fact": "{ kind: x_fact, name: x }", "open_scope": "{ kind: x_scope }", "close_scope": "{ kind: x_scope }",
    "predicate": "{ name: fact_count_at_least, args: [x_fact, 0], phase: pre }",
    "gen_emit_fact": "{ kind: x_gen_fact, name: x }",
    "gen_predicate": "{ name: fact_count_at_least, args: [x_gen_fact, 0], phase: pre }",
    "literal": '"ab"', "example": '"ab"',
    "whitespace_sensitive": "{ regex_tokens: true, trailing: true }",
    "whitespace_characters": '["space", "horizontal_tab", "line_feed", "carriage_return", "form_feed"]',
    "comments": '[ { open: "//" } ]', "character_spellings": '[ { open: "\\\\t", value: 9 } ]',
    "source_encoding": '["utf_8"]', "default_profile": "p_one", "entry": "true",
    "profile_alias": '{ "default": p_one }', "profile_includes": "{ p_two: p_one }",
    "tree_measure": "{ name: x_measure, at: item, otherwise: 1, longest: 9, longest_if_varies: 4, alternatives_read: 9, numbered_by: x_fact, rows: [{ when: { k: x }, alternatives: k, bounded: true, target: true }] }",
    "quantified_separator": '{ insert: "\\n", satisfied_by: ["\\n"] }',
    "refusal": '{ code: "x_refusal", clause: "x" }', "witness": '"ab"',
}

# A directive that needs a companion to be valid gets it above `item`, in its cells AND in its own placebo.
COMPANION = {
    "recover_budget": ["@recover: true"], "recover_parse_budget": ["@recover: true"],
    "recover_global_budget": ["@recover: true"], "sync": ["@recover: true"], "panic_until": ["@recover: true"],
    "requires": ['@constraint: "$1 != $2"'], "implies": ['@constraint: "$1 != $2"'],
    "critical_path": ["@coverage_target: 4"], "negative": ["@invalid_case: true"],
    "seed_group": ["@deterministic_group: true"],
    "profile_alias": ['@profiles: ["p_one", "p_two"]'], "profile_includes": ['@profiles: ["p_one", "p_two"]'],
    "default_profile": ['@profiles: ["p_one", "p_two"]'],
}
# Directives measured elsewhere, or meaningful on another rule shape only.
ELSEWHERE = {
    "entry": "QUANT-PLUS-ITER Step A: inline @entry is an error naming the placement (branch-start and mid-sequence)",
    "operator_levels": "acts on a left-recursive rule only; its refusals are ENGINE-UNIVERSAL-SERVICES.193",
    "tree_measure": "a grammar table refused at load until complete and asked by a rule (tree_measure_holds); each "
                    "refusal names what is missing (measured 2026-12-22: longest, longest_if_varies, a bounded row, an asker)",
}

def grammar(before="", branch="", mid="", companion=()):
    # `item`'s first alternative holds a regex atom, so the token-steering directives have one to steer.
    lines = list(companion) + ([before] if before else [])
    return ("@entry: true\ntop := item+\n" + "".join(l + "\n" for l in lines)
            + f'item := {branch + " " if branch else ""}"a" {mid + " " if mid else ""}/[a-z]+/ -> {{k: $2}} | "b" word\n'
            + "word := /[a-z]+/\n")

def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()[:12] if os.path.exists(path) else "-"

def run(tag, text):
    d = os.path.join(OUT, tag); os.makedirs(d, exist_ok=True)
    g = os.path.join(d, "g.ebnf"); open(g, "w", encoding="utf-8").write(text)
    rs, st = os.path.join(d, "p.rs"), os.path.join(d, "s.txt")
    for f in (rs, st):
        if os.path.exists(f): os.remove(f)
    env = dict(os.environ); env.pop("PGEN_STRICT_ANNOTATION_VALIDATION", None); env.pop("CI", None)
    p = subprocess.run([B, g, "--generate-parser", "--trace", "-o", rs], capture_output=True, text=True, env=env, timeout=600)
    out = p.stdout + p.stderr
    diags = set(re.findall(r"\b([EW]_(?:GRAM|SEM|RET)_[A-Z_]+)\b", out))
    err = next((l.strip() for l in out.splitlines() if l.startswith("Error") or "panicked" in l), "")
    if p.returncode == 0:
        subprocess.run([B, g, "--generate-stimuli", "--count", "20", "--seed", "1", "--output", st],
                       capture_output=True, text=True, env=env, timeout=600)
    caused = ""
    m = re.search(r"Caused by:\s*\n\s*(.+)", out)
    if m: caused = m.group(1).strip()
    return {"rc": p.returncode, "parser": sha(rs), "stimuli": sha(st), "diags": diags, "err": (err + " " + caused).strip()}

def main(only):
    reg = open(REG, encoding="utf-8").read()
    specs = re.findall(r'SemanticDirectiveSpec \{\s*name: "([a-z_]+)",\s*capability: SemanticDirectiveCapability::([A-Za-z]+)', reg)
    placebos = {}
    def placebo_for(name, place):
        comp = tuple(COMPANION.get(name, ()))
        key = (comp, place)
        if key not in placebos:
            tag = f"placebo.{place}" + (f".{name}" if comp else "")
            placebos[key] = run(tag, grammar(companion=comp, **{place: '@type: "x_type"'}))
            assert placebos[key]["rc"] == 0, (key, placebos[key])
        return placebos[key]
    counts = {}
    print("directive\tcapability\tplacement\tverdict\tdetail")
    for name, cap in specs:
        if only and name not in only: continue
        if name in ("type", "category", "effect"):
            print(f"{name}\t{cap}\t-\tplacebo\tmetadata: byte-identical to @type at every placement"); continue
        if name in ELSEWHERE:
            print(f"{name}\t{cap}\t-\tmeasured elsewhere\t{ELSEWHERE[name]}"); continue
        if name not in PAYLOAD:
            print(f"{name}\t{cap}\t-\tNO PAYLOAD\t"); continue
        d = f"@{name}: {PAYLOAD[name]}"
        valid = True
        for place in ("before", "branch", "mid"):
            comp = tuple(COMPANION.get(name, ()))
            r = run(f"{name}.{place}", grammar(companion=comp, **{place: d}))
            base = placebo_for(name, place)
            new = sorted(r["diags"] - base["diags"])
            if r["rc"] != 0:
                v, detail = "rejected", r["err"][:200]
            elif r["parser"] != base["parser"] or r["stimuli"] != base["stimuli"]:
                which = [k for k in ("parser", "stimuli") if r[k] != base[k]]
                v, detail = "reaches", "+".join(which) + (f" warns {new}" if new else "")
            elif new:
                v, detail = "warned", " ".join(new)
            else:
                v, detail = "SILENT", ""
            if place == "before" and v in ("rejected", "warned"):
                valid = False
            if place != "before" and not valid:
                v, detail = "not judged", "the before cell has no valid payload: " + v + " " + detail
            counts[(place, v)] = counts.get((place, v), 0) + 1
            print(f"{name}\t{cap}\t{place}\t{v}\t{detail}")
            sys.stdout.flush()
    print("COUNTS " + " ".join(f"{p}:{v}={n}" for (p, v), n in sorted(counts.items())))

if __name__ == "__main__":
    main(set(sys.argv[1:]))
