#!/usr/bin/env python3
"""PARSER-BOOK-LOCKSTEP.4 — replay every worked example in every per-parser book on the CURRENT release probe.

A worked example publishes an input and the JSON the parser emits for it. This tool parses the input with
`rust/target/release/parseability_probe --parse-dump-ast <grammar>` and looks for each published JSON block in the
dump: as the whole probe envelope, as the typed tree (`content.Json`), or as any subtree of it. A block written as
a `"key": value` fragment (the regex book's `"pattern": [...]`) matches when some object in the tree carries those
pairs. Verdicts per block:
  reproduces     — found in the dump, byte for byte as JSON values
  matches        — valid JSON holding elisions (a `"..."` / `"…"` key, value or list element), found in the dump as a
                   PATTERN: every pair the block states is in the tree, an elision stands for what it leaves out
  DIFFERS        — valid JSON, found nowhere in the dump: the page shows a tree the parser no longer emits
  abbreviated    — not valid JSON (a comment, a bare ellipsis): not machine-checkable, counted, never passed
  unpaired       — on a page that is not an example page, found in the dump of no input of its own `##` section
  no-input       — the section names no input this tool can read
  parse-refused  — the probe refused the input (the page may document a refusal)
Inputs: a `## Input` code block (the SystemVerilog, svpp, VHDL and RTL books), its `## Reproducing the dump` probe line
for `--profile`; the regex book's input is the code span in each `##` heading. A page listed in SECTION_PAGES is read by
section: each JSON block is looked for in the dump of every input its `##` section shows (a fenced block in the family's
language, or the `printf '…' > file` line of a probe command), under the profile a probe line names or each profile in
turn. On a `strict` page a block found nowhere DIFFERS; on a `report` page it is `unpaired`, counted and listed.
Usage: python3 scripts/replay_book_examples.py [--probe BIN] [--book FAMILY] [--verbose]
Exit: 0 = no block DIFFERS; 1 = at least one DIFFERS; 2 = cannot evaluate (no probe)."""
import argparse, hashlib, json, os, re, subprocess, sys
from pathlib import Path

ROOT = Path(subprocess.run(["git", "-C", os.path.dirname(os.path.abspath(__file__)), "rev-parse", "--show-toplevel"],
                           capture_output=True, text=True).stdout.strip())
BOOKS = {"systemverilog_preprocessor": "input_block", "systemverilog": "input_block", "vhdl": "input_block",
         "rtl_frontend": "input_block", "rtl_const_expr": "input_block", "regex": "heading_span"}
# pages that are not example pages, read by section: {family: {page: "strict" | "report"}}
SECTION_PAGES = {"systemverilog_preprocessor": {"json-carrier.md": "strict"}, "systemverilog": {"json-carrier.md": "strict"}}
# the fence language of an input block, and the profiles tried in turn when no probe line names one
SECTION_INPUT = {"systemverilog_preprocessor": ("systemverilog", ["sv_2017", "sv_2023", "sv_2023_tolerant", "verilog_2005"]),
                 "systemverilog": ("systemverilog", ["sv_2017", "sv_2023", "sv_2023_tolerant", "verilog_2005"])}
ELISION = ("...", "…")
SCRATCH = ROOT / "rust" / "target" / "parser_book_lockstep" / "replay"
FENCE = re.compile(r"^```([A-Za-z0-9_+-]*)\s*$")
# A closing fence holds nothing but spaces or tabs after its backticks (CommonMark 0.31.2 §4.5, as mdBook renders it;
# REPO-HYGIENE.6): a line of the block that starts with three backticks and goes on is the block's text.
FENCE_CLOSE = re.compile(r"^`{3,}[ \t]*$")


def blocks(text):
    """[(line, lang, body, heading_level2, heading_any)] for every fenced block, with the headings above it."""
    out, lines, i, h2, hany = [], text.split("\n"), 0, "", ""
    while i < len(lines):
        l = lines[i]
        if l.startswith("## "):
            h2 = hany = l
        elif l.startswith("#"):
            hany = l
        m = FENCE.match(l)
        if m:
            j = i + 1
            while j < len(lines) and not FENCE_CLOSE.match(lines[j]):
                j += 1
            out.append((i + 1, m.group(1), "\n".join(lines[i + 1:j]), h2, hany))
            i = j
        i += 1
    return out


def elided(v):
    """A block that elides part of the tree on purpose (a `"..."` key or value) is an abbreviation, not a claim."""
    if isinstance(v, dict):
        return any(k in ("...", "…") or elided(x) for k, x in v.items())
    if isinstance(v, list):
        return any(elided(x) for x in v)
    return v in ("...", "…")


def load_json(body):
    """(value, wrapped) for a block that states a whole value or `"key": value` pairs; (None, False) when it elides part of
    the tree or is not JSON. `load_pattern` reads the elided ones."""
    for cand in (body, "{" + body + "}"):
        try:
            v = json.loads(cand)
        except ValueError:
            continue
        return (None, False) if elided(v) else (v, cand is not body)
    return None, False


def load_pattern(body):
    """(value, wrapped) for a block that is JSON and elides part of the tree; (None, False) otherwise."""
    for cand in (body, "{" + body + "}"):
        try:
            v = json.loads(cand)
        except ValueError:
            continue
        return (v, cand is not body) if elided(v) else (None, False)
    return None, False


def pattern_matches(pat, value):
    """`pat` read as a pattern over `value`: an elision string matches anything; an object with no elision key matches an
    object holding exactly its pairs; an object WITH an elision key is abridged, and matches when its stated pairs are
    together on the value or on one object below it (the page left out the levels between); a list matches element by
    element, an elision element standing for any run of elements."""
    if isinstance(pat, str) and pat in ELISION:
        return True
    if isinstance(pat, dict):
        stated = {k: v for k, v in pat.items() if k not in ELISION}
        if not stated:
            return True  # {"...": "words"}: something the page does not show
        if len(stated) == len(pat):
            return isinstance(value, dict) and set(value) == set(stated) and all(pattern_matches(v, value[k]) for k, v in stated.items())
        return any(isinstance(d, dict) and all(k in d and pattern_matches(v, d[k]) for k, v in stated.items()) for d in subtrees(value))
    if isinstance(pat, list):
        if not isinstance(value, list):
            return False

        def run(i, j):
            if i == len(pat):
                return j == len(value)
            if isinstance(pat[i], str) and pat[i] in ELISION:
                return any(run(i + 1, k) for k in range(j, len(value) + 1))
            return j < len(value) and pattern_matches(pat[i], value[j]) and run(i + 1, j + 1)
        return run(0, 0)
    return pat == value


def found_pattern(pat, wrapped, dump):
    tree = dump.get("content", {}).get("Json", dump) if isinstance(dump, dict) else dump
    for st in subtrees(tree):
        if wrapped:
            if isinstance(st, dict) and all(k in st and pattern_matches(v, st[k]) for k, v in pat.items() if k not in ELISION):
                return True
        elif pattern_matches(pat, st):
            return True
    return False


def judge(body, dumps):
    """The verdict of one JSON block against the dumps of its candidate inputs: reproduces, matches, DIFFERS or abbreviated."""
    pub, wrapped = load_json(body)
    if pub is not None:
        return "reproduces" if any(found(pub, wrapped, d) for d in dumps) else "DIFFERS"
    pat, wrapped = load_pattern(body)
    if pat is None:
        return "abbreviated"
    return "matches" if any(found_pattern(pat, wrapped, d) for d in dumps) else "DIFFERS"


def printf_text(payload):
    """The text a shell `printf '<payload>'` writes: the escapes \\n \\t \\r \\\\ and %%; anything else refuses (None)."""
    out, i = [], 0
    while i < len(payload):
        c = payload[i]
        if c == "\\" and i + 1 < len(payload):
            n = payload[i + 1]
            if n not in "ntr\\":
                return None
            out.append({"n": "\n", "t": "\t", "r": "\r", "\\": "\\"}[n])
            i += 2
        elif c == "%":
            if payload[i + 1:i + 2] != "%":
                return None
            out.append("%")
            i += 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def replay_sections(probe, family, page, mode):
    """A page that is not an example page: each JSON block against every input its `##` section shows."""
    language, profiles = SECTION_INPUT[family]
    bl = blocks(page.read_text(encoding="utf-8"))
    by_section = {}
    for n, lang, body, h2, _ in bl:
        entry = by_section.setdefault(h2, {"inputs": [], "named": None})
        if lang == language:
            entry["inputs"].append(body + "\n")
        elif lang in ("bash", "sh", "shell") and "parseability_probe" in body:
            m = re.search(r"^printf '(.*)' > \S+\s*$", body, re.M)
            text = printf_text(m.group(1)) if m else None
            if text is not None:
                entry["inputs"].append(text)
            named = re.search(r"--profile\s+(\S+)", body)
            if named:
                entry["named"] = named.group(1)
    rows, cache = [], {}
    for n, lang, body, h2, _ in bl:
        if lang != "json":
            continue
        entry = by_section[h2]
        if load_json(body)[0] is None and load_pattern(body)[0] is None:
            rows.append((page, n, "abbreviated", "")); continue
        if not entry["inputs"]:
            rows.append((page, n, "no-input", h2[:60])); continue
        if h2 not in cache:
            tried = [entry["named"]] if entry["named"] else profiles
            cache[h2] = [d for text in entry["inputs"] for p in tried for d, _ in [parse(probe, family, text, ["--profile", p])] if d is not None]
        verdict = judge(body, cache[h2]) if cache[h2] else "parse-refused"
        if verdict == "DIFFERS" and mode == "report":
            verdict = "unpaired"
        rows.append((page, n, verdict, h2[:60] if verdict in ("unpaired", "DIFFERS", "parse-refused") else ""))
    return rows


def subtrees(v):
    yield v
    if isinstance(v, dict):
        for x in v.values():
            yield from subtrees(x)
    elif isinstance(v, list):
        for x in v:
            yield from subtrees(x)


def found(pub, wrapped, dump):
    tree = dump.get("content", {}).get("Json", dump) if isinstance(dump, dict) else dump
    if pub == dump:
        return True
    for st in subtrees(tree):
        if st == pub:
            return True
        if wrapped and isinstance(st, dict) and isinstance(pub, dict) and all(k in st and st[k] == v for k, v in pub.items()):
            return True
    return False


def parse(probe, grammar, text, flags):
    SCRATCH.mkdir(parents=True, exist_ok=True)
    key = hashlib.sha1((grammar + "\0" + text + "\0" + " ".join(flags)).encode()).hexdigest()[:16]
    src, out = SCRATCH / f"{key}.in", SCRATCH / f"{key}.json"
    src.write_text(text, encoding="utf-8")
    p = subprocess.run([probe, "--parse-dump-ast", grammar, str(src), str(out), *flags], capture_output=True, cwd=ROOT, timeout=120)
    if p.returncode != 0 or not out.exists():
        return None, (p.stderr.decode("utf-8", "replace").strip().splitlines() or ["(no message)"])[-1][:200]
    return json.loads(out.read_text()), None


def profile_flags(page_blocks):
    for _, lang, body, _, _ in page_blocks:
        if lang in ("bash", "sh", "shell") and "parseability_probe" in body:
            m = re.search(r"--profile\s+(\S+)", body)
            return ["--profile", m.group(1)] if m else []
    return []


def replay_page(probe, family, page, verbose):
    text = page.read_text(encoding="utf-8")
    bl = blocks(text)
    rows = []
    if BOOKS[family] == "input_block":
        inputs = [(n, b) for n, lang, b, h2, _ in bl if h2.strip().lower().startswith("## input") and lang not in ("bash", "sh", "json", "")]
        inputs += [(n, b) for n, lang, b, h2, _ in bl if h2.strip().lower().startswith("## input") and lang == "" and (n, b) not in inputs]
        if not inputs:
            return [(page, n, "no-input", "") for n, lang, _, _, _ in bl if lang == "json"]
        flags = profile_flags(bl)
        # the input as the page states it: with a trailing newline (most pages say so) and without (rtl_const_expr's `42`)
        dumps = [d for d in (parse(probe, family, inputs[0][1] + "\n", flags), parse(probe, family, inputs[0][1], flags))]
        ok = [d for d, _ in dumps if d is not None]
        for n, lang, body, h2, _ in bl:
            if lang != "json":
                continue
            if not ok:
                rows.append((page, n, "parse-refused", dumps[0][1])); continue
            rows.append((page, n, judge(body, ok), ""))
        return rows
    # regex: the candidate inputs are the code spans of the `##` heading the block sits under and of the prose between
    # that heading's previous block and this one ("exact probe output for `(?(1)y|n)`"); a block reproduces when one of
    # them parses to a tree that contains it. The block is classified FIRST: an abbreviation is never parsed against.
    lines = text.split("\n")
    prev_end = 0
    for n, lang, body, h2, _ in bl:
        if lang != "json":
            prev_end = n + body.count("\n") + 1
            continue
        pub, wrapped = load_json(body)
        if pub is None:
            rows.append((page, n, "abbreviated", ""))
            prev_end = n + body.count("\n") + 1
            continue
        prose = "\n".join(lines[prev_end:n - 1])
        cands = []
        # The empty input: an empty code span in the heading, or a heading that says so in words (the regex book's "Empty regex
        # (zero-length input)" since 45bcb5099 dropped the span, which renders as two backticks; PARSER-BOOK-LOCKSTEP, 2026-12-18).
        empty = "``" in h2 or "zero-length input" in h2
        for c in ([""] if empty else []) + re.findall(r"`([^`]+)`", h2) + re.findall(r"`([^`\n]+)`", prose):
            if c not in cands:
                cands.append(c)
        prev_end = n + body.count("\n") + 1
        if not cands:
            rows.append((page, n, "no-input", h2[:60])); continue
        hits, refused = [], []
        for c in cands:
            dump, err = parse(probe, family, c, [])
            if dump is None:
                refused.append(c)
            elif found(pub, wrapped, dump):
                hits.append(c)
        if hits:
            rows.append((page, n, "reproduces", hits[0]))
        elif len(refused) == len(cands):
            rows.append((page, n, "parse-refused", ", ".join(repr(c) for c in cands)[:120]))
        else:
            rows.append((page, n, "DIFFERS", "tried " + ", ".join(repr(c) for c in cands)[:150]))
    return rows


def self_test():
    """The pattern reading and the printf decoder, each passing and failing, on values written here."""
    tree = {"kind": "a", "items": [{"kind": "d", "body": {"kind": "t", "v": "1"}}, {"kind": "m", "body": {"deep": {"x": {"lvl": "mul", "leaf": 42}}}}]}
    cases = [
        (pattern_matches("...", tree), True, "an elision string matches anything"),
        (pattern_matches({"kind": "a", "items": "…"}, tree), True, "an object with exactly the stated keys, one value elided"),
        (pattern_matches({"kind": "a"}, tree), False, "an object without an elision key must hold exactly its pairs"),
        (pattern_matches({"kind": "a", "...": "the items"}, tree), True, "an abridged object holding its stated pair"),
        (pattern_matches({"kind": "b", "...": "x"}, tree), False, "an abridged object whose stated pair is nowhere"),
        (pattern_matches([{"kind": "d", "body": {"kind": "t", "v": "1"}}, "..."], tree["items"]), True, "a list with an elided tail"),
        (pattern_matches([{"kind": "d", "body": {"kind": "t", "v": "2"}}, "..."], tree["items"]), False, "a list whose stated element differs"),
        (pattern_matches(["...", {"kind": "m", "...": "body"}], tree["items"]), True, "a list with an elided head"),
        (pattern_matches([{"kind": "m", "...": "body"}], tree["items"]), False, "a list of another length"),
        (pattern_matches({"...": "levels left out", "x": {"lvl": "mul", "leaf": 42}}, tree["items"][1]), True, "stated pairs found on an object below"),
        (pattern_matches({"...": "levels left out", "x": {"lvl": "add", "leaf": 42}}, tree["items"][1]), False, "stated pairs found on no object below"),
        (found_pattern({"items": [{"kind": "d", "body": {"...": "t"}}, "..."]}, True, {"content": {"Json": tree}}), True, "stated pairs on some object of a dump"),
        (found_pattern({"items": [{"kind": "z", "body": {"...": "t"}}, "..."]}, True, {"content": {"Json": tree}}), False, "stated pairs on no object of a dump"),
        (load_pattern('{"a": 1}')[0], None, "a block with no elision is not a pattern"),
        (load_json('{"a": "..."}')[0], None, "a block with an elision is not an exact value"),
        (judge('{"a": /* c */ 1}', [tree]), "abbreviated", "a block that is not JSON is judged by nothing"),
        (judge('{"kind": "d", "body": {"kind": "t", "v": "1"}}', [{"content": {"Json": tree}}]), "reproduces", "an exact block found"),
        (judge('{"kind": "d", "body": {"kind": "t", "v": "9"}}', [{"content": {"Json": tree}}]), "DIFFERS", "an exact block not found"),
        (judge('{"kind": "d", "body": {"kind": "t", "...": "v"}}', [{"content": {"Json": tree}}]), "matches", "a pattern found"),
        (judge('{"kind": "d", "body": {"kind": "u", "...": "v"}}', [{"content": {"Json": tree}}]), "DIFFERS", "a pattern not found"),
        (printf_text("`define A 1\\n"), "`define A 1\n", "printf decodes a newline"),
        (printf_text("100%%\\t"), "100%\t", "printf decodes a percent sign and a tab"),
        (printf_text("%s"), None, "printf with a conversion is refused"),
        (blocks("```sv\n```x\n```\n")[0][2], "```x", "a line of a block that starts with three backticks and goes on is text"),
    ]
    bad = [(label, got, want) for got, want, label in cases if got != want]
    for label, got, want in bad:
        print(f"REPLAY-EXAMPLES: self-test FAILED: {label}: got {got!r}, wanted {want!r}")
    print(f"REPLAY-EXAMPLES: self-test {'FAILED' if bad else 'OK'} ({len(cases)} cases)")
    return 1 if bad else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--probe", default="rust/target/release/parseability_probe")
    ap.add_argument("--book", choices=sorted(BOOKS))
    ap.add_argument("--verbose", action="store_true")
    ap.add_argument("--require-current-probe", action="store_true",
                    help="replay a family only when the probe embeds the generated parser on disk (its --parser-fingerprint "
                         "equals the sha256 of generated/<family>_parser.rs); a stale probe's family is NOT EVALUATED, by name")
    a = ap.parse_args()
    probe = str(ROOT / a.probe)
    if not os.access(probe, os.X_OK):
        print(f"REPLAY-EXAMPLES: REFUSED (2) — no executable {a.probe}", file=sys.stderr)
        return 2
    fams = [a.book] if a.book else sorted(BOOKS)
    stale = []
    if a.require_current_probe:
        fp = subprocess.run([probe, "--parser-fingerprint"], capture_output=True, text=True, cwd=ROOT)
        try:
            embedded = json.loads(fp.stdout)["parsers"]
        except (ValueError, KeyError):
            print(f"REPLAY-EXAMPLES: REFUSED (2) — {a.probe} printed no parser fingerprint", file=sys.stderr)
            return 2
        for fam in list(fams):
            src = ROOT / "generated" / f"{fam}_parser.rs"
            disk = hashlib.sha256(src.read_bytes()).hexdigest() if src.exists() else None
            if disk is None or embedded.get(fam) != disk:
                stale.append(fam)
                fams.remove(fam)
    total = {}
    worst = 0
    for fam in fams:
        src = ROOT / "docs" / f"{fam}_parser_book" / "src"
        rows = [row for page in sorted(src.glob("examples-*.md")) for row in replay_page(probe, fam, page, a.verbose)]
        for name, mode in sorted(SECTION_PAGES.get(fam, {}).items()):
            rows.extend(replay_sections(probe, fam, src / name, mode))
        for pg, n, verdict, note in rows:
            total[verdict] = total.get(verdict, 0) + 1
            if verdict == "DIFFERS":
                worst = 1
            if a.verbose or verdict in ("DIFFERS", "parse-refused", "no-input", "unpaired"):
                print(f"  {verdict:13s} {pg.relative_to(ROOT)}:{n} {note}")
    print("REPLAY-EXAMPLES: " + " ".join(f"{k}={v}" for k, v in sorted(total.items()))
          + (f" NOT-EVALUATED (the probe does not embed the parser on disk): {', '.join(stale)}" if stale else ""))
    return worst


if __name__ == "__main__":
    sys.exit(main())
