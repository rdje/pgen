#!/usr/bin/env bash
# scripts/report_grammar_reference.sh — PARSER-BOOK-LOCKSTEP: every per-parser book carries a GRAMMAR REFERENCE that
# is a DERIVATION of the grammar it documents, so the book can never describe a grammar the parser no longer is.
#
# Provenance: the director, 2026-11-04 — "make sure sv pp specific mdbook is synced, in lockstep with svpp parser's EBNF
# to help any downstream consumer fully understand all the capabilities svpp has to offer. This is true for all PGEN
# parsers." Measured that day, before this script: only the json and rtl_const_expr books named every rule of their
# grammar; the systemverilog book left 708 of 1,721 rules unnamed, ebnf 121 of 138, semantic_annotation 93 of 124, vhdl
# 87 of 225, systemverilog_preprocessor 86 of 224 (among them every edition-gated form and the new tolerated spelling),
# rtl_frontend 53 of 169; the svpp book's per-rule chapter still said release 1.0.8, schema 6 and "the only profile"
# two releases after the grammar gained four profiles. No gate tied a book to its grammar: each book gate checks that
# named pages exist and that mdBook builds, and PARSER-BOOK-CURRENCY pins only the newest changelog release.
#
# ⭐ WHAT IS DERIVED, AND FROM WHAT. The page is rendered from the EBNF frontend's `raw_ast` — what the code generator
# reads (`ast_pipeline GRAMMAR --emit-raw-ast-json`, the envelope BASELINE-IDENTITY's `ebnf_raw_ast` digest is taken
# over) — never from a text scan of the grammar file, which would be a second reader of the language that can disagree
# with the first (a text scan read 0 rules in grammars/regex.ebnf, whose rules are written `name = …`; the raw AST
# holds 276). For every rule, in grammar order: the profiles it is live under (`@profiles`), the rules that reference
# it, whether it emits a typed shape (a `->` annotation) or the default envelope, and its definition rendered back to
# EBNF with every annotation the generator sees. Above them: the grammar's facts at a glance, the profile-gated rules,
# and every AST `type` / `kind` value with the rules that emit it. Comments never reach the raw AST, so the rationale
# the grammar file carries in comments stays there; the page links the file.
#
# ⭐ TWO TIERS, because the cheap one must run where no binary exists (the docs CI job builds none):
#   TIER 1 (no binary): the published block names the sha256 of the grammar BYTES it describes; a grammar file whose
#          bytes moved since is STALE. This is what makes a grammar edit carry its book in the same commit — the
#          director's lockstep — and it costs a hash.
#   TIER 2 (the debug ast_pipeline present): re-derive the block and DIFF it against what is published.
#   A missing binary is reported as tier 2 NOT EVALUATED, loudly — never as a pass of tier 2.
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): the exit code is the verdict; explains on stderr; deterministic; mutates
# tracked state only under --write; path-agnostic; no cargo, no network.
#   0 = rendered / written, or (--check) the published block is current
#   1 = evaluated and BREACHED (stale or different)
#   2 = could not evaluate (unknown family, no page, no block / two blocks, no binary for a render) — never a pass
#
# usage:
#   bash scripts/report_grammar_reference.sh FAMILY [--markdown]  # the derived block on stdout
#   bash scripts/report_grammar_reference.sh FAMILY --write       # splice a fresh block into the family's page
#   bash scripts/report_grammar_reference.sh FAMILY --check       # tier 1, then tier 2 when the binary is present
#   bash scripts/report_grammar_reference.sh --list               # the closed population: family -> grammar -> page
#   bash scripts/report_grammar_reference.sh --self-test
set -uo pipefail
ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)" || exit 2; cd "$ROOT" || exit 2
exec python3 -I - "$@" <<'PY'
import difflib, hashlib, json, os, re, subprocess, sys, tempfile

TAG = "grammar-reference"
ROOT = os.getcwd()
AST_PIPELINE = os.environ.get("PGEN_GRAMMAR_REFERENCE_AST_PIPELINE", "rust/target/debug/ast_pipeline")
# ⛔ THE POPULATION IS CLOSED: every docs/*_parser_book must appear here (the self-test refuses an unlisted book), and a
# family whose book does not yet carry its page is listed in PENDING by name — never silently skipped.
FAMILIES = {
    "ebnf": "grammars/ebnf.ebnf",
    "json": "grammars/json.ebnf",
    "regex": "grammars/regex.ebnf",
    "return_annotation": "grammars/return_annotation.ebnf",
    "rtl_const_expr": "grammars/rtl_const_expr.ebnf",
    "rtl_frontend": "grammars/rtl_frontend.ebnf",
    "semantic_annotation": "grammars/semantic_annotation.ebnf",
    "systemverilog": "grammars/systemverilog.ebnf",
    "systemverilog_preprocessor": "grammars/systemverilog_preprocessor.ebnf",
    "vhdl": "grammars/vhdl.ebnf",
}
END = "<!-- END DERIVED -->"
REF_CAP = 25          # "referenced by" lists at most this many rules, then says how many more (deterministic)
SHA_ROW = "| grammar bytes (sha256) — tier 1 compares this with the file |"


def page_of(family):
    return f"docs/{family}_parser_book/src/grammar-reference.md"


def begin_of(family):
    return f"<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh {family} --markdown -->"


def say(msg):
    print(f"{TAG}: {msg}", file=sys.stderr)


def sha256_bytes(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def raw_ast_of(grammar):
    """(raw_ast, None) or (None, reason). On-volume scratch (CLAUDE.md §13), never $TMPDIR."""
    binary = os.path.join(ROOT, AST_PIPELINE)
    if not (os.path.isfile(binary) and os.access(binary, os.X_OK)):
        return None, f"no executable {AST_PIPELINE}"
    scratch = os.path.join(ROOT, "rust", "target", "grammar_reference")
    os.makedirs(scratch, exist_ok=True)
    fd, out = tempfile.mkstemp(prefix="raw_ast.", suffix=".json", dir=scratch)
    os.close(fd)
    try:
        proc = subprocess.run([binary, os.path.join(ROOT, grammar), "--emit-raw-ast-json", out], capture_output=True)
        if proc.returncode != 0:
            return None, f"{AST_PIPELINE} refused {grammar} (rc {proc.returncode})"
        with open(out, encoding="utf-8") as fh:
            return json.load(fh)["raw_ast"], None
    except (OSError, ValueError, KeyError) as exc:
        return None, f"could not read the raw AST of {grammar}: {exc}"
    finally:
        try:
            os.remove(out)
        except OSError:
            pass


# ── rendering the code generator's view back to EBNF ─────────────────────────────────────────────────────────────
# Every character a page could not carry literally is escaped the way the grammars write it (`'\\f'`, `'\\v'` in
# grammars/regex.ebnf's `whitespace`): a raw carriage return in the page is turned into a newline by any reader that
# translates line endings, and the re-derived block then differs from the published one on no visible line (measured on
# the regex grammar's first derivation, 2026-11-04).
ESCAPES = {"\\": "\\\\", '"': '\\"', "\n": "\\n", "\t": "\\t", "\r": "\\r", "\x0c": "\\f", "\x0b": "\\v"}


def quoted(text):
    out = []
    for c in text:
        if c in ESCAPES:
            out.append(ESCAPES[c])
        elif ord(c) < 0x20 or ord(c) == 0x7f:
            out.append("\\x%02x" % ord(c))
        elif c in "\x85\u2028\u2029":
            out.append("\\u{%04x}" % ord(c))
        else:
            out.append(c)
    return '"' + "".join(out) + '"'


def lexical_item(item):
    return f"/{item['value']}/" if item.get("kind") == "regex" else quoted(str(item.get("value", "")))


def render_rule(rule):
    """(pre-lines, definition-lines) for one raw-AST rule: the rule-level annotations as the grammar writes them above
    the rule, then `name := alt` with each top-level alternative on its own line."""
    name = rule[0][1]
    pre, alts, depth, prefix = [], [[]], 0, ""
    for el in rule[1:]:
        kind, val = el[0], el[1]
        if kind == "semantic_annotation":
            pre.append(f"@{val[0]}: {val[1]}")
            continue
        if kind == "lexical_annotation":
            pol = "!" if val.get("polarity") == "forbid" else ""
            pre.append(f"[>{pol} " + ", ".join(lexical_item(i) for i in val.get("items", [])) + "]")
            continue
        cur = alts[-1]
        if kind == "operator":
            if val == "|" and depth == 0:
                alts.append([])
            elif val in ("*", "+", "?") and cur:
                cur[-1] += val
            elif val in ("!", "&"):
                prefix += val
            else:
                cur.append(val)
            continue
        if kind == "quantifier":
            if cur:
                cur[-1] += "{" + str(val) + "}"
            continue
        if kind == "group_open":
            depth += 1
            tok = "("
        elif kind == "group_close":
            depth -= 1
            tok = ")"
        elif kind == "rule_reference":
            tok = str(val)
        elif kind == "regex":
            tok = f"/{val}/"
        elif kind == "quoted_string":
            tok = quoted(str(val))
        elif kind in ("return_object", "return_array", "return_scalar"):
            tok = f"-> {val}"
        elif kind == "semantic_annotation_inline":
            tok = f"@{val[0]}: {val[1]}"
        else:
            tok = f"<{kind}: {json.dumps(val, sort_keys=True)}>"   # an element this renderer has not met: shown, never dropped
        cur.append(prefix + tok)
        prefix = ""
    lines = []
    for i, alt in enumerate(alts):
        body = " ".join(alt).replace("( ", "(").replace(" )", ")")
        lines.append((f"{name} := " if i == 0 else " " * (len(name) + 1) + "| ") + body)
    return pre, lines


def annotations_of(rule):
    return [el for el in rule[1:] if el[0] in ("return_object", "return_array", "return_scalar")]


def profiles_of(rule):
    for el in rule[1:]:
        if el[0] == "semantic_annotation" and el[1][0] == "profiles":
            try:
                return [str(p) for p in json.loads(el[1][1])]
            except ValueError:
                return [el[1][1]]
    return None


def semantic(rule, key):
    for el in rule[1:]:
        if el[0] == "semantic_annotation" and el[1][0] == key:
            return el[1][1]
    return None


KIND_RE = re.compile(r'\b(type|kind)\s*:\s*"((?:[^"\\]|\\.)+)"')


def anchor(name):
    """mdBook's heading id for `### \\`name\\``: lower-case, alphanumerics, `_` and `-` kept."""
    return "".join(c for c in name.lower() if c.isalnum() or c in "_-")


def cell(text):
    return text.replace("|", "\\|")


def group_rules(raw):
    """[(name, [statement, …])] in order of first appearance. A grammar may define one rule by several `name := …`
    statements, read as alternatives in order (grammars/json.ebnf's `value` has 7, grammars/rtl_const_expr.ebnf's
    `unary_expr` 5); the reference shows ONE entry per rule with every statement as written."""
    order, by = [], {}
    for r in raw:
        n = r[0][1]
        if n not in by:
            by[n] = []
            order.append(n)
        by[n].append(r)
    return [(n, by[n]) for n in order]


def render(family, raw, grammar_sha):
    rules = group_rules(raw)
    names = [n for n, _ in rules]
    defined = set(names)
    referenced_by = {n: [] for n in names}
    for r in raw:
        for el in r[1:]:
            if el[0] == "rule_reference" and el[1] in defined and r[0][1] not in referenced_by[el[1]]:
                referenced_by[el[1]].append(r[0][1])
    # a statement's @profiles gate; a rule is gated when any of its statements is
    gated = []
    for n, stmts in rules:
        gates = [profiles_of(st) for st in stmts]
        if any(g is not None for g in gates):
            union = []
            for g in gates:
                for q in g or []:
                    if q not in union:
                        union.append(q)   # the grammar's own order, first statement first
            gated.append((n, union if all(g is not None for g in gates) else None, gates))
    profiles = sorted({p for _, _, gates in gated for g in gates if g for p in g})
    default_profile = next((semantic(r, "default_profile") for r in raw if semantic(r, "default_profile")), None)
    entries = [n for n, stmts in rules if any(semantic(st, "entry") == "true" for st in stmts)]
    counts = {"return_object": 0, "return_array": 0, "return_scalar": 0}
    annotated = 0
    kinds = {}
    for n, stmts in rules:
        anns = [el for st in stmts for el in annotations_of(st)]
        annotated += bool(anns)
        for el in anns:
            counts[el[0]] += 1
            for field, value in KIND_RE.findall(el[1]):
                kinds.setdefault((value, field), [])
                if n not in kinds[(value, field)]:
                    kinds[(value, field)].append(n)
    canonical = json.dumps(raw, sort_keys=True, separators=(",", ":"))
    grammar = FAMILIES[family]
    statements = "" if len(raw) == len(rules) else f" (defined by {len(raw):,} statements: a rule may be written as several `name := …` statements, read as alternatives)"

    def gate_text(names_ps, gates, suffix=""):
        if names_ps is not None:
            return ", ".join(f"`{p}`" for p in names_ps) + suffix
        return "; ".join(f"statement {k + 1}: " + ("every profile" if g is None else ", ".join(f"`{p}`" for p in g)) for k, g in enumerate(gates))

    L = [begin_of(family), "",
         "## At a glance", "",
         "| fact | value |", "|---|---|",
         f"| grammar file | [`{grammar}`](https://github.com/rdje/pgen/blob/main/{grammar}) |",
         f"{SHA_ROW} `{grammar_sha}` |",
         f"| raw AST (sha256 of what the code generator reads; comments never reach it) | `{hashlib.sha256(canonical.encode()).hexdigest()}` |",
         f"| rules | {len(rules):,}{statements} |",
         f"| first rule | [`{names[0]}`](#{anchor(names[0])}) |" if names else "| first rule | — |",
         "| rules marked `@entry: true` | " + (", ".join(f"[`{n}`](#{anchor(n)})" for n in entries) or "—") + " |",
         "| `@default_profile` | " + (f"`{default_profile}`" if default_profile else "— (the grammar declares none)") + " |",
         "| profiles a rule is gated to (`@profiles`) | " + (", ".join(f"`{p}`" for p in profiles) or "— (no rule is profile-gated)") + " |",
         f"| profile-gated rules | {len(gated):,} |",
         f"| rules with a return annotation (`->`) | {annotated:,} |",
         f"| `->` annotations written in the grammar | {sum(counts.values()):,}: {counts['return_object']:,} `return_object`, "
         f"{counts['return_array']:,} `return_array`, {counts['return_scalar']:,} `return_scalar` (one per `->`; the generator's "
         "per-branch inventory lists one entry per alternative an annotation types, so it can count more) |",
         f"| AST `type` / `kind` values the annotations emit | {len(kinds):,} |", ""]
    if profiles:
        L += ["## Profiles", "",
              "A rule with no `@profiles` line is live under every profile. A gated rule is live only under the profiles it "
              "lists; under any other profile the parser behaves as if the rule did not exist.", "",
              "| profile | gated rules that list it |", "|---|---:|"]
        L += [f"| `{p}`{' (the default)' if p == default_profile else ''} | "
              f"{sum(any(g and p in g for g in gates) for _, _, gates in gated):,} |" for p in profiles]
        L += ["", "| gated rule | live only under |", "|---|---|"]
        L += [f"| [`{n}`](#{anchor(n)}) | {gate_text(ps, gates)} |" for n, ps, gates in gated]
        L.append("")
    if kinds:
        L += ["## AST shapes: every `type` / `kind` value and the rules that emit it", "",
              "| value | field | emitted by |", "|---|---|---|"]
        for (value, field), rs in sorted(kinds.items()):
            L.append(f"| `{cell(value)}` | `{field}` | " + ", ".join(f"[`{n}`](#{anchor(n)})" for n in rs) + " |")
        L.append("")
    L += ["## Every rule, in grammar order", "",
          "Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level "
          "annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return "
          "annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the "
          "grammar writes as several statements shows each statement, in order.", ""]
    gate_of = {n: (ps, gates) for n, ps, gates in gated}
    for n, stmts in rules:
        refs = referenced_by[n]
        shown = ", ".join(f"[`{x}`](#{anchor(x)})" for x in refs[:REF_CAP])
        if len(refs) > REF_CAP:
            shown += f", … and {len(refs) - REF_CAP:,} more"
        anns = [el for st in stmts for el in annotations_of(st)]
        body = []
        for st in stmts:
            pre, lines = render_rule(st)
            body += pre + lines
        L += [f"### `{n}`", "",
              "- live under: " + ("every profile (no `@profiles` gate)" if n not in gate_of else gate_text(*gate_of[n], suffix=" only")),
              "- referenced by: " + (shown or "no rule (a root of the grammar)"),
              "- emits: " + (f"a typed shape ({', '.join(sorted({a[0] for a in anns}))})" if anns else "the default envelope (no `->` annotation)"),
              *([f"- written as {len(stmts)} statements, read as alternatives in this order"] if len(stmts) > 1 else []),
              "", "```ebnf", *body, "```", ""]
    L.append(END)
    return "\n".join(L) + "\n"


# ── the published block ──────────────────────────────────────────────────────────────────────────────────────────
def published_block(family):
    """(block, None) or (None, reason)."""
    page = os.path.join(ROOT, page_of(family))
    if not os.path.isfile(page):
        return None, f"no published page at {page_of(family)}"
    text = open(page, encoding="utf-8").read()
    b = begin_of(family)
    if text.count(b) != 1 or text.count("\n" + END + "\n") < 1:
        return None, f"{page_of(family)} must carry exactly one `{b}` … `{END}` block (found {text.count(b)} begin markers)"
    i = text.index(b)
    j = text.index("\n" + END + "\n", i) + len(END) + 2
    return text[i:j], None


def check(family):
    grammar = FAMILIES[family]
    block, why = published_block(family)
    if block is None:
        say(f"REFUSED (2) — {family}: {why}")
        return 2
    m = re.search(re.escape(SHA_ROW) + r" `([0-9a-f]{64})` \|", block)
    if not m:
        say(f"REFUSED (2) — {family}: the block carries no grammar-bytes row; re-derive it with --write")
        return 2
    now = sha256_bytes(os.path.join(ROOT, grammar))
    if m.group(1) != now:
        say(f"STALE (1) — {family}: {grammar} is {now[:12]}…, the page describes {m.group(1)[:12]}…; the grammar moved "
            f"and its book did not. Re-derive: bash scripts/report_grammar_reference.sh {family} --write")
        return 1
    raw, why = raw_ast_of(grammar)
    if raw is None:
        say(f"OK tier 1 — {family}: the page describes the grammar's current bytes; tier 2 NOT EVALUATED ({why})")
        return 0
    fresh = render(family, raw, now)
    if fresh != block:
        diff = list(difflib.unified_diff(block.splitlines(), fresh.splitlines(), "published", "fresh", lineterm="", n=1))
        say(f"BREACHED (1) — {family}: the published block differs from a fresh derivation ({len(diff)} diff lines); "
            f"re-derive: bash scripts/report_grammar_reference.sh {family} --write")
        for line in diff[:40]:
            print("  " + line, file=sys.stderr)
        return 1
    say(f"OK tiers 1+2 — {family}: {page_of(family)} equals a fresh derivation of {grammar} ({len(group_rules(raw)):,} rules)")
    return 0


def write(family):
    grammar = FAMILIES[family]
    raw, why = raw_ast_of(grammar)
    if raw is None:
        say(f"REFUSED (2) — {family}: {why}")
        return 2
    block, why = published_block(family)
    if block is None:
        say(f"REFUSED (2) — {family}: {why} (write the page's hand-written introduction and an empty block first)")
        return 2
    page = os.path.join(ROOT, page_of(family))
    text = open(page, encoding="utf-8").read()
    fresh = render(family, raw, sha256_bytes(os.path.join(ROOT, grammar)))
    new = text.replace(block, fresh, 1)
    if new != text:
        open(page, "w", encoding="utf-8").write(new)
    say(f"{'wrote' if new != text else 'unchanged'} {page_of(family)} ({len(group_rules(raw)):,} rules)")
    return 0


def self_test():
    ok = True

    def arm(label, cond):
        nonlocal ok
        print(f"  {'ok ' if cond else 'BAD'} {label}")
        ok = ok and cond

    raw = [[["rule", "top"], ["semantic_annotation", ["default_profile", "a"]], ["rule_reference", "x"], ["operator", "*"],
            ["return_object", '{type: "top", items: $1}']],
           [["rule", "x"], ["semantic_annotation", ["profiles", '["b"]']], ["lexical_annotation", {"items": [{"kind": "regex", "value": "\\w"}], "polarity": "forbid"}],
            ["operator", "!"], ["quoted_string", 'q"'], ["regex", "[a-z]"], ["quantifier", "1,3"], ["operator", "|"],
            ["group_open", "("], ["rule_reference", "top"], ["operator", "|"], ["regex", "y"], ["group_close", ")"], ["operator", "?"]]]
    pre, lines = render_rule(raw[1])
    arm("rule-level annotations render above the rule", pre == ['@profiles: ["b"]', "[>! /\\w/]"])
    arm("alternatives, prefix/postfix operators, bounded quantifier and an inner | render as written",
        lines == ['x := !"q\\"" /[a-z]/{1,3}', "  | (top | /y/)?"])
    FAMILIES["selftest"] = "grammars/json.ebnf"
    out = render("selftest", raw, "0" * 64)
    arm("the block opens and closes with its markers", out.startswith(begin_of("selftest")) and out.rstrip().endswith(END))
    arm("a gated rule is listed under its profile, the default is marked", "| `b` | 1 |" in out and "`a`" in out)
    arm("every emitted kind is indexed to its rule", "| `top` | `type` | [`top`](#top) |" in out)
    arm("a reverse reference is published", "- referenced by: [`x`](#x)" in out)
    arm("a control character is escaped as the grammars write it, never written raw",
        quoted("\t\n\r\x0c\x0b\x01\u2028\\\"") == '"\\t\\n\\r\\f\\v\\x01\\u{2028}\\\\\\""')
    two = render("selftest2", [[["rule", "v"], ["rule_reference", "x"]], [["rule", "v"], ["rule_reference", "y"]], [["rule", "x"], ["regex", "a"]], [["rule", "y"], ["regex", "b"]]], "0" * 64) if FAMILIES.setdefault("selftest2", "grammars/json.ebnf") else ""
    del FAMILIES["selftest2"]
    arm("a rule written as two statements is ONE entry, both statements shown, counted once",
        two.count("### `v`") == 1 and "v := x\nv := y" in two and "| rules | 3 (defined by 4 statements" in two)
    arm("an unknown element is SHOWN, never dropped", "<mystery: " in render_rule([["rule", "z"], ["mystery", 1]])[1][0])
    import io
    held, sys.stderr = sys.stderr, io.StringIO()
    try:
        refused = check("selftest")
        said = sys.stderr.getvalue()
    finally:
        sys.stderr = held
    arm("--check REFUSES (2) a family whose page does not exist, and says why", refused == 2 and "no published page" in said)
    del FAMILIES["selftest"]
    books = sorted(os.path.basename(p)[: -len("_parser_book")] for p in
                   [os.path.join("docs", d) for d in os.listdir(os.path.join(ROOT, "docs"))] if p.endswith("_parser_book")
                   and os.path.isdir(os.path.join(ROOT, p)))
    arm(f"the population is closed: every docs/*_parser_book is a listed family ({len(books)} books)", sorted(FAMILIES) == books)
    arm("every listed family's grammar file exists", all(os.path.isfile(os.path.join(ROOT, g)) for g in FAMILIES.values()))
    print(f"{TAG}-SELF-TEST: {'pass' if ok else 'FAIL'}")
    return 0 if ok else 1


def main(argv):
    if argv[:1] == ["--self-test"]:
        return self_test()
    if argv[:1] == ["--list"]:
        for f, g in sorted(FAMILIES.items()):
            print(f"{f}\t{g}\t{page_of(f)}\t{'present' if os.path.isfile(os.path.join(ROOT, page_of(f))) else 'ABSENT'}")
        return 0
    if not argv or argv[0] not in FAMILIES:
        say(f"REFUSED (2) — the first argument must be one of: {', '.join(sorted(FAMILIES))} (got {argv[:1]})")
        return 2
    family, mode = argv[0], (argv[1] if len(argv) > 1 else "--markdown")
    if mode == "--check":
        return check(family)
    if mode == "--write":
        return write(family)
    if mode == "--markdown":
        raw, why = raw_ast_of(FAMILIES[family])
        if raw is None:
            say(f"REFUSED (2) — {family}: {why}")
            return 2
        sys.stdout.write(render(family, raw, sha256_bytes(os.path.join(ROOT, FAMILIES[family]))))
        return 0
    say(f"REFUSED (2) — unknown mode {mode!r} (--markdown, --write, --check)")
    return 2


sys.exit(main(sys.argv[1:]))
PY
