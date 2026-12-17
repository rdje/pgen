#!/usr/bin/env bash
# scripts/check_engine_neutrality.sh — DOCTRINE `ENGINE-NEUTRALITY` (structural; ENGINE-UNIVERSAL-SERVICES.4, 2026-09-28)
#
#   The engine is EBNF-, grammar- and parser-NEUTRAL: nothing in it knows any language it parses.
#
# ⛔ WHY THIS EXISTS — the director, 2026-09-28, on learning the tree was opened by "two leaves that found the
# engine/grammar boundary being violated silently": "There must be guards, checks, monitorings that should from
# now on prevent that from happening ever again … EBNF or parser neutrality and agnosticity is the whole point
# of PGEN, break that and you break the whole project." The boundary (ENGINE-UNIVERSAL-SERVICES, the frame):
# a concern belongs to the ENGINE iff it is objectively shared by all EBNFs; it belongs to the GRAMMAR iff it is
# a fact about one language. Through 1.0.246 no gate read for the second half of that — an engine source could
# name a grammar's profile, family or rule and every doctrine stayed green. Measured on 7ac640e94: three universal
# help / lint strings used `sv_2017` / `verilog_2005` / `systemverilog` as their examples; the embedding API typed
# the families and their profiles by hand (37 tokens); the SystemVerilog preprocessor and its keyword tables lived
# inside the engine crate. The first three are fixed by this doctrine's commit; the other two are ratcheted here
# (their counts may only FALL) and owned by the leaves that remove them.
#
# WHAT IT BINDS, on every run (structural, ~1 s, reads the tree, mutates nothing):
#   1. THE FORBIDDEN VOCABULARY IS DERIVED, never typed: every grammar under grammars/*.ebnf is classed in the
#      register as `language` (a parser PGEN builds for users) or `meta` (the engine's own languages: ebnf,
#      semantic_annotation, return_annotation, and the example grammars). The language grammars' NAMES, their
#      `@profiles` values, their `kw_*_<hash>` tokens and their multi-word rule names (>= 8 chars with `_`) are
#      forbidden, and so are the names their semantic directives give to facts (`.161`): fact kinds, attribute keys,
#      scope kinds. `regex` and `json` are language grammars like any other since `.161`; the two WORDS alone, which the
#      notation and Rust use for a pattern and a data format, stay free (register `engine_words`).
#      A grammar with no class row FAILS; a row naming no grammar FAILS (closed, two-sided).
#   1b. A META grammar's rule names (`.161`) may stand only in the files that read that grammar's tree (register
#      `meta_tree_readers`); anywhere else only the closed list `meta_token_types`, the node kinds every grammar's tree
#      is made of. Until `.161` they were free everywhere, and the skipping of white space was keyed on two rule names
#      of return_annotation.ebnf.
#   2. ENGINE sources — every `.rs` under rust/src not classed otherwise — carry NONE of it in production code
#      (outside `#[cfg(test)]` / `mod tests` regions and outside comments). Any hit is a breach naming file:line
#      and the token. The allow-list is EMPTY by design; a non-empty row needs `reason` and `owner_leaf`.
#   3. The NON-ENGINE classes are a closed population with a RATCHET: `per-family` files (a language-specific
#      component that may name its OWN family only), `registry` (lib.rs, build.rs, parser_registry.rs: the derived
#      enumeration of registered parsers), `api` (embedding_api.rs), `bin` (rust/src/bin/*, main.rs) and `harness`
#      (parse-harness suites and censuses). Each carries a ceiling of production-code hits in the register; a RISE
#      fails, a FALL must be promoted deliberately (`--rebaseline`), and every non-zero ceiling names the leaf that
#      owes its zero. A classed file that does not exist FAILS; a file no class covers is `engine`.
#   4. WHAT TEXT A PARSER KNOWS WITHOUT ITS GRAMMAR (`.161`). The files that write a parser, run in one or stand in for
#      one (register `parser_side`) hold character literals and literals of punctuation. Each stands in the register,
#      by file and function, with the class that says why the engine may know it: the syntax of PGEN's own payloads, the
#      white space every grammar gets unless it says otherwise, the end of a line comment, a path, a message. A literal
#      with no row FAILS and names the place; a row whose literal is gone FAILS. This is the check the breach of
#      2026-12-16 would have met: the engine skipped `#`, `//` and `/* */` in every language, spelled a character as
#      PCRE2 spells it, and looked for EBNF's `:=` after every identifier, and no NAME of any language stood there.
#   5. `--self-test` drives every refusal on synthetic inputs and runs FIRST in the gate — a guard
#      nobody has seen refuse is indistinguishable from one that cannot.
#
# Usage:  bash scripts/check_engine_neutrality.sh            # the gate (self-test, then the tree)
#         bash scripts/check_engine_neutrality.sh --census   # the full census, every hit by class / position / kind
#         bash scripts/check_engine_neutrality.sh --self-test
#         bash scripts/check_engine_neutrality.sh --rebaseline   # promote FALLEN ceilings into the register
# Exit:   0 holds · 1 breach · 2 usage / the register or the tree cannot be read
set -uo pipefail
ROOT="${PGEN_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cd "$ROOT" || exit 2
exec python3 - "$@" <<'PY'
import bisect, collections, glob, json, os, re, sys, tempfile
TAG = "engine-neutrality"
REGISTER = "rust/test_data/grammar_quality/engine_neutrality_register_v0.json"
KINDS = ("family", "profile", "keyword-rule", "rule", "fact", "meta-rule")

def fail(msg, rc=1):
    print(f"{TAG}: ✗ {msg}", file=sys.stderr); return rc

def load_register(path):
    with open(path, encoding="utf-8") as fh: return json.load(fh)

def derive_vocabulary(grammar_dir, reg):
    """The forbidden vocabulary from the grammars on disk, classed by the register (closed, two-sided)."""
    on_disk = {os.path.basename(g)[:-5]: g for g in glob.glob(os.path.join(grammar_dir, "*.ebnf"))}
    classes = reg["grammar_classes"]
    problems = []
    for n in sorted(on_disk):
        if n not in classes: problems.append(f"grammar `{n}` has NO class row in {REGISTER} (language or meta) — an unclassed grammar cannot be guarded")
    for n in sorted(classes):
        if n not in on_disk: problems.append(f"{REGISTER} classes grammar `{n}`, which does not exist under {grammar_dir}/ — a dead row")
    def names(paths):
        out = set()
        for g in paths:
            t = open(g, encoding="utf-8", errors="replace").read()
            out |= set(re.findall(r"^([A-Za-z_][A-Za-z0-9_]*)\s*:=", t, re.M))
        return out
    language = {n: g for n, g in on_disk.items() if classes.get(n) == "language"}
    meta = {n: g for n, g in on_disk.items() if classes.get(n) == "meta"}
    meta_rules = names(meta.values())
    meta_names = meta_rules | set(reg.get("meta_token_types", []))
    profiles = set(); own = {}   # own[family] = the profiles, rules and kw_* tokens THAT family's grammar declares
    for n, g in language.items():
        t = open(g, encoding="utf-8", errors="replace").read()
        fam_profiles = set()
        for m in re.findall(r"@profiles:\s*\[([^\]]*)\]", t):
            fam_profiles |= {x.strip().strip('"') for x in m.split(",") if x.strip()}
        profiles |= fam_profiles
        own[n] = fam_profiles | names([g])
    # SVPP-EXPANSION.9.3(a): a family may OWN another language grammar (`grammar_families`: owned -> owner); the owner's
    # components may then name the owned grammar as they name their own. Declared in the register, derived here, never a row per file.
    for owned_g, owner in (reg.get("grammar_families") or {}).items():
        if owned_g not in language: problems.append(f"{REGISTER} grammar_families names `{owned_g}`, which is not a language grammar on disk")
        elif owner not in language: problems.append(f"{REGISTER} grammar_families gives `{owned_g}` to `{owner}`, which is not a language grammar on disk")
        else: own.setdefault(owner, set()).update(own.get(owned_g, set()) | {owned_g})
    rules = {r for r in names(language.values()) if not r.startswith("kw_") and len(r) >= 8 and "_" in r} - meta_names
    facts = set()   # `.161`: the names a language's semantic directives give to facts: kinds, attribute keys, scope kinds, literal arguments
    for n, g in language.items():
        t = open(g, encoding="utf-8", errors="replace").read()
        mine = set()
        for name, body in re.findall(r"@(emit_fact|gen_emit_fact|rebind_fact|fact_kind|open_scope|close_scope|predicate|gen_predicate)\s*:\s*\{([^\n]*)", t):
            mine |= set(re.findall(r"\bkind:\s*\"?([A-Za-z_]\w*)", body))
            for args in re.findall(r"args:\s*\[([^\]]*)\]", body): mine |= set(re.findall(r"(?<![$\w])([a-z]\w*)", args))
            if "emit_fact" in name: mine |= set(re.findall(r"[{,]\s*([A-Za-z_]\w*)\s*:", body))
        mine = {f for f in mine if "_" in f}
        facts |= mine
        if n in own: own[n] |= mine
    words = reg.get("engine_words") or {}
    for w in words:
        if w not in language: problems.append(f"{REGISTER} engine_words names `{w}`, which is not a language grammar on disk — a dead row")
    return dict(families=sorted(n for n in language if n not in words), profiles=sorted(profiles), rules=rules, facts=facts - meta_names,
                meta_rules={r for r in meta_rules if len(r) >= 8 and "_" in r} - set(reg.get("meta_token_types", [])), own=own, problems=problems)

def scan(files, vocab, classify):
    fam_rx = re.compile(r"\b(" + "|".join(map(re.escape, sorted(vocab["families"], key=len, reverse=True))) + r")\b") if vocab["families"] else None
    prof_rx = re.compile(r"\b(" + "|".join(map(re.escape, sorted(vocab["profiles"], key=len, reverse=True))) + r")\b") if vocab["profiles"] else None
    kw_rx = re.compile(r"\bkw_[a-z0-9_]+_[0-9a-f]{8}\b")
    rows = []
    for f in files:
        lines = open(f, encoding="utf-8", errors="replace").read().split("\n")
        test_start = next((i for i, l in enumerate(lines) if l.startswith("#[cfg(test)]") or l.startswith("mod tests")), len(lines))
        cls, own = classify(f)
        f = classify.rel(f)   # rows carry the repo-relative path: the register, the ceilings and the messages all speak it
        for i, l in enumerate(lines):
            pos = "test" if i >= test_start else ("comment" if l.lstrip().startswith("//") else "code")
            hits = [("family", m.group(1)) for m in fam_rx.finditer(l)] if fam_rx else []
            if prof_rx: hits += [("profile", m.group(1)) for m in prof_rx.finditer(l)]
            hits += [("keyword-rule", m.group(0)) for m in kw_rx.finditer(l)]
            quoted = re.findall(r'"([A-Za-z_][A-Za-z0-9_]*)"', l)
            hits += [("rule", w) for w in quoted if w in vocab["rules"]]
            hits += [("fact", w) for w in quoted if w in vocab["facts"] and w not in vocab["rules"]]
            if (cls == "engine" or f in vocab.get("parser_side", ())) and f not in vocab.get("tree_readers", ()): hits += [("meta-rule", w) for w in quoted if w in vocab["meta_rules"]]
            for kind, tok in hits:
                if cls == "per-family" and (tok == own or tok in vocab["own"].get(own, ())): continue   # a component may name its OWN family: its name, its profiles, its rules
                rows.append(dict(file=f, cls=cls, pos=pos, line=i + 1, kind=kind, token=tok, text=l.strip()[:110]))
    return rows

LITERAL = re.compile(r"""//[^\n]*|b?r(\#*)".*?"\1|b?"(?:[^"\\]|\\.)*"|b?'(?:[^'\\\n]|\\x[0-9a-fA-F]{2}|\\u\{[0-9a-fA-F]+\}|\\.)'(?!')""", re.S)

def text_literals(path):
    """(function, literal) -> first line, for every character literal and every short literal of punctuation in production code."""
    lines = open(path, encoding="utf-8", errors="replace").read().split("\n")
    lines = lines[:next((i for i, l in enumerate(lines) if l.startswith("#[cfg(test)]") or l.startswith("mod tests")), len(lines))]
    fns = []; cur = "-"
    for l in lines:
        m = re.search(r"\bfn (\w+)", l)
        if m: cur = m.group(1)
        fns.append(cur)
    body = "\n".join(lines); starts = [0]
    for l in lines: starts.append(starts[-1] + len(l) + 1)
    out = {}
    for m in LITERAL.finditer(body):
        t = m.group(0)
        if t.startswith("//"): continue
        bare = t.lstrip("b")
        if not bare.startswith("'"):
            inner = re.sub(r'^r?#*"|"#*$', "", bare)
            if not (0 < len(inner) <= 6 and re.fullmatch(r"(?:[^\w\s\\]|\\.)+", inner) and not re.fullmatch(r"[ ,.:;{}]+", inner)): continue
            t = '"' + inner + '"'
        n = bisect.bisect_right(starts, m.start()) - 1
        out.setdefault((fns[n], bare if bare.startswith("'") else t), n + 1)
    return out

def check_text_literals(root, reg, rebaseline=False):
    """Census 4: the closed population of the text the parser side of the engine knows by itself."""
    problems = []; side = reg.get("parser_side") or {}
    if side.get("population"):   # closed: every file of the pipeline is listed here or says what it is instead
        listed = set(side.get("files") or {}) | set(side.get("other_files") or {})
        live = {os.path.relpath(f, root) for f in glob.glob(os.path.join(root, side["population"]), recursive=True)}
        for f in sorted(live - listed): problems.append(f"`{f}` is in neither parser_side.files nor parser_side.other_files of {REGISTER} — say whether it writes or runs a parser, or what it is instead")
        for f in sorted(set(side.get("other_files") or {}) - live): problems.append(f"{REGISTER} parser_side.other_files names `{f}`, which does not exist — a dead row")
    classes = side.get("classes") or {}; rows = side.get("files") or {}
    total = 0
    for path, fns in sorted(rows.items()):
        full = os.path.join(root, path)
        if not os.path.exists(full): problems.append(f"{REGISTER} parser_side names `{path}`, which does not exist — a dead row"); continue
        live = text_literals(full); declared = {}
        for fn, by_class in fns.items():
            for cls, lits in by_class.items():
                if cls not in classes: problems.append(f"{REGISTER} parser_side {path} `{fn}`: no class `{cls}` (the classes: {', '.join(sorted(classes))})")
                for lit in lits: declared[(fn, lit)] = cls
        total += len(live)
        for (fn, lit), line in sorted(live.items(), key=lambda kv: kv[1]):
            if (fn, lit) not in declared: problems.append(f"{path}:{line} `{fn}` holds the text literal {lit} and the register has no row for it — is it the syntax of one language? Then it is the grammar's to declare (a directive), never the engine's. Only text that PGEN's own notation defines gets a row in parser_side, with its class")
        for (fn, lit) in sorted(declared):
            if (fn, lit) not in live: problems.append(f"{REGISTER} parser_side {path} `{fn}`: the literal {lit} is gone — remove its row")
    return problems, total

def make_classifier(reg, root):
    classed = {}
    for cls, entries in reg["file_classes"].items():
        for e in entries:
            path = e["path"] if isinstance(e, dict) else e
            classed[path] = (cls, e.get("family") if isinstance(e, dict) else None)
    def rel(f): return os.path.relpath(f, root) if os.path.isabs(f) else f
    fam_rx = re.compile(r"^rust/src/families/([A-Za-z0-9_]+)(?:\.rs|/.+\.rs)$")
    def classify(f):
        r = rel(f)
        if r in classed: return classed[r]
        m = fam_rx.match(r)   # `.113`: a family COMPONENT is classed by WHERE it lives — rust/src/families/<name>.rs or rust/src/families/<name>/** — never by a typed row
        if m and m.group(1) != "mod": return ("per-family", m.group(1))
        return ("engine", None)
    classify.rel = rel
    return classify, classed

def verdict(root, reg, files, print_census=False, rebaseline=False):
    vocab = derive_vocabulary(os.path.join(root, "grammars"), reg)
    problems = list(vocab["problems"])
    classify, classed = make_classifier(reg, root)
    for path in classed:
        if not os.path.exists(os.path.join(root, path)): problems.append(f"{REGISTER} classes `{path}`, which does not exist — a dead row")
    vocab["parser_side"] = set((reg.get("parser_side") or {}).get("files") or {})
    vocab["tree_readers"] = set((reg.get("meta_tree_readers") or {}).keys())
    for path in vocab["tree_readers"]:
        if not os.path.exists(os.path.join(root, path)): problems.append(f"{REGISTER} meta_tree_readers names `{path}`, which does not exist — a dead row")
    text_problems, text_total = check_text_literals(root, reg)
    problems += text_problems
    rows = scan(files, vocab, classify)
    if print_census:
        c = collections.Counter((r["cls"], r["pos"], r["kind"]) for r in rows)
        print(f"{TAG} census: families={len(vocab['families'])} profiles={vocab['profiles']} rules={len(vocab['rules'])} facts={len(vocab['facts'])} files={len(files)}")
        for k, n in sorted(c.items()): print("  ", k, n)
    # 2. the engine carries nothing
    engine_hits = [r for r in rows if r["cls"] == "engine" and r["pos"] == "code"]
    allow = {(a["file"], a["token"]) for a in reg.get("engine_allow", [])}
    for a in reg.get("engine_allow", []):
        if not a.get("reason") or not a.get("owner_leaf"): problems.append(f"engine_allow row {a.get('file')}:{a.get('token')} carries no reason / owner_leaf — an allow-list row is a debt with an owner or it is nothing")
    live = [r for r in engine_hits if (r["file"], r["token"]) not in allow]
    for r in live:
        problems.append(f"ENGINE source {r['file']}:{r['line']} names the {r['kind']} `{r['token']}` of a {'meta' if r['kind'] == 'meta-rule' else 'language'} grammar in production code — the engine is neutral; move the fact to the grammar (or the per-family component) | {r['text']}")
    # 3. the non-engine ratchet
    counts = collections.Counter((r["file"], ) for r in rows if r["cls"] != "engine" and r["pos"] == "code")
    ceilings = reg["ceilings"]
    fell = []
    derived = {classify.rel(f): classify(f) for f in files if classify.rel(f) not in classed and classify(f)[0] != "engine"}   # the path-classed components
    for path, (cls, own) in sorted(derived.items()):
        n = counts.get((path,), 0)
        if n: problems.append(f"`{path}` (per-family component of `{own}`, classed by its path) names {n} token(s) of ANOTHER language grammar in production code — a component may name its own family only")
    for path, (cls, _) in sorted(classed.items()):
        n = counts.get((path,), 0); c = ceilings.get(path)
        if c is None:
            if n: problems.append(f"`{path}` ({cls}) carries {n} language token(s) in production code and NO ceiling row — name it, with the leaf that owes its zero")
            continue
        if n > c["ceiling"]: problems.append(f"`{path}` ({cls}) ROSE {c['ceiling']} -> {n} language tokens in production code — the class only falls; the leaf that owes its zero is {c.get('owner_leaf', '?')}")
        elif n < c["ceiling"]: fell.append((path, c["ceiling"], n))
    for path in ceilings:
        if path not in classed: problems.append(f"ceiling row `{path}` names a file no class covers — a dead row")
    if fell and not rebaseline:
        for path, old, new in fell: problems.append(f"`{path}` FELL {old} -> {new} — an improvement; promote it deliberately: bash scripts/check_engine_neutrality.sh --rebaseline")
    if rebaseline and fell:
        for path, old, new in fell: ceilings[path]["ceiling"] = new
        with open(os.path.join(root, REGISTER), "w", encoding="utf-8") as fh: json.dump(reg, fh, indent=2, ensure_ascii=False); fh.write("\n")
        print(f"{TAG}: rebaselined {len(fell)} ceiling(s): " + ", ".join(f"{p} {o}->{n}" for p, o, n in fell))
    if problems:
        for p in problems: fail(p)
        print(f"{TAG}: {len(problems)} breach(es)", file=sys.stderr); return 1
    nz = sum(1 for c in ceilings.values() if c["ceiling"] > 0)
    print(f"{TAG}: OK (engine: 0 language tokens in production code over {sum(1 for f in files if classify(f)[0] == 'engine')} files; "
          f"{len(classed)} classed non-engine files at or under their ceilings, {nz} still non-zero and owned; {len(derived)} family-component files classed by path; vocabulary derived: "
          f"{len(vocab['families']) + len(reg.get('engine_words') or {})} language grammars, {len(vocab['profiles'])} profiles, {len(vocab['rules'])} rules, {len(vocab['facts'])} fact names, {len(vocab['meta_rules'])} rules of the meta grammars; "
          f"text the parser side knows by itself: {text_total} literals in {len((reg.get('parser_side') or {}).get('files') or {})} files, each with its class)")
    return 0

def tree_files(root):
    return sorted(glob.glob(os.path.join(root, "rust/src/**/*.rs"), recursive=True)) + [os.path.join(root, "rust/build.rs")]

def self_test():
    """Twenty-eight arms on synthetic inputs: every refusal is driven for real, and the own-family exemption is proven green (an OWNED grammar included)."""
    arms = []
    with tempfile.TemporaryDirectory(dir=os.path.join(ROOT, "rust/target") if os.path.isdir(os.path.join(ROOT, "rust/target")) else None) as d:
        os.makedirs(os.path.join(d, "grammars")); os.makedirs(os.path.join(d, "rust/src/bin")); os.makedirs(os.path.join(d, "rust/test_data/grammar_quality"))
        open(os.path.join(d, "grammars/lang.ebnf"), "w").write('@profiles: ["lp_2017"]\nlang_top_rule := "x"\nkw_thing_deadbeef := "y"\n@emit_fact: { kind: lang_name, name: $1, born_as: $2 }\nlang_decl := "d"\n')
        open(os.path.join(d, "grammars/ebnf.ebnf"), "w").write('quoted_string := "q"\nstring_inside := "s"\n')
        open(os.path.join(d, "rust/src/sv_thing.rs"), "w").write('fn f() { let a = "lang"; }\n')
        open(os.path.join(d, "rust/src/lib.rs"), "w").write('pub mod lang;\n')
        open(os.path.join(d, "rust/build.rs"), "w").write('fn main() {}\n')
        base_reg = {"grammar_classes": {"lang": "language", "ebnf": "meta"}, "meta_token_types": ["quoted_string"],
                    "file_classes": {"per-family": [{"path": "rust/src/sv_thing.rs", "family": "lang"}], "registry": ["rust/src/lib.rs", "rust/build.rs"]},
                    "ceilings": {"rust/src/lib.rs": {"ceiling": 1, "owner_leaf": "T"}, "rust/build.rs": {"ceiling": 0, "owner_leaf": "T"}, "rust/src/sv_thing.rs": {"ceiling": 0, "owner_leaf": "T"}},
                    "engine_allow": []}
        def run(reg, extra=None, rebaseline=False):
            files = tree_files(d)
            import io, contextlib
            err = io.StringIO()
            with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
                rc = verdict(d, json.loads(json.dumps(reg)), files, rebaseline=rebaseline)
            return rc, err.getvalue()
        def arm(label, want, reg, plant=None):
            if plant: open(os.path.join(d, plant[0]), "w").write(plant[1])
            rc, err = run(reg)
            if plant: os.remove(os.path.join(d, plant[0]))
            ok = rc == want; arms.append(ok); print(f"  {'✅' if ok else '❌'} {label} (rc {rc}, wanted {want})" + ("" if ok else "\n     " + err.strip()[:300]))
        arm("GREEN: a neutral engine file", 0, base_reg, ("rust/src/engine.rs", 'fn g() { let s = "nothing"; }\n'))
        arm("RED: an engine file names a language grammar in code", 1, base_reg, ("rust/src/engine.rs", 'fn g() { let s = "lang"; }\n'))
        arm("RED: an engine file names a profile in a help string", 1, base_reg, ("rust/src/engine.rs", 'const U: &str = "for example lp_2017";\n'))
        arm("GREEN: the same token inside #[cfg(test)]", 0, base_reg, ("rust/src/engine.rs", 'fn g() {}\n#[cfg(test)]\nmod tests { const P: &str = "lp_2017"; }\n'))
        arm("GREEN: the same token in a comment", 0, base_reg, ("rust/src/engine.rs", '// lang lp_2017 kw_thing_deadbeef\nfn g() {}\n'))
        reg2 = json.loads(json.dumps(base_reg)); reg2["file_classes"]["per-family"] = [{"path": "rust/src/sv_thing.rs", "family": "other"}]; reg2["grammar_classes"]["other"] = "language"
        open(os.path.join(d, "grammars/other.ebnf"), "w").write('other_top_rule := "z"\n')
        arm("RED: a per-family component names ANOTHER language family", 1, reg2)
        # SVPP-EXPANSION.9.3(a): a grammar the component's family OWNS (`grammar_families`) is its own vocabulary
        reg2b = json.loads(json.dumps(base_reg)); reg2b["grammar_classes"]["other"] = "language"; reg2b["grammar_families"] = {"other": "lang"}
        arm("GREEN: a per-family component names a grammar its family OWNS (register grammar_families)", 0, reg2b, ("rust/src/sv_thing.rs", 'fn f() { let a = "other other_top_rule"; }\n'))
        reg2c = json.loads(json.dumps(reg2b)); reg2c["grammar_families"] = {"missing": "lang"}
        arm("RED: grammar_families names a grammar that is not on disk", 1, reg2c, ("rust/src/sv_thing.rs", 'fn f() { let a = "x"; }\n'))
        open(os.path.join(d, "rust/src/sv_thing.rs"), "w").write('fn f() { let a = "lang"; }\n')   # the row's file again (the arms above removed their plant)
        os.remove(os.path.join(d, "grammars/other.ebnf"))
        reg3 = json.loads(json.dumps(base_reg)); reg3["ceilings"]["rust/src/lib.rs"]["ceiling"] = 0
        arm("RED: a non-engine file ROSE above its ceiling", 1, reg3)
        reg4 = json.loads(json.dumps(base_reg)); del reg4["grammar_classes"]["ebnf"]
        arm("RED: a grammar with no class row", 1, reg4)
        reg5 = json.loads(json.dumps(base_reg)); reg5["file_classes"]["registry"].append("rust/src/missing.rs")
        arm("RED: a classed file that does not exist", 1, reg5)
        reg6 = json.loads(json.dumps(base_reg)); reg6["engine_allow"] = [{"file": "rust/src/engine.rs", "token": "lang"}]
        arm("RED: an allow-list row without reason / owner", 1, reg6, ("rust/src/engine.rs", 'fn g() { let s = "lang"; }\n'))
        arm("GREEN: a per-family component names its OWN family's profile", 0, base_reg, ("rust/src/sv_thing.rs", 'fn f() -> &\'static str { "lp_2017" }\n'))
        # `.113`: a component under rust/src/families/<name>/ is classed by its PATH — no register row
        open(os.path.join(d, "rust/src/sv_thing.rs"), "w").write('fn f() { let a = "lang"; }\n')   # the row's file again (the arm above removed its plant)
        os.makedirs(os.path.join(d, "rust/src/families/lang"))
        arm("GREEN: a file under rust/src/families/<name>/ names its own family (classed by path, no row)", 0, base_reg, ("rust/src/families/lang/stage.rs", 'fn f() -> &\'static str { "lang lp_2017" }\n'))
        open(os.path.join(d, "grammars/other.ebnf"), "w").write('other_top_rule := "z"\n')
        reg7 = json.loads(json.dumps(base_reg)); reg7["grammar_classes"]["other"] = "language"
        arm("RED: a file under rust/src/families/<name>/ names ANOTHER family (classed by path, no row)", 1, reg7, ("rust/src/families/lang/stage.rs", 'fn f() -> &\'static str { "other" }\n'))
        os.remove(os.path.join(d, "grammars/other.ebnf")); os.rmdir(os.path.join(d, "rust/src/families/lang")); os.rmdir(os.path.join(d, "rust/src/families"))
        # `.161`: the names of facts, the meta grammars' rule names, and the text a parser knows without its grammar
        arm("RED: an engine file names a fact kind of a language", 1, base_reg, ("rust/src/engine.rs", 'const EXPORTED: &[&str] = &["lang_name"];\n'))
        arm("RED: an engine file names an attribute key of a language", 1, base_reg, ("rust/src/engine.rs", 'fn g(k: &str) -> bool { k == "born_as" }\n'))
        arm("RED: an engine file decides by a rule name of a META grammar", 1, base_reg, ("rust/src/engine.rs", 'const NO_SKIP: &[&str] = &["string_inside"];\n'))
        arm("GREEN: a node kind every grammar's tree is made of", 0, base_reg, ("rust/src/engine.rs", 'fn g(k: &str) -> bool { k == "quoted_string" }\n'))
        regr = json.loads(json.dumps(base_reg)); regr["meta_tree_readers"] = {"rust/src/engine.rs": "reads the ebnf tree"}
        arm("GREEN: the file that reads that meta grammar's tree", 0, regr, ("rust/src/engine.rs", 'fn g(k: &str) -> bool { k == "string_inside" }\n'))
        regw = json.loads(json.dumps(base_reg)); regw["engine_words"] = {"lang": "a word of the notation"}; regw["ceilings"]["rust/src/lib.rs"]["ceiling"] = 0
        arm("GREEN: the bare word of a grammar that the notation uses", 0, regw, ("rust/src/engine.rs", 'fn g() { let s = "a lang here"; }\n'))
        arm("RED: the rule name of such a grammar", 1, regw, ("rust/src/engine.rs", 'fn g() { let s = "lang_top_rule"; }\n'))
        def side(fns): r = json.loads(json.dumps(base_reg)); r["parser_side"] = {"classes": {"white-space": "w"}, "files": {"rust/src/engine.rs": fns}}; return r
        skipper = "fn skip(b: u8) -> bool { b == b' ' }\n"
        arm("GREEN: a literal with its row", 0, side({"skip": {"white-space": ["' '"]}}), ("rust/src/engine.rs", skipper))
        arm("RED: the engine skips a comment by itself", 1, side({"skip": {"white-space": ["' '"]}}), ("rust/src/engine.rs", skipper + 'fn layout(s: &str) -> bool { s.starts_with("//") }\n'))
        arm("RED: the engine spells a character as one language does", 1, side({"skip": {"white-space": ["' '"]}}), ("rust/src/engine.rs", skipper + "fn decode(c: char) -> bool { matches!(c, '\\\\') }\n"))
        regp = side({"skip": {"white-space": ["' '"]}}); regp["parser_side"]["population"] = "rust/src/e*.rs"
        arm("GREEN: the population of parser-side files is closed, and this one is listed", 0, regp, ("rust/src/engine.rs", skipper))
        regq = json.loads(json.dumps(regp)); regq["parser_side"]["files"] = {}
        arm("RED: a file of the population that no row names", 1, regq, ("rust/src/engine.rs", skipper))
        arm("RED: a row whose literal is gone", 1, side({"skip": {"white-space": ["' '", "'$'"]}}), ("rust/src/engine.rs", skipper))
    n = len(arms); ok = sum(arms)
    print(f"{TAG} --self-test: arms={n} failed={n - ok}")
    return 0 if ok == n else 1

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode not in ("", "--census", "--self-test", "--rebaseline"):
    print(f"usage: bash scripts/check_engine_neutrality.sh [--census | --self-test | --rebaseline]", file=sys.stderr); sys.exit(2)
ROOT = os.getcwd()
if mode == "--self-test": sys.exit(self_test())
if self_test() != 0: sys.exit(fail("the self-test FAILED — a guard that cannot refuse is not a guard", 1))
try: reg = load_register(os.path.join(ROOT, REGISTER))
except Exception as e: sys.exit(fail(f"cannot read {REGISTER}: {e}", 2))
sys.exit(verdict(ROOT, reg, tree_files(ROOT), print_census=(mode == "--census"), rebaseline=(mode == "--rebaseline")))
PY
