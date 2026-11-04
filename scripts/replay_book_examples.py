#!/usr/bin/env python3
"""PARSER-BOOK-LOCKSTEP.4 — replay every worked example in every per-parser book on the CURRENT release probe.

A worked example publishes an input and the JSON the parser emits for it. This tool parses the input with
`rust/target/release/parseability_probe --parse-dump-ast <grammar>` and looks for each published JSON block in the
dump: as the whole probe envelope, as the typed tree (`content.Json`), or as any subtree of it. A block written as
a `"key": value` fragment (the regex book's `"pattern": [...]`) matches when some object in the tree carries those
pairs. Verdicts per block:
  reproduces     — found in the dump, byte for byte as JSON values
  DIFFERS        — valid JSON, found nowhere in the dump: the page shows a tree the parser no longer emits
  abbreviated    — not valid JSON (an ellipsis, a comment): not machine-checkable, counted, never passed
  no-input       — the section names no input this tool can read
  parse-refused  — the probe refused the input (the page may document a refusal)
Inputs: a `## Input` code block (the SystemVerilog, svpp, VHDL and RTL books), its `## Reproducing the dump` probe line
for `--profile`; the regex book's input is the code span in each `##` heading.
Usage: python3 scripts/replay_book_examples.py [--probe BIN] [--book FAMILY] [--verbose]
Exit: 0 = no block DIFFERS; 1 = at least one DIFFERS; 2 = cannot evaluate (no probe)."""
import argparse, hashlib, json, os, re, subprocess, sys
from pathlib import Path

ROOT = Path(subprocess.run(["git", "-C", os.path.dirname(os.path.abspath(__file__)), "rev-parse", "--show-toplevel"],
                           capture_output=True, text=True).stdout.strip())
BOOKS = {"systemverilog_preprocessor": "input_block", "systemverilog": "input_block", "vhdl": "input_block",
         "rtl_frontend": "input_block", "rtl_const_expr": "input_block", "regex": "heading_span"}
SCRATCH = ROOT / "rust" / "target" / "parser_book_lockstep" / "replay"
FENCE = re.compile(r"^```([A-Za-z0-9_+-]*)\s*$")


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
            while j < len(lines) and not lines[j].startswith("```"):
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
    for cand in (body, "{" + body + "}"):
        try:
            v = json.loads(cand)
        except ValueError:
            continue
        return (None, False) if elided(v) else (v, cand is not body)
    return None, False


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
            pub, wrapped = load_json(body)
            rows.append((page, n, "abbreviated" if pub is None else ("reproduces" if any(found(pub, wrapped, d) for d in ok) else "DIFFERS"), ""))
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
        for c in ([""] if "``" in h2 else []) + re.findall(r"`([^`]+)`", h2) + re.findall(r"`([^`\n]+)`", prose):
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


def main():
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
        for page in sorted((ROOT / "docs" / f"{fam}_parser_book" / "src").glob("examples-*.md")):
            for pg, n, verdict, note in replay_page(probe, fam, page, a.verbose):
                total[verdict] = total.get(verdict, 0) + 1
                if verdict == "DIFFERS":
                    worst = 1
                if a.verbose or verdict in ("DIFFERS", "parse-refused", "no-input"):
                    print(f"  {verdict:13s} {pg.relative_to(ROOT)}:{n} {note}")
    print("REPLAY-EXAMPLES: " + " ".join(f"{k}={v}" for k, v in sorted(total.items()))
          + (f" NOT-EVALUATED (the probe does not embed the parser on disk): {', '.join(stale)}" if stale else ""))
    return worst


if __name__ == "__main__":
    sys.exit(main())
