#!/usr/bin/env python3
"""ANNOTATION-CONTRACT and ENGINE-UNIVERSAL-SERVICES.192, .194, .195: every minimal case on BOTH backends.

For each case (a grammar, its entry rule, its inputs) and each input, the library interpreter (`interpret_parse`) and
the compiled generated parser (`compile_and_parse`, the parse harness) are each asked for the verdict and the typed
tree; a line per input says whether the two are the same. A grammar that both refuse at load or generation counts as
"both refused", not as a difference.

The cases: GRAMORPH's points 1 to 12 (`point_cases.py`), the minor points (`minor_probe.py`), the tie table, the
labeled-element answer, the relational directives of `.192`, the dialect rows of `.194`
(`../engine_universal_services/c194_regex_terminal_probe.py`), the 19 Lua cases of `.195`
(`../engine_universal_services/c195_opener_named_closer_probe.py`) and the number rows of `.15` (`number_probe.py`).

usage (from the repo root; needs `rust/target/debug/ast_pipeline` built):
    python3 docs/tasks/artifacts/annotation_contract/both_backends.py [CASE-PREFIX ...]
It writes a small tool crate, its build and every case under rust/target/annotation_contract/both_backends/
(ignored). Two knobs reuse warm build caches: PGEN_BOTH_TARGET (the tool's CARGO_TARGET_DIR) and PGEN_BOTH_HARNESS (the
parse harness's shared work directory). Exits 1 if an input differs that EXPECTED_DIFFER does not name.
"""
import collections, importlib.util, os, re, subprocess, sys

REPO = os.getcwd()
HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.path.join(REPO, "rust", "target", "annotation_contract", "both_backends")
AST = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")

TOOL_MAIN = r'''//! Both backends' typed trees for one grammar and its inputs (written by both_backends.py).
//! Usage: both-backends GRAMMAR ENTRY HARNESS-DIR AST-PIPELINE INPUT-FILE...
//! One line per input and backend: `name<TAB>backend<TAB>accepted=..|error<TAB>tree|message`, then `name<TAB>same<TAB>yes|no`.
use pgen::parse_harness::{CompileAndParseOptions, compile_and_parse};
use pgen::parse_harness_interpreter::{InterpretOptions, interpret_parse};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let grammar = PathBuf::from(&args[1]);
    let entry = args[2].clone();
    let gen_opts = CompileAndParseOptions {
        entry_rule: Some(entry.clone()),
        ast_pipeline_bin: Some(PathBuf::from(&args[4])),
        workdir: Some(PathBuf::from(&args[3])),
        ..CompileAndParseOptions::default()
    };
    let int_opts = InterpretOptions { entry_rule: Some(entry.clone()), ..InterpretOptions::default() };
    for file in &args[5..] {
        let input = std::fs::read_to_string(Path::new(file)).expect("input");
        let name = Path::new(file).file_name().unwrap().to_string_lossy().to_string();
        let show = |label: &str, r: Result<(bool, Option<serde_json::Value>), String>| -> Option<String> {
            match r {
                Ok((accepted, tree)) => {
                    let t = tree.map(|t| t.to_string());
                    println!("{name}\t{label}\taccepted={accepted}\t{}", t.clone().unwrap_or_else(|| "-".into()));
                    Some(format!("{accepted}{}", t.unwrap_or_default()))
                }
                Err(e) => {
                    println!("{name}\t{label}\terror\t{}", e.replace('\n', " "));
                    None
                }
            }
        };
        let i = show(
            "interp",
            interpret_parse(&grammar, &input, &int_opts).map(|mut o| (o.accepted, o.ast_json.take())).map_err(|e| format!("{e}")),
        );
        let g = show(
            "gen",
            compile_and_parse(&grammar, &input, &gen_opts).map(|mut o| (o.accepted, o.ast_json.take())).map_err(|e| format!("{e}")),
        );
        println!("{name}\tsame\t{}", if i.is_some() && i == g { "yes" } else { "no" });
    }
}
'''


def _load(rel, name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, rel))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def cases():
    out = list(_load("point_cases.py", "point_cases").CASES)
    minor = _load("minor_probe.py", "minor_probe").CASES
    out += [("m_" + n, g, e, i) for (n, g, e, i) in minor if not n.startswith(("spread_plus", "spread_qmark"))]
    tie = 'r := "x" -> "first" | "x" -> "second"\n'
    out += [
        ("t_none", tie, "r", ["x"]),
        ("t_plist", "@priority: [1, 9]\n" + tie, "r", ["x"]),
        ("t_prec_list", "@precedence: [1, 9]\n" + tie, "r", ["x"]),
        ("t_both", "@priority: [9, 1]\n@precedence: [1, 9]\n" + tie, "r", ["x"]),
        ("t_right", "@associativity: right\n" + tie, "r", ["x"]),
        ("t_nonassoc", "@associativity: nonassoc\n" + tie, "r", ["x"]),
        ("t_prec_obj", '@precedence: {level: 5, associativity: "left"}\n' + tie, "r", ["x"]),
        ("t_len_lm", 's := r /[y]*/ -> $1\n@priority: [9, 1]\nr := "x" -> "short" | "xy" -> "long"\n', "s", ["xy"]),
        ("t_len_pf", 's := r /[y]*/ -> $1\n@branch_policy: priority_first\n@priority: [9, 1]\n'
         'r := "x" -> "short" | "xy" -> "long"\n', "s", ["xy"]),
        ("lbl_template", '@predicate: { name: value_compare, args: [$min, le, $max], phase: post }\n'
         'counted_quantifier := "{" number "," number "}" -> {min: $2, max: $4}\nnumber := /[0-9]+/\n',
         "counted_quantifier", ["{2,5}", "{5,2}", "{05,5}", "{05,4}"]),
    ]
    pair = 'pair = ident ":" ident\nident = /[A-Z]{2}/\n'
    ids = ['{"id":"AA"}|{"id":"BB"}', '{"id":"AA"}|{"id":"AA"}']
    side = '"{\\"id\\":\\"" ident "\\"}"'
    guide = ('pair = lhs "|" rhs\nlhs = ' + side + '\nrhs = ' + side + '\n@enum: ["AA", "BB"]\nident = /[A-Z]{2}/\n')
    shaped = guide.replace(side + '\n', side + ' -> {id: $2}\n')
    out += [
        ("c192_constraint2", '@constraint: "$1 != $2"\n' + pair, "pair", ["AA:BB", "AA:AA"]),
        ("c192_constraint3", '@constraint: "$1 != $3"\n' + pair, "pair", ["AA:BB", "AA:AA"]),
        ("c192_guide", '@constraint: "lhs.id != rhs.id && $1.id.len == 2"\n@requires: ["lhs.id", "rhs.id", "$1.id.len"]\n'
         + guide, "pair", ids),
        ("c192_guide_tpl", '@constraint: "lhs.id != rhs.id && $1.id.len == 2"\n'
         '@requires: ["lhs.id", "rhs.id", "$1.id.len"]\n' + shaped, "pair", ids),
        ("c192_guide_pos", '@constraint: "$1.id != $3.id"\n@requires: ["$1.id", "$3.id"]\n' + shaped, "pair", ids),
    ]
    c194 = _load("../engine_universal_services/c194_regex_terminal_probe.py", "c194")
    out += [(f"c194_u_{t}", "document := " + b + "\n", "document", [x]) for t, b, x in c194.UNCOMPILABLE]
    out += [(f"c194_{t}", "document := " + b + "\n", "document", [x]) for t, _p, b, x, _w in c194.DIALECT + c194.ACROSS]
    c195 = _load("../engine_universal_services/c195_opener_named_closer_probe.py", "c195")
    lua = [line.split("\t", 1)[1].replace("\\n", "\n") for line in c195.CASES.strip().splitlines()]
    for vis in ("lexical", "store"):
        out.append((f"c195_{vis}", c195.GRAMMAR.replace("VISIBILITY", vis).replace("@entry: true\n", ""), "chunk", lua))
    n15 = _load("number_probe.py", "number_probe")
    out += [("n15_lit_" + re.sub(r"[^0-9a-z]", "_", lit), f'r := "a" -> {{n: {lit}}}\n', "r", ["a"]) for lit in n15.LITERALS]
    out += [("n15_idx_" + ref[1:], f'r := "a" "b" -> {{n: {ref}}}\n', "r", ["ab"]) for ref in n15.INDICES]
    return out


# Each input the two backends are known to read differently, with its owning leaf.
EXPECTED_DIFFER = {
    ("c192_constraint3", "in1.txt"): ".192: the interpreter does not evaluate @constraint",
    ("c192_guide", "in0.txt"): ".192: a relational reference's path does not resolve in the generated parser",
    ("c192_guide", "in1.txt"): ".192: the interpreter does not evaluate @constraint; the generated parser refuses on the unresolved path",
    ("c192_guide_tpl", "in0.txt"): ".192: a relational reference's path does not resolve in the generated parser",
    ("c192_guide_tpl", "in1.txt"): ".192: the interpreter does not evaluate @constraint; the generated parser refuses on the unresolved path",
    ("c192_guide_pos", "in0.txt"): ".192: a relational reference's path does not resolve in the generated parser",
    ("c192_guide_pos", "in1.txt"): ".192: the interpreter does not evaluate @constraint; the generated parser refuses on the unresolved path",
}


def build_tool():
    tool = os.path.join(WORK, "tool")
    os.makedirs(os.path.join(tool, "src"), exist_ok=True)
    manifest = (
        '[workspace]\n\n[package]\nname = "ac-both"\nversion = "0.1.0"\nedition = "2024"\nrust-version = "1.95"\n'
        'publish = false\n\n[dependencies]\n'
        f'pgen = {{ path = "{os.path.join(REPO, "rust")}", default-features = false, '
        'features = ["normal", "ebnf_dual_run", "generated_parsers"] }\nserde_json = "1.0"\n'
    )
    for name, text in (("Cargo.toml", manifest), (os.path.join("src", "main.rs"), TOOL_MAIN)):
        path = os.path.join(tool, name)
        if not os.path.exists(path) or open(path, encoding="utf-8").read() != text:
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
    target = os.environ.get("PGEN_BOTH_TARGET", os.path.join(WORK, "target"))
    env = dict(os.environ, CARGO_TARGET_DIR=target)
    subprocess.run(["cargo", "build", "--quiet", "--manifest-path", os.path.join(tool, "Cargo.toml")], env=env, check=True)
    return os.path.join(target, "debug", "ac-both")


def main(prefixes):
    binary = build_tool()
    harness = os.environ.get("PGEN_BOTH_HARNESS", os.path.join(WORK, "harness"))
    os.makedirs(harness, exist_ok=True)
    rows = collections.OrderedDict()
    for name, grammar, entry, inputs in cases():
        if prefixes and not any(name.startswith(p) for p in prefixes):
            continue
        d = os.path.join(WORK, "cases", name)
        os.makedirs(d, exist_ok=True)
        g = os.path.join(d, "g.ebnf")
        text = grammar.replace("prog :=", "@entry: true\nprog :=", 1) if "prog :=" in grammar else "@entry: true\n" + grammar
        with open(g, "w", encoding="utf-8") as f:
            f.write(text)
        files = []
        for i, t in enumerate(inputs):
            path = os.path.join(d, f"in{i}.txt")
            with open(path, "w", encoding="utf-8") as f:
                f.write(t)
            files.append(path)
        p = subprocess.run([binary, g, entry, harness, AST] + files, capture_output=True, text=True, timeout=1800,
                           errors="replace")
        for line in p.stdout.splitlines():
            print(f"{name}\t{line}")
            parts = line.split("\t")
            if len(parts) >= 3:
                rows.setdefault((name, parts[0]), {})[parts[1]] = parts[2]
        if p.returncode != 0:
            print(f"{name}\tRC={p.returncode}\t{p.stderr.strip()[-300:]}")
        sys.stdout.flush()
    tally = collections.OrderedDict()
    unexpected = []
    for (name, inp), v in rows.items():
        m = re.match(r"p(\d+)", name)
        group = f"point {int(m.group(1))}" if m else name.split("_")[0]
        t = tally.setdefault(group, [0, 0, 0, 0])
        t[0] += 1
        if v.get("same") == "yes":
            t[1] += 1
        elif v.get("interp") == "error" and v.get("gen") == "error":
            t[2] += 1
        else:
            t[3] += 1
            if (name, inp) not in EXPECTED_DIFFER:
                unexpected.append((name, inp))
    print("group\tinputs\tsame verdict and tree\tboth refused at load\tdiffer")
    for group, (n, same, refused, differ) in tally.items():
        print(f"{group}\t{n}\t{same}\t{refused}\t{differ}")
    for key, why in EXPECTED_DIFFER.items():
        if key in rows:
            print(f"expected difference {key[0]}/{key[1]}: {why}")
    print(f"BOTH-BACKENDS: inputs={len(rows)} unexpected_differences={len(unexpected)} {unexpected[:5]}")
    sys.exit(1 if unexpected else 0)


if __name__ == "__main__":
    main(sys.argv[1:])
