#!/usr/bin/env python3
"""scripts/svpp_contract_reference.py - doctrine SVPP-CONTRACT-REFERENCE (SV-CORPUS-GRAD.13c.2v.31, 2026-11-11).

WHAT THIS PROVES. The svpp parser contract and the svpp book say what the grammar in the tree says:
  A  the instrument reads the grammar whole: every annotation of the tracked inventory is found in the text of its rule;
  B  every grammar rule the contract shows in a reference section, and every rule a page of the svpp book shows, is
     DERIVED from the grammar (a block between markers, equal to a fresh render), and no hand-typed rule definition
     stands beside them (the book's own Grammar Reference page is derived whole by another script and is not read here);
  C  the prose under a derived block was last read against the rules as they are now (`prose-read-at`), so a rule that
     changes forces its prose to be read again, by `restamp`, an act and not a side effect;
  D  the contract's totals (its derived block and its Contract Identity line) equal the tracked annotation inventory;
  E  neither document cites the grammar by line number;
  F  every sentence of the svpp book that names the current release, schema or an inventory count names the real one,
     as does the contract's sentence on the reproducer bank, and each registered sentence still exists (a site that is
     gone fails, so the list cannot rot in silence);
  G  the contract's Known Gaps says "None" only while the bug ledger holds no open SVPP row, and names every open one;
  I  every Rust block of the book's quickstart, example and walker pages is DERIVED from one test module,
     rust/src/families/systemverilog/svpp_book_calls.rs, which the family's tests compile and run; no hand-typed Rust
     stands on those pages, and the schema the examples pin is the contract's;
     The main SystemVerilog parser book has three blocks under the same rule so far (its quickstart call, its
     minimal-module example and its schema-pin pattern, from rust/src/families/systemverilog/sv_book_calls.rs;
     SV-CORPUS-GRAD.13c.2v.38);
  H  every tree an example page of the svpp book shows is in what the release probe dumps for that page's own input
     (SV-CORPUS-GRAD.13c.2v.37). Where the release probe is absent (a hosted CI checkout builds nothing) H judges
     nothing and the verdict says NOT EVALUATED; PGEN_RELEASE_PROBE overrides the probe's path;
  J  the contract identity a family's component publishes through the embedding API (its contract version, parser
     release and AST-dump schema, three constants in rust/src/families/) is its contract document's Contract Identity
     block, for the svpp parser and for the SystemVerilog parser (SV-CORPUS-GRAD.13c.2v.39).

WHY IT EXISTS. Measured 2026-11-10 and -11: the contract's reference sections described the tree of before 1.0.11 (three
item kinds "carry no body"), 11 of the 28 rules they quoted differed from the grammar at 6fdacc2c6 and 9 of 31 at
107b8422e, the Contract Identity block kept an annotation count one release old, and the svpp book told a consumer to pin
schema `7` and release `1.0.10` while the parser shipped schema `8` and `1.0.16`. Every one is a hand-written sentence in a
document whose other parts are derived or gated. The doctrines passed 49 of 49 through all of it.

VERBS
  --check            (default) every check; one line per failure, then the verdict
  splice             rewrite the body of every derived block, in the contract and the book, from the grammar and the inventory
  restamp            record that the prose under every derived block was read against the present rules
  render RULE...     the named rules as the grammar defines them
  --self-test        each check, passing and failing, on throwaway files

EXIT 0 ok; 1 a check failed; 2 refused (an input that cannot be read).
"""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
CONTRACT = "docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md"
GRAMMAR = "grammars/systemverilog_preprocessor.ebnf"
MANIFEST = "rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json"
LEDGER = "docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md"
BANK = "docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/bank/MANIFEST.tsv"
SNIPPETS = "rust/src/families/systemverilog/svpp_book_calls.rs"  # the book's Rust, compiled and run by the family's tests
# the pages whose every rust block must be a derived snippet of that file
RUST_PAGES = ("quickstart.md", "examples-single-define.md", "examples-conditional.md", "walking-the-ast.md", "schema-versioning.md",
              "public-api.md", "ast-envelope.md")
# The main SystemVerilog parser book: two blocks so far are derived from its own test module (SV-CORPUS-GRAD.13c.2v.38).
SV_BOOK = "docs/systemverilog_parser_book/src"
SV_CONTRACT = "docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md"
SV_SNIPPETS = "rust/src/families/systemverilog/sv_book_calls.rs"
# pages holding derived blocks: no hand-typed rule and no hand-typed Rust stands on them
SV_PAGES = ("examples-minimal-module.md", "walking-the-ast.md", "quickstart.md", "public-api.md", "ast-envelope.md",
            "rules-top-level.md", "parse-content-variants.md")
SV_RUST_PAGES = SV_PAGES
SV_REFERENCE = "docs/systemverilog_parser_book/src/grammar-reference.md"  # derived from the frontend's raw AST (PARSER-BOOK-LOCKSTEP)
SV_SCHEMA_CONST = re.compile(r"const SV_AST_SCHEMA_VERSION: u32 = (\d+);")
# J: (family, its contract document, the component that publishes its identity through the embedding API)
COMPONENTS = (
    ("systemverilog_preprocessor", CONTRACT, "rust/src/families/systemverilog_preprocessor.rs"),
    ("systemverilog", SV_CONTRACT, "rust/src/families/systemverilog/mod.rs"),
)
IDENTITY_CONSTS = (
    ("contract version", re.compile(r'pub const INTEGRATION_CONTRACT_VERSION: &str = "([\d.]+)";'), re.compile(r"^- Contract version:\n\s+- `([\d.]+)`", re.M)),
    ("parser release", re.compile(r'pub const PARSER_RELEASE_VERSION: &str = "([\d.]+)";'), re.compile(r"^- Parser release version:\n\s+- `([\d.]+)`", re.M)),
    ("AST-dump schema", re.compile(r"pub const AST_DUMP_SCHEMA_VERSION: u32 = (\d+);"), re.compile(r"^- \S+ AST-dump schema version:\n\s+- `(\d+)`", re.M)),
)
# `item` blocks: a public function's signature or a public type's definition, copied from the Rust source that declares it.
# The block names a source by its key here, then the items: `item: embedding_api parse_grammar_profile ParseLimits`.
ITEM_SOURCES = {
    "embedding_api": "rust/src/embedding_api.rs",
    "preprocessing_service": "rust/src/families/systemverilog/preprocessing_service.rs",
    "preprocessing_stage": "rust/src/preprocessing_stage.rs",
    "ast_pipeline": "rust/src/ast_pipeline/mod.rs",
}
ITEM_TEXT = {}  # key -> source text; filled on first use (the self-test fills it with throwaway sources)
ITEM_HEAD = r"^pub (?:const fn|fn|struct|enum|trait|type|const) {name}\b"
SV_GRAMMAR = "grammars/systemverilog.ebnf"
SNIPPET_MARK = re.compile(r"^(\s*)// BOOK-SNIPPET-(BEGIN|END) (\S+)\s*$")
SCHEMA_CONST = re.compile(r"const SVPP_AST_SCHEMA_VERSION: u32 = (\d+);")
BOOK = "docs/systemverilog_preprocessor_parser_book/src"
DERIVED_PAGE = "grammar-reference.md"  # derived whole by scripts/report_grammar_reference.sh, held by PARSER-BOOK-LOCKSTEP

BEGIN = re.compile(r"^<!-- BEGIN DERIVED svpp_contract_reference\.py (rules|totals|snippet|item)(?:: ([A-Za-z_0-9 -]+?))?"
                   r"(?: \| prose-read-at: ([0-9a-f]{12}|unread))? -->$")
END = "<!-- END DERIVED svpp_contract_reference.py -->"
PAST = re.compile(r"Release \d|Resolved Defects|AST-Shape Corrections")
HEAD = re.compile(r"^([A-Za-z_][A-Za-z_0-9]*)\s*:=")
LINE_REF = re.compile(r"\(lines? \d+[^)]*\)|\blines? \d+\s*[–-]\s*\d+")

# F: the book's sentences that name a current value. (page, pattern, the values its groups must hold)
SITES = [
    ("glossary.md", r"`annotation_count: (\d+)`", ("count",)),
    ("glossary.md", r"The parser library's release identity, currently `([\d.]+)`", ("release",)),
    ("glossary.md", r"The AST-dump schema version is currently `(\d+)`", ("schema",)),
    ("quickstart.md", r"\(currently `([\d.]+)`, AST-dump schema `(\d+)`\)", ("release", "schema")),
    ("schema-versioning.md", r"\*\*Parser release version\*\* — currently `([\d.]+)`", ("release",)),
    ("schema-versioning.md", r"\*\*AST-dump schema version\*\* — currently `(\d+)`", ("schema",)),
    ("schema-versioning.md", r"schema version you built against\*\* — currently `(\d+)`", ("schema",)),
    ("rules-top-level.md", r"\*\*Status:\*\* release `([\d.]+)` \(AST-dump schema `(\d+)`\)", ("release", "schema")),
    ("rules-top-level.md", r"as of contract `([\d.]+)` is \*\*(\d+) return annotations across (\d+) distinct rules\*\* — "
                           r"\*\*(\d+) `annotation_type: \"return_object\"` \+ (\d+) `return_scalar` \+ (\d+) `return_array`\*\*",
     ("release", "count", "rules", "object", "scalar", "array")),
    ("rules-top-level.md", r"`annotation_count: (\d+)`", ("count",)),
    ("rules-top-level.md", r"`declared_annotation_inventory\.annotations`, (\d+) entries", ("count",)),
    ("rules-top-level.md", r"beside (\d+) samples", ("samples",)),
]
ANY_RELEASE = re.compile(r"currently `(\d+\.\d+\.\d+)`")
# H: the pages whose json blocks are trees of the page's own input (its `printf '...' > file` line, else its systemverilog block)
EXAMPLE_PAGES = ("examples-single-define.md", "examples-conditional.md", "examples-clause22.md", "examples-groups.md", "json-carrier.md")
PROBE = "rust/target/release/parseability_probe"
FENCE = re.compile(r"^```(\w*)\n(.*?)^```", re.S | re.M)
BANK_SENTENCE = re.compile(r"the reproducer bank \((\d+) cases, ACCEPT and REJECT, each with its clause and, for (\d+), the profile")


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as handle:
        return handle.read()


def grammar_rules(text):
    """Every rule: the `@` lines directly above it, its head line and its continuation lines. Comments are not part of it."""
    lines = text.split("\n")
    rules, order, i = {}, [], 0
    while i < len(lines):
        m = HEAD.match(lines[i])
        if not m:
            i += 1
            continue
        j, ats = i - 1, []
        while j >= 0 and lines[j].startswith("@"):
            ats.insert(0, lines[j].rstrip())
            j -= 1
        body, k = [lines[i].rstrip()], i + 1
        while k < len(lines) and lines[k].strip() and (lines[k][0] in " \t" or lines[k].startswith(("->", "|"))):
            body.append(lines[k].rstrip())
            k += 1
        if m.group(1) in rules:
            raise SystemExit(f"svpp-contract-reference: REFUSED - the grammar defines `{m.group(1)}` twice")
        rules[m.group(1)] = "\n".join(ats + body)
        order.append(m.group(1))
        i = k
    return rules, order


def squeeze(text):
    return re.sub(r"\s+", "", text)


def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:12]


def inventory(manifest_text):
    data = json.loads(manifest_text)
    rows = data["declared_annotation_inventory"]["annotations"]
    kinds = {"return_object": 0, "return_scalar": 0, "return_array": 0}
    for row in rows:
        kinds[row["annotation_type"]] = kinds.get(row["annotation_type"], 0) + 1
    return {"rows": rows, "count": len(rows), "rules": len({r["rule"] for r in rows}), "object": kinds["return_object"],
            "scalar": kinds["return_scalar"], "array": kinds["return_array"], "samples": len(data["samples"])}


def render_rules(rules, names):
    missing = [n for n in names if n not in rules]
    if missing:
        raise KeyError(", ".join(missing))
    return "```ebnf\n" + "\n".join(rules[n] for n in names) + "\n```"


def render_items(key, names):
    """The named public items of one Rust source, as it declares them: a function's signature (its body replaced by `;`),
    a type's whole definition, a constant's line. Attribute lines are left out. A name the source does not declare at
    column 0, or declares twice, raises KeyError."""
    if key not in ITEM_SOURCES:
        raise KeyError(f"item source `{key}` (known: {', '.join(sorted(ITEM_SOURCES))})")
    if key not in ITEM_TEXT:
        ITEM_TEXT[key] = read(ITEM_SOURCES[key])
    lines = ITEM_TEXT[key].split("\n")
    out = []
    for name in names:
        head = re.compile(ITEM_HEAD.format(name=re.escape(name)))
        starts = [i for i, line in enumerate(lines) if head.match(line)]
        if len(starts) != 1:
            raise KeyError(f"item `{name}` is declared {len(starts)} times at column 0 of {ITEM_SOURCES[key]}")
        i = starts[0]
        is_fn = re.match(r"^pub (?:const )?fn ", lines[i]) is not None
        body, k, depth = [], i, 0
        while k < len(lines):
            line = lines[k].rstrip()
            code = line.split("//")[0].rstrip()
            if not line.lstrip().startswith("///"):
                body.append(line)
            if is_fn and code.endswith("{"):
                body[-1] = code[:-1].rstrip() + ";"
                break
            depth += code.count("{") - code.count("}")
            if not is_fn and depth == 0 and code.endswith((";", "}")):
                break
            k += 1
        else:
            raise KeyError(f"item `{name}` of {ITEM_SOURCES[key]} is never closed")
        out.append("\n".join(body))
    return "```rust\n" + "\n\n".join(out) + "\n```"


def render_totals(inv):
    return (f"The typed surface is **{inv['count']} return annotations across {inv['rules']} distinct rules**: "
            f"{inv['object']} `return_object` + {inv['scalar']} `return_scalar` + {inv['array']} `return_array`. "
            f"Derived from `{MANIFEST}` (`declared_annotation_inventory.annotations`), the tracked copy of the pipeline's "
            f"`generated/systemverilog_preprocessor_return_annotations.json`, which the AST-shape contract gate holds equal to it.")


def snippet_regions(source):
    """name -> the lines between its BEGIN and END marks, dedented by the BEGIN mark's indentation."""
    regions, name, indent, body = {}, None, "", []
    for number, line in enumerate(source.split("\n"), 1):
        m = SNIPPET_MARK.match(line)
        if m and m.group(2) == "BEGIN":
            if name is not None or m.group(3) in regions:
                raise SystemExit(f"svpp-contract-reference: REFUSED - {SNIPPETS}:{number}: a snippet opened twice or inside another")
            name, indent, body = m.group(3), m.group(1), []
        elif m:
            if name != m.group(3):
                raise SystemExit(f"svpp-contract-reference: REFUSED - {SNIPPETS}:{number}: END {m.group(3)} closes nothing")
            regions[name] = "\n".join(body)
            name = None
        elif name is not None:
            body.append(line[len(indent):] if line.startswith(indent) else line.lstrip())
    if name is not None:
        raise SystemExit(f"svpp-contract-reference: REFUSED - {SNIPPETS}: snippet {name} is never closed")
    return regions


def blocks(contract_text):
    """(begin line index, end line index, kind, names, stamp, h2, heading) for every derived block; raises on a bad marker."""
    lines = contract_text.split("\n")
    out, h2, heading, open_at = [], "", "", None
    for i, line in enumerate(lines):
        if line.startswith("## "):
            h2 = heading = line[3:]
        elif line.startswith("### "):
            heading = line[4:]
        if line.startswith("<!-- BEGIN DERIVED svpp_contract_reference.py"):
            m = BEGIN.match(line)
            if not m or open_at is not None:
                raise SystemExit(f"svpp-contract-reference: REFUSED - line {i + 1}: a derived-block marker that cannot be read")
            open_at = (i, m.group(1), (m.group(2) or "").split(), m.group(3), h2, heading)
        elif line == END:
            if open_at is None:
                raise SystemExit(f"svpp-contract-reference: REFUSED - line {i + 1}: an END marker with no BEGIN")
            out.append((open_at[0], i) + open_at[1:])
            open_at = None
    if open_at is not None:
        raise SystemExit(f"svpp-contract-reference: REFUSED - line {open_at[0] + 1}: a BEGIN marker with no END")
    return lines, out


def want_body(kind, names, rules, inv, snippets=None):
    if kind == "rules":
        return render_rules(rules, names)
    if kind == "snippet":
        if len(names) != 1 or names[0] not in (snippets or {}):
            raise KeyError(f"snippet {' '.join(names)} (no such region in {SNIPPETS})")
        return "```rust\n" + snippets[names[0]] + "\n```"
    if kind == "item":
        if len(names) < 2:
            raise KeyError("an item block names its source key and at least one item")
        return render_items(names[0], names[1:])
    return render_totals(inv)


def printf_bytes(payload):
    """The bytes `printf '<payload>'` writes, for the escapes the book uses; None for anything else."""
    out, i = [], 0
    while i < len(payload):
        ch = payload[i]
        if ch == "%":
            return None
        if ch == "\\":
            nxt = payload[i + 1:i + 2]
            if nxt not in ("n", "t", "r", "\\"):
                return None
            out.append({"n": "\n", "t": "\t", "r": "\r", "\\": "\\"}[nxt])
            i += 2
            continue
        out.append(ch)
        i += 1
    return "".join(out).encode("utf-8")


def scratch(prefix):
    """A scratch directory inside the repository, under rust/target (created if a fresh checkout has none); never the system's."""
    base = os.path.join(ROOT, "rust", "target")
    os.makedirs(base, exist_ok=True)
    return tempfile.mkdtemp(prefix=prefix, dir=base)


def subtrees(value):
    yield value
    if isinstance(value, dict):
        for child in value.values():
            yield from subtrees(child)
    elif isinstance(value, list):
        for child in value:
            yield from subtrees(child)


def check_examples(pages, probe):
    """H. Returns (failure lines, trees found, whether anything was judged)."""
    if not os.path.exists(probe):
        return [], 0, False
    fails, held = [], 0
    work = scratch("svpp_contract_reference.")
    try:
        for page in EXAMPLE_PAGES:
            blocks_ = FENCE.findall(pages.get(page, ""))
            source = profile = None
            for lang, body in blocks_:
                m = re.search(r"^printf '(.*)' > \S+\s*$", body, re.M)
                if lang == "bash" and m and "--parse-dump-ast" in body:
                    source = printf_bytes(m.group(1))
                    named = re.search(r"--profile (\w+)", body)
                    profile = named.group(1) if named else None
                    break
            if source is None:
                listed = [body for lang, body in blocks_ if lang == "systemverilog"]
                source = listed[0].encode("utf-8") if listed else None
            shown = [body for lang, body in blocks_ if lang == "json"]
            if source is None or not shown:
                fails.append(f"H  {page}: no input or no json block is found on the page: re-point the example")
                continue
            inp, out = os.path.join(work, page + ".sv"), os.path.join(work, page + ".json")
            with open(inp, "wb") as handle:
                handle.write(source)
            run = subprocess.run([probe, "--parse-dump-ast", "systemverilog_preprocessor", inp, out, "--profile", profile or "sv_2017"],
                                 capture_output=True, text=True)
            if "parse_full passed" not in run.stdout + run.stderr or not os.path.exists(out):
                fails.append(f"H  {page}: the parser refuses the page's own input under {profile or 'sv_2017'}")
                continue
            with open(out, encoding="utf-8") as handle:
                parts = list(subtrees(json.load(handle)))
            whole = {json.dumps(part, sort_keys=True) for part in parts}
            for number, body in enumerate(shown, 1):
                try:
                    want, members = json.loads(body), None
                except ValueError:
                    try:
                        want, members = None, json.loads("{" + body + "}")
                    except ValueError:
                        fails.append(f"H  {page}: json block {number} is neither a JSON value nor a list of members")
                        continue
                if members is not None:
                    ok = any(isinstance(part, dict) and all(k in part and part[k] == v for k, v in members.items()) for part in parts)
                else:
                    ok = json.dumps(want, sort_keys=True) in whole
                if ok:
                    held += 1
                else:
                    fails.append(f"H  {page}: json block {number} is not in the release probe's dump of the page's input: "
                                 f"the page shows a tree the parser does not build")
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return fails, held, True


def check_document(label, text, rules, inv, past, snippets=None, rust_derived=False):
    """B, C and E for one document. `past` is the pattern of a heading under which a hand-typed rule is history, or None."""
    fails = []
    lines, found = blocks(text)
    covered = set()
    rule_blocks = 0
    for begin, end, kind, names, stamp, _h2, heading in found:
        covered.update(range(begin, end + 1))
        where = f"{label}, `{heading}`"
        try:
            want = want_body(kind, names, rules, inv, snippets)
        except KeyError as gone:
            fails.append(f"B  {where}: the block names what no longer exists: {gone.args[0]}")
            continue
        if "\n".join(lines[begin + 1:end]) != want:
            fails.append(f"B  {where}: the derived {kind} block is not what its source holds now ({' '.join(names) or 'totals'}); "
                         f"run `python3 scripts/svpp_contract_reference.py splice`")
        if kind == "rules":
            rule_blocks += 1
            now = digest(want)
            if stamp != now:
                fails.append(f"C  {where}: the prose under this block was read against other rule text (prose-read-at "
                             f"{stamp or 'absent'}, the rules are now {now}); read the section against the block, correct it, "
                             f"then `python3 scripts/svpp_contract_reference.py restamp`")
    h2, inside, hand, cited, typed, fenced = "", False, [], [], [], False
    for i, line in enumerate(lines):
        if line.startswith("## "):
            h2 = line[3:]
        current = not (past and past.search(h2))
        if line.startswith("```"):
            if rust_derived and not fenced and line.startswith("```rust") and i not in covered:
                typed.append(str(i + 1))
            fenced = not fenced
            inside = (not inside) and line.startswith("```ebnf")
            continue
        if inside and current and i not in covered and HEAD.match(line):
            hand.append(f"{i + 1} ({HEAD.match(line).group(1)})")
        if current and not inside and LINE_REF.search(line) and "grammar" in "\n".join(lines[max(0, i - 3):i + 1]).lower():
            cited.append(str(i + 1))
    if hand:
        fails.append(f"B  {label}: {len(hand)} hand-typed rule definition(s), at line {', '.join(hand[:6])}: "
                     f"show a rule through a derived block")
    if cited:
        fails.append(f"E  {label} cites the grammar by line number, at line {', '.join(cited[:8])}: name the rule")
    if typed:
        fails.append(f"B  {label}: {len(typed)} hand-typed rust block(s), at line {', '.join(typed[:6])}: this page's Rust is "
                     f"derived, a `snippet` of the book's test module (the family's tests run it) or an `item` of the Rust source")
    return fails, len(found), rule_blocks


def check(contract_text, grammar_text, manifest_text, ledger_text, pages, bank_text=None, probe=None, snippets_text=None):
    """Returns (failure lines, facts for the verdict)."""
    fails = []
    rules, _ = grammar_rules(grammar_text)
    inv = inventory(manifest_text)

    # A - the instrument reads each rule whole
    unseen = [f"{r['rule']}[{r['branch_index']}]" for r in inv["rows"]
              if r["rule"] not in rules or squeeze(r["normalized_text"]) not in squeeze(rules[r["rule"]])]
    if unseen:
        fails.append(f"A  {len(unseen)} annotation(s) of the inventory are not in their rule's text as this script reads the "
                     f"grammar (first: {', '.join(unseen[:4])}): the extractor or the inventory is behind the grammar")

    # B, C, E - derived blocks, in the contract and in every page of the book but its own derived Grammar Reference
    n_blocks = rule_blocks = 0
    snippets = snippet_regions(snippets_text) if snippets_text is not None else None
    for label, text, past in [("the contract", contract_text, PAST)] + [
            (page, body, None) for page, body in sorted(pages.items()) if page != DERIVED_PAGE]:
        doc_fails, doc_blocks, doc_rule_blocks = check_document(label, text, rules, inv, past, snippets,
                                                                snippets is not None and label in RUST_PAGES)
        fails.extend(doc_fails)
        n_blocks += doc_blocks
        rule_blocks += doc_rule_blocks

    # D - totals of the identity block
    ident = re.search(r"^## Contract Identity\n(.*?)^## ", contract_text, re.S | re.M)
    ident_text = ident.group(1) if ident else ""
    m = re.search(r"- Annotation count:\n\s+- `(\d+)` \((\d+) `return_object` \+ (\d+) `return_scalar` \+ (\d+) `return_array`; "
                  r"(\d+) distinct rules\)", ident_text)
    got = tuple(int(x) for x in m.groups()) if m else None
    want = (inv["count"], inv["object"], inv["scalar"], inv["array"], inv["rules"])
    if got != want:
        fails.append(f"D  the Contract Identity block's annotation count reads {got}, the inventory holds {want} "
                     f"(count, object, scalar, array, distinct rules)")
    release = re.search(r"- Parser release version:\n\s+- `([\d.]+)`", ident_text)
    schema = re.search(r"AST-dump schema version:\n\s+- `(\d+)`", ident_text)
    if not release or not schema:
        raise SystemExit("svpp-contract-reference: REFUSED - the Contract Identity block names no release or no schema")
    values = {"release": release.group(1), "schema": schema.group(1), **{k: str(inv[k]) for k in
              ("count", "rules", "object", "scalar", "array", "samples")}}

    # F - the book's sentences
    sites = 0
    for page, pattern, keys in SITES:
        hits = re.findall(pattern, pages.get(page, ""))
        if len(hits) != 1:
            fails.append(f"F  {page}: the sentence /{pattern[:60]}/ is found {len(hits)} times, not once: re-point the site")
            continue
        sites += 1
        got = hits[0] if isinstance(hits[0], tuple) else (hits[0],)
        want = tuple(values[k] for k in keys)
        if got != want:
            fails.append(f"F  {page}: a sentence names {', '.join(f'{k} {g}' for k, g in zip(keys, got))}; "
                         f"the real {'values are' if len(keys) > 1 else 'value is'} {', '.join(want)}")
    if snippets_text is not None:
        pinned = SCHEMA_CONST.findall(snippets_text)
        if not pinned:
            fails.append(f"F  {SNIPPETS}: no SVPP_AST_SCHEMA_VERSION constant is found: re-point the site")
        elif set(pinned) != {values["schema"]}:
            fails.append(f"F  {SNIPPETS}: the examples pin schema {', '.join(sorted(set(pinned)))}; the contract's schema is {values['schema']}")
        else:
            sites += 1
    for page, text in sorted(pages.items()):
        for stale in sorted({r for r in ANY_RELEASE.findall(text) if r != values["release"]}):
            fails.append(f"F  {page}: \"currently `{stale}`\", and the contract's release is `{values['release']}`")

    if bank_text is not None:
        rows = [line.split("\t") for line in bank_text.split("\n") if line and not line.startswith("#")]
        want = (str(len(rows)), str(sum(1 for cells in rows if len(cells) > 4 and cells[4].strip())))
        hits = BANK_SENTENCE.findall(contract_text)
        if len(hits) != 1:
            fails.append(f"F  the contract: its sentence on the reproducer bank is found {len(hits)} times, not once")
        elif hits[0] != want:
            fails.append(f"F  the contract: the reproducer bank is said to hold {hits[0][0]} cases, {hits[0][1]} profiled; "
                         f"its manifest holds {want[0]} and {want[1]}")
        else:
            sites += 1

    # G - Known Gaps and the ledger
    open_rows = []
    for line in ledger_text.split("\n"):
        if line.startswith("| `SVPP-"):
            cells = [c.strip() for c in line.split("|")]
            if len(cells) > 7 and not cells[7].startswith("`Released`"):
                open_rows.append(cells[1].strip("`"))
    gaps = re.search(r"^## Known Gaps\n\n(.*?)^## ", contract_text, re.S | re.M)
    gaps_text = gaps.group(1) if gaps else ""
    if not gaps:
        fails.append("G  the contract has no Known Gaps section")
    elif open_rows:
        if gaps_text.lstrip().startswith("None"):
            fails.append(f"G  Known Gaps says None and the ledger holds open row(s): {', '.join(open_rows)}")
        fails.extend(f"G  Known Gaps does not name the open ledger row {row}" for row in open_rows if row not in gaps_text)
    trees, judged = 0, None
    if probe is not None:
        example_fails, trees, judged = check_examples(pages, probe)
        fails.extend(example_fails)
    return fails, {"rules": len(rules), "blocks": n_blocks, "rule_blocks": rule_blocks, "sites": sites, "trees": trees, "judged": judged,
                   "release": values["release"], "schema": values["schema"], "count": inv["count"], "open": len(open_rows)}


def check_sv_book(pages, snippets_text, contract_text, grammar_text="", reference_text=None):
    """Checks A, B, C, E and I for the SystemVerilog parser book. Returns (failure lines, derived blocks, rule blocks)."""
    fails, total, rule_total = [], 0, 0
    snippets = snippet_regions(snippets_text)
    rules, order = grammar_rules(grammar_text)
    if reference_text is not None:
        # A, for this grammar: the extractor's rules are the rules of the book's Grammar Reference, which another
        # script derives from the frontend's own reading of the grammar.
        listed = re.findall(r"^### `([A-Za-z_][A-Za-z_0-9]*)`$", reference_text, re.M)
        if listed != order:
            fails.append(f"A  the SystemVerilog grammar: the instrument reads {len(order)} rules and the book's derived Grammar "
                         f"Reference lists {len(listed)}, or in another order: the instrument does not read this grammar whole")
    for page in SV_PAGES:
        doc_fails, doc_blocks, doc_rules = check_document(f"the SystemVerilog book's {page}", pages.get(page, ""), rules, None, None,
                                                          snippets, page in SV_RUST_PAGES)
        fails.extend(doc_fails)
        total += doc_blocks
        rule_total += doc_rules
        if not doc_blocks:
            fails.append(f"B  the SystemVerilog book's {page}: no derived snippet block is found: re-point the page")
    schema = re.search(r"- SystemVerilog AST-dump schema version:\n\s+- `(\d+)`", contract_text)
    pinned = set(SV_SCHEMA_CONST.findall(snippets_text))
    if not schema or not pinned:
        fails.append(f"F  the SystemVerilog contract's schema or the constant in {SV_SNIPPETS} is not found: re-point the site")
    elif pinned != {schema.group(1)}:
        fails.append(f"F  {SV_SNIPPETS}: the examples pin schema {', '.join(sorted(pinned))}; the SystemVerilog contract's schema is {schema.group(1)}")
    return fails, total, rule_total


def check_published_identity(family, contract_text, component_text):
    """Check J: what a family's component publishes through the embedding API is its contract's Contract Identity block."""
    fails = []
    for name, constant, declared in IDENTITY_CONSTS:
        published, document = constant.findall(component_text), declared.search(contract_text)
        if len(published) != 1 or not document:
            fails.append(f"J  {family}: the {name} is not found once in the component and in the contract's Contract Identity block: re-point the site")
        elif published[0] != document.group(1):
            fails.append(f"J  {family}: the component publishes {name} {published[0]}; the contract's Contract Identity block says {document.group(1)}")
    return fails


def load():
    pages = {name: read(os.path.join(BOOK, name)) for name in sorted(os.listdir(os.path.join(ROOT, BOOK))) if name.endswith(".md")}
    return read(CONTRACT), read(GRAMMAR), read(MANIFEST), read(LEDGER), pages, read(BANK), read(SNIPPETS)


def rewrite(contract_text, grammar_text, manifest_text, bodies, stamps, snippets_text=None):
    rules, _ = grammar_rules(grammar_text)
    inv = inventory(manifest_text)
    lines, found = blocks(contract_text)
    snippets = snippet_regions(snippets_text) if snippets_text is not None else None
    changed = 0
    for begin, end, kind, names, stamp, _h2, heading in reversed(found):
        want = want_body(kind, names, rules, inv, snippets)
        if bodies and "\n".join(lines[begin + 1:end]) != want:
            lines[begin + 1:end] = want.split("\n")
            changed += 1
        if stamps and kind == "rules" and stamp != digest(want):
            lines[begin] = (f"<!-- BEGIN DERIVED svpp_contract_reference.py rules: {' '.join(names)} | prose-read-at: "
                            f"{digest(want)} -->")
            changed += 1
    return "\n".join(lines), changed, len(found)


def self_test():
    grammar = ('# a comment\n@entry: true\nfile := item* tail?\n-> {type: "file", items: $1}\n\nitem := a -> {kind: "a", body: $1}\n'
               '      | b -> {kind: "b", body: $1}\n# between rules\na := /x/ -> $text\nb := /y/\n')
    rows = [{"rule": "file", "branch_index": 0, "annotation_type": "return_object", "normalized_text": '{type: "file", items: $1}'},
            {"rule": "item", "branch_index": 0, "annotation_type": "return_object", "normalized_text": '{kind: "a", body: $1}'},
            {"rule": "item", "branch_index": 1, "annotation_type": "return_object", "normalized_text": '{kind: "b", body: $1}'},
            {"rule": "a", "branch_index": 0, "annotation_type": "return_scalar", "normalized_text": "$text"}]
    manifest = json.dumps({"samples": [1, 2], "declared_annotation_inventory": {"annotations": rows}})
    ledger = "| `SVPP-0001` | g | 1 | 1 | r | d | `Released` | n |\n"
    pages = {page: "" for page, _, _ in SITES}
    filled = {"release": "1.0.2", "schema": "3", "count": "4", "rules": "3", "object": "3", "scalar": "1", "array": "0", "samples": "2"}
    for page, pattern, keys in SITES:
        text = pattern
        for key in keys:
            text = re.sub(r"\((?:\\d\+|\[\\d\.\]\+)\)", filled[key], text, count=1)
        pages[page] += re.sub(r"\\(.)", r"\1", text) + "\n"
    skeleton = ("# C\n\n## Contract Identity\n- Parser release version:\n  - `1.0.2`\n- x AST-dump schema version:\n  - `3`\n"
                "- Annotation count:\n  - `4` (3 `return_object` + 1 `return_scalar` + 0 `return_array`; 3 distinct rules)\n\n"
                "## Release 1.0.1 Highlights\n\n```ebnf\nitem := old\n```\n\n## Reference\n\n### The root\n\n"
                "<!-- BEGIN DERIVED svpp_contract_reference.py rules: file item -->\n" + END + "\n\nprose\n\n"
                "<!-- BEGIN DERIVED svpp_contract_reference.py totals -->\n" + END + "\n\n## Known Gaps\n\nNone.\n\n## End\n")
    good, _, n = rewrite(skeleton, grammar, manifest, True, True)
    assert n == 2
    rules, order = grammar_rules(grammar)
    assert order == ["file", "item", "a", "b"] and rules["file"].startswith("@entry: true\nfile :=") and "between" not in rules["item"]
    cases = 0

    def expect(label, letter, contract=good, g=grammar, m=manifest, l=ledger, p=pages):
        nonlocal cases
        fails, _ = check(contract, g, m, l, p)
        letters = sorted({f[0] for f in fails})
        if letters != ([letter] if letter else []):
            raise SystemExit(f"self-test FAILED: {label}: wanted {letter or 'no failure'}, got {fails}")
        cases += 1

    expect("the good contract", None)
    expect("an annotation the extractor does not see", "A", m=json.dumps({"samples": [1, 2], "declared_annotation_inventory": {
        "annotations": rows[:3] + [{"rule": "a", "branch_index": 0, "annotation_type": "return_scalar", "normalized_text": "$0"}]}}))
    changed = grammar.replace("item* tail?", "item*")
    fails, _ = check(good, changed, manifest, ledger, pages)
    assert sorted({f[0] for f in fails}) == ["B", "C"], fails
    spliced, _, _ = rewrite(good, changed, manifest, True, False)
    expect("a rule changed, block spliced, prose not read again", "C", contract=spliced, g=changed)
    restamped, _, _ = rewrite(spliced, changed, manifest, False, True)
    expect("then restamped", None, contract=restamped, g=changed)
    expect("a hand-typed rule in a reference section", "B", contract=good.replace("prose\n", "prose\n\n```ebnf\nitem := a\n```\n"))
    expect("a hand-typed rule in a past release's section is history", None)
    expect("a grammar line reference", "E", contract=good.replace("prose\n", "per the grammar (line 12)\n"))
    expect("the identity count", "D", contract=good.replace("- `4` (3 `return_object`", "- `5` (3 `return_object`"))
    stale = dict(pages)
    stale["quickstart.md"] = stale["quickstart.md"].replace("`1.0.2`", "`1.0.1`")
    fails, _ = check(good, grammar, manifest, ledger, stale)
    assert fails and all(f[0] == "F" for f in fails), fails
    gone = dict(pages)
    gone["glossary.md"] = ""
    fails, _ = check(good, grammar, manifest, ledger, gone)
    assert sum("not once" in f for f in fails) == 3, fails
    opened = ledger + "| `SVPP-0002` | g | 1 | 1 | r | d | `Root Caused` | n |\n"
    expect("an open ledger row under Known Gaps: None", "G", l=opened)
    expect("an open ledger row that Known Gaps names", None, l=opened, contract=good.replace("None.\n", "One: SVPP-0002.\n"))
    try:
        check(good.replace(" rules: file item -->", " rules: file nosuch -->"), grammar, manifest, ledger, pages)
    except SystemExit:
        raise SystemExit("self-test FAILED: a block naming a missing rule must be a failure line, not a refusal")
    paged = dict(pages)
    paged["rules-top-level.md"] += "\n## A page\n\n```ebnf\nitem := a\n```\n"
    fails, _ = check(good, grammar, manifest, ledger, paged)
    assert [f[0] for f in fails] == ["B"] and "rules-top-level.md: 1 hand-typed" in fails[0], fails
    paged["rules-top-level.md"] = pages["rules-top-level.md"] + "\n## A page\n\n<!-- BEGIN DERIVED svpp_contract_reference.py rules: item -->\n" + END + "\n"
    spliced_page, _, _ = rewrite(paged["rules-top-level.md"], grammar, manifest, True, True)
    fails, facts = check(good, grammar, manifest, ledger, dict(paged, **{"rules-top-level.md": spliced_page}))
    assert not fails and facts["blocks"] == 3 and facts["rule_blocks"] == 2, (fails, facts)
    fails, _ = check(good, grammar, manifest, ledger, dict(paged, **{DERIVED_PAGE: "```ebnf\nitem := anything\n```\n"}))
    assert [f[0] for f in fails] == ["B", "C"], fails
    cases += 3
    work = scratch("svpp_contract_reference.selftest.")
    try:
        dump = os.path.join(work, "dump.json")
        with open(dump, "w", encoding="utf-8") as handle:
            json.dump({"content": {"Json": {"type": "file", "items": [{"kind": "a", "body": [[" "], "x"]}]}}}, handle)
        fake = os.path.join(work, "probe.sh")
        with open(fake, "w", encoding="utf-8") as handle:
            handle.write(f"#!/bin/bash\ncp '{dump}' \"$4\"\necho 'parse_full passed'\n")
        os.chmod(fake, 0o755)
        page = ("```bash\nprintf 'x\\n' > x.sv\nprobe --parse-dump-ast-pretty g x.sv x.json\n```\n\n"
                "```json\n{\"kind\": \"a\", \"body\": [[\" \"], \"x\"]}\n```\n\n```json\n\"kind\": \"a\"\n```\n")
        shown = {name: page for name in EXAMPLE_PAGES}
        assert printf_bytes("a\\n\\\\b") == b"a\n\\b" and printf_bytes("%s") is None
        fails, held, judged = check_examples(shown, fake)
        assert not fails and held == 2 * len(EXAMPLE_PAGES) and judged, (fails, held)
        stale = dict(shown, **{"json-carrier.md": page.replace('"x"]}', '"y"]}')})
        fails, held, judged = check_examples(stale, fake)
        assert len(fails) == 1 and fails[0].startswith("H  json-carrier.md: json block 1 is not in"), fails
        fails, held, judged = check_examples(dict(shown, **{"json-carrier.md": "no blocks"}), fake)
        assert len(fails) == 1 and "no input or no json block" in fails[0], fails
        fails, held, judged = check_examples(shown, os.path.join(work, "absent"))
        assert not fails and not judged
    finally:
        shutil.rmtree(work, ignore_errors=True)
    cases += 5
    source = ("mod x {\n    // BOOK-SNIPPET-BEGIN one\n    let a = 1;\n        let b = 2;\n    // BOOK-SNIPPET-END one\n"
              "    const SVPP_AST_SCHEMA_VERSION: u32 = 3;\n}\n")
    assert snippet_regions(source) == {"one": "let a = 1;\n    let b = 2;"}
    rusty = dict(pages)
    rusty["quickstart.md"] += "\n<!-- BEGIN DERIVED svpp_contract_reference.py snippet: one -->\n" + END + "\n"
    rusty["quickstart.md"], _, _ = rewrite(rusty["quickstart.md"], grammar, manifest, True, True, source)
    assert "```rust\nlet a = 1;\n    let b = 2;\n```" in rusty["quickstart.md"]
    fails, facts = check(good, grammar, manifest, ledger, rusty, snippets_text=source)
    assert not fails and facts["blocks"] == 3, (fails, facts)
    fails, _ = check(good, grammar, manifest, ledger, rusty, snippets_text=source.replace("let a = 1;", "let a = 9;"))
    assert [f[0] for f in fails] == ["B"] and "derived snippet block" in fails[0], fails
    fails, _ = check(good, grammar, manifest, ledger, dict(rusty, **{"quickstart.md": rusty["quickstart.md"] + "\n```rust\nlet typed = 0;\n```\n"}),
                     snippets_text=source)
    assert [f[0] for f in fails] == ["B"] and "hand-typed rust block" in fails[0], fails
    fails, _ = check(good, grammar, manifest, ledger, rusty, snippets_text=source.replace("u32 = 3;", "u32 = 2;"))
    assert [f[0] for f in fails] == ["F"] and "pin schema 2" in fails[0], fails
    fails, _ = check(good, grammar, manifest, ledger, dict(pages, **{"quickstart.md": pages["quickstart.md"]
                     + "\n<!-- BEGIN DERIVED svpp_contract_reference.py snippet: nosuch -->\n" + END + "\n"}), snippets_text=source)
    assert [f[0] for f in fails] == ["B"] and "names what no longer exists" in fails[0], fails
    sv_source = "fn t() {\n    // BOOK-SNIPPET-BEGIN minimal-module\n    const SV_AST_SCHEMA_VERSION: u32 = 34;\n    // BOOK-SNIPPET-END minimal-module\n}\n"
    sv_contract = "- SystemVerilog AST-dump schema version:\n  - `34` (x)\n"
    sv_page, _, _ = rewrite("# P\n\n<!-- BEGIN DERIVED svpp_contract_reference.py snippet: minimal-module -->\n" + END + "\n", grammar, manifest, True, True, sv_source)
    sv_pages = {page: sv_page for page in SV_PAGES}
    assert check_sv_book(sv_pages, sv_source, sv_contract) == ([], len(SV_PAGES), 0)
    fails, _, _ = check_sv_book(sv_pages, sv_source, sv_contract.replace("`34`", "`35`"))
    assert len(fails) == 1 and fails[0].startswith("F  ") and "pin schema 34" in fails[0], fails
    fails, _, _ = check_sv_book(dict(sv_pages, **{"examples-minimal-module.md": sv_page + "\n```rust\nlet x = 0;\n```\n"}), sv_source, sv_contract)
    assert len(fails) == 1 and "hand-typed rust block" in fails[0], fails
    fails, _, _ = check_sv_book(dict(sv_pages, **{"walking-the-ast.md": "no block"}), sv_source, sv_contract)
    assert len(fails) == 1 and "no derived snippet block" in fails[0], fails
    cases += 10
    # the SystemVerilog book's rules come from its own grammar, and the instrument is held to that grammar's Grammar Reference
    sv_grammar = "root := a b\n     -> {type: \"r\", x: $1}\n\na := /a/\nb := /b/\n"
    reference = "### `root`\n\n### `a`\n\n### `b`\n"
    ruled, _, _ = rewrite(sv_page + "\n<!-- BEGIN DERIVED svpp_contract_reference.py rules: root -->\n" + END + "\n", sv_grammar, manifest, True, True, sv_source)
    assert "root := a b" in ruled and "prose-read-at" in ruled
    assert check_sv_book(dict(sv_pages, **{"rules-top-level.md": ruled}), sv_source, sv_contract, sv_grammar, reference) == ([], len(SV_PAGES) + 1, 1)
    fails, _, _ = check_sv_book(dict(sv_pages, **{"rules-top-level.md": ruled}), sv_source, sv_contract, sv_grammar.replace("x: $1", "x: $2"), reference)
    assert sorted(f[0] for f in fails) == ["B", "C"], fails
    fails, _, _ = check_sv_book(dict(sv_pages, **{"rules-top-level.md": ruled + "\n```ebnf\na := /a/\n```\n"}), sv_source, sv_contract, sv_grammar, reference)
    assert len(fails) == 1 and "hand-typed rule definition" in fails[0], fails
    fails, _, _ = check_sv_book(dict(sv_pages, **{"rules-top-level.md": ruled}), sv_source, sv_contract, sv_grammar, reference + "### `c`\n")
    assert len(fails) == 1 and fails[0].startswith("A  ") and "reads 3 rules" in fails[0], fails
    cases += 4
    # item blocks: a signature, a type, a constant with a trailing comment; a name the source does not declare
    ITEM_SOURCES["t"] = "throwaway"
    ITEM_TEXT["t"] = ("/// doc\n#[derive(Debug)]\npub struct S {\n    /// field doc\n    #[serde(rename = \"k\")]\n    pub a: usize,\n}\n\n"
                      "pub const N: usize = 1; // one\n\npub fn f(\n    a: &str,\n) -> Result<(), E> {\n    body();\n}\n\npub struct T(u8);\n")
    want = ("```rust\npub fn f(\n    a: &str,\n) -> Result<(), E>;\n\npub struct S {\n    #[serde(rename = \"k\")]\n    pub a: usize,\n}\n\n"
            "pub const N: usize = 1; // one\n\npub struct T(u8);\n```")
    assert render_items("t", ["f", "S", "N", "T"]) == want, render_items("t", ["f", "S", "N", "T"])
    item_page, _, _ = rewrite("# P\n\n<!-- BEGIN DERIVED svpp_contract_reference.py item: t f S -->\n" + END + "\n", grammar, manifest, True, True, sv_source)
    assert check_document("p", item_page, {}, None, None, {}, True)[0] == []
    ITEM_TEXT["t"] = ITEM_TEXT["t"].replace("a: &str", "a: &[u8]")
    fails = check_document("p", item_page, {}, None, None, {}, True)[0]
    assert len(fails) == 1 and "derived item block is not what its source holds now" in fails[0], fails
    fails = check_document("p", item_page.replace("item: t f S", "item: t f Gone"), {}, None, None, {}, True)[0]
    assert len(fails) == 1 and "declared 0 times" in fails[0], fails
    fails = check_document("p", item_page.replace("item: t f S", "item: nosuch f"), {}, None, None, {}, True)[0]
    assert len(fails) == 1 and "item source `nosuch`" in fails[0], fails
    del ITEM_SOURCES["t"], ITEM_TEXT["t"]
    cases += 5
    bank = "# header\na.sv\tACCEPT\tc\tl\t\nb.sv\tREJECT\tc\tl\tsv_2023\n"
    said = good.replace("prose\n", "prose: the reproducer bank (2 cases, ACCEPT and REJECT, each with its clause and, for 1, the profile it is read under)\n")
    fails, _ = check(said, grammar, manifest, ledger, pages, bank)
    assert not fails, fails
    fails, _ = check(said, grammar, manifest, ledger, pages, bank + "c.sv\tACCEPT\tc\tl\t\n")
    assert [f[0] for f in fails] == ["F"] and "holds 3 and 1" in fails[0], fails
    fails, _ = check(good, grammar, manifest, ledger, pages, bank)
    assert [f[0] for f in fails] == ["F"] and "not once" in fails[0], fails
    cases += 6
    # J: the published identity
    component = ('pub const INTEGRATION_CONTRACT_VERSION: &str = "1.0.2";\npub const PARSER_RELEASE_VERSION: &str = "1.0.2";\n'
                 "pub const AST_DUMP_SCHEMA_VERSION: u32 = 3;\n")
    document = "- Contract version:\n  - `1.0.2`\n- Parser release version:\n  - `1.0.2`\n  - history: `1.0.1`\n- x AST-dump schema version:\n  - `3` (first release)\n"
    assert check_published_identity("f", document, component) == []
    fails = check_published_identity("f", document, component.replace("u32 = 3", "u32 = 4"))
    assert len(fails) == 1 and "publishes AST-dump schema 4" in fails[0] and "says 3" in fails[0], fails
    fails = check_published_identity("f", document.replace("  - `1.0.2`\n- Parser", "  - `1.0.3`\n- Parser"), component)
    assert len(fails) == 1 and "publishes contract version 1.0.2" in fails[0], fails
    fails = check_published_identity("f", document, component.replace("pub const PARSER_RELEASE_VERSION", "const PARSER_RELEASE_VERSION"))
    assert len(fails) == 1 and "re-point the site" in fails[0], fails
    cases += 4
    print(f"svpp-contract-reference: self-test OK ({cases} cases)")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if argv[:1] == ["render"]:
        rules, _ = grammar_rules(read(GRAMMAR))
        try:
            print(render_rules(rules, argv[1:]))
        except KeyError as gone:
            print(f"svpp-contract-reference: REFUSED - the grammar defines no rule named: {gone.args[0]}")
            return 2
        return 0
    contract, grammar, manifest, ledger, pages, bank, snippets_text = load()
    if argv[:1] in (["splice"], ["restamp"]):
        changed = total = 0
        documents = [(CONTRACT, contract, snippets_text)] + [(os.path.join(BOOK, page), text, snippets_text)
                                                             for page, text in sorted(pages.items()) if page != DERIVED_PAGE]
        documents = [doc + (grammar,) for doc in documents]
        sv_grammar = read(SV_GRAMMAR)
        documents += [(os.path.join(SV_BOOK, page), read(os.path.join(SV_BOOK, page)), read(SV_SNIPPETS), sv_grammar) for page in SV_PAGES]
        for path, body, source, grammar_of in documents:
            text, doc_changed, doc_total = rewrite(body, grammar_of, manifest, argv[0] == "splice", argv[0] == "restamp", source)
            if doc_changed:
                with open(os.path.join(ROOT, path), "w", encoding="utf-8") as handle:
                    handle.write(text)
            changed += doc_changed
            total += doc_total
        print(f"svpp-contract-reference: {argv[0]} - {changed} of {total} derived block(s) rewritten")
        return 0
    if argv and argv != ["--check"]:
        print(__doc__)
        return 2
    live = os.path.join(ROOT, "generated/systemverilog_preprocessor_return_annotations.json")
    probe = os.environ.get("PGEN_RELEASE_PROBE") or os.path.join(ROOT, PROBE)
    fails, facts = check(contract, grammar, manifest, ledger, pages, bank, probe, snippets_text)
    if os.path.exists(live):
        key = lambda r: (r["rule"], r["branch_index"], r["annotation_type"], r["normalized_text"])
        with open(live, encoding="utf-8") as handle:
            if sorted(map(key, json.load(handle)["annotations"])) != sorted(map(key, inventory(manifest)["rows"])):
                fails.append("D  the tracked inventory copy differs from generated/systemverilog_preprocessor_return_annotations.json")
    sv_fails, sv_blocks, sv_rule_blocks = check_sv_book({page: read(os.path.join(SV_BOOK, page)) for page in SV_PAGES}, read(SV_SNIPPETS),
                                                        read(SV_CONTRACT), read(SV_GRAMMAR), read(SV_REFERENCE))
    fails.extend(sv_fails)
    facts["blocks"] += sv_blocks
    facts["rule_blocks"] += sv_rule_blocks
    for family, document, component in COMPONENTS:
        fails.extend(check_published_identity(family, read(document), read(component)))
    for line in fails:
        print(f"svpp-contract-reference: FAIL {line}")
    if fails:
        print(f"svpp-contract-reference: {len(fails)} failure(s)")
        return 1
    print(f"svpp-contract-reference: OK (release {facts['release']}, schema {facts['schema']}, {facts['count']} annotations; "
          f"{facts['rules']} grammar rules read, {facts['blocks']} derived block(s) equal to a fresh render, "
          f"{facts['rule_blocks']} with their prose read against the present rules, {facts['sites']} registered sentence(s) held, "
          f"{facts['open']} open ledger row(s), {len(COMPONENTS)} published identities equal to their contracts; "
          + (f"{facts['trees']} example tree(s) of the book found in the release probe's dumps)" if facts["judged"]
             else f"the book's example trees NOT EVALUATED, no release probe at {os.path.relpath(probe, ROOT)})"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
