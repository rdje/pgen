#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.165 (2026-12-18): the corpora of every family, read before and after an engine change.

An engine change moves the text of every generated parser. The emission chain reads the SystemVerilog corpus alone, so
this tool reads the others: each text of a population is parsed by two release probes, `--a` (before) and `--b` (after),
`parseability_probe --parse-dump-ast GRAMMAR FILE OUT [--profile P]`, and the verdict (exit code) and the whole dumped
tree are compared.

Populations (any number, mixed):
  --dir DIR --ext .vhd,.vhdl  every file under DIR whose name ends with one of the extensions (none = every file)
  --lines FILE              one text per line (a line starting with `# ` and an empty line are skipped)
  --oracle-jsonl FILE       the PCRE2 compile oracle's cases, one JSON object per line: the text is `pattern` as written, also
                            under `hex` (since ROUTED-IN-5 every case asks the default-option question of its raw text;
                            regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py, UNSUPPORTED_SUFFIX_TOKENS)
  --samples FILE            a tracked contract's texts: `samples[].input` or `samples[].sample` (the AST shape contracts,
                            the generated-parity contracts), or `inputs[]` (the harness's curated lists)
A text from --lines, --oracle-jsonl or --samples is written to a file of its own, byte for byte, with no newline added. Texts are made
distinct before the run.

Output: one line `FAMILY-TREE-SWEEP: grammar=… profile=… texts=N accepted_a=… accepted_b=… verdict_moved=… ast_moved=…
errors=…` per profile, and with --out a TSV of every text that moved (profile, kind, the exit codes, the text or file).
Exit 0 when nothing moved and nothing failed to run; 1 when something moved; 2 on a usage error or when a probe could not
be run on some text (`errors`). `--self-test` reads one probe against itself (nothing may move) and checks the readers.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

def read_population(args):
    texts = []  # (label, bytes) for --lines/--hex-jsonl; (path, None) for --dir
    for d in args.dir or []:
        exts = tuple(args.ext.split(","))
        for p in sorted(Path(d).rglob("*")):
            if p.is_file() and p.name.endswith(exts):
                texts.append((str(p), None))
    for f in args.lines or []:
        for line in Path(f).read_bytes().split(b"\n"):
            if not line or line.startswith(b"# "):
                continue
            texts.append((line.decode("utf-8", "backslashreplace"), line))
    for f in args.oracle_jsonl or []:
        for line in Path(f).read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            pattern = json.loads(line)["pattern"]
            texts.append((pattern, pattern.encode("utf-8", "surrogateescape")))
    for f in args.samples or []:
        doc = json.loads(Path(f).read_text(encoding="utf-8"))
        items = doc.get("samples", doc.get("inputs", []))
        for item in items:
            text = item if isinstance(item, str) else item.get("input", item.get("sample", item.get("text")))
            if not isinstance(text, str):
                raise SystemExit(f"{f}: an item with no text: {json.dumps(item)[:120]}")
            texts.append((text, text.encode("utf-8")))
    seen, out = set(), []
    for label, raw in texts:
        key = raw if raw is not None else ("file", label)
        if key in seen:
            continue
        seen.add(key)
        out.append((label, raw))
    return out


def dump(probe, grammar, path, profile, work):
    out = os.path.join(work, hashlib.sha256((probe + path + str(profile)).encode()).hexdigest()[:16] + ".json")
    cmd = [probe, "--parse-dump-ast", grammar, path, out] + (["--profile", profile] if profile else [])
    try:
        p = subprocess.run(cmd, capture_output=True, timeout=120)
    except subprocess.TimeoutExpired:
        return "timeout", None
    tree = None
    if p.returncode == 0 and os.path.exists(out):
        try:
            tree = json.loads(Path(out).read_text(encoding="utf-8"))
        except ValueError:
            return "unreadable", None
    if os.path.exists(out):
        os.remove(out)
    # a probe built without the grammar's adapter (the `ebnf` one needs the `ebnf_dual_run` feature) exits 1 like a
    # refusal: read as an error, never as a verdict (2026-12-18, a release probe without it read 14 grammars as moved)
    if b"parseability adapter unavailable" in p.stderr:
        return "no_adapter", None
    if p.returncode not in (0, 1, 3):
        return f"rc{p.returncode}", None
    return p.returncode, tree


def sweep(args, texts, profile):
    work = tempfile.mkdtemp(prefix="family_sweep_", dir=args.work)
    def one(item):
        i, (label, raw) = item
        if raw is not None:
            path = os.path.join(work, f"t{i}")
            Path(path).write_bytes(raw)
        else:
            path = label
        ra, ta = dump(args.a, args.grammar, path, profile, work)
        rb, tb = dump(args.b, args.grammar, path, profile, work)
        if raw is not None:
            os.remove(path)
        return label, ra, rb, ta, tb
    counts = dict(texts=0, accepted_a=0, accepted_b=0, verdict_moved=0, ast_moved=0, errors=0)
    rows = []
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as ex:
        for label, ra, rb, ta, tb in ex.map(one, enumerate(texts)):
            counts["texts"] += 1
            if not isinstance(ra, int) or not isinstance(rb, int):
                counts["errors"] += 1
                rows.append((profile or "", "error", str(ra), str(rb), label))
                continue
            counts["accepted_a"] += ra == 0
            counts["accepted_b"] += rb == 0
            if ra != rb:
                counts["verdict_moved"] += 1
                rows.append((profile or "", "verdict", str(ra), str(rb), label))
            elif ra == 0 and ta != tb:
                counts["ast_moved"] += 1
                rows.append((profile or "", "tree", str(ra), str(rb), label))
    os.rmdir(work)
    return counts, rows


def self_test(args):
    fails = 0
    with tempfile.TemporaryDirectory() as d:
        lines = Path(d) / "l.txt"
        lines.write_bytes(b"# a comment\na\n\nb\na\n")
        hexed = Path(d) / "h.jsonl"
        hexed.write_text('{"pattern": "61 5c 00 62", "compile": {"options": ["B", "hex"]}}\n'
                         '{"pattern": "61", "compile": {"options": ["hex"]}}\n'
                         '{"pattern": "61", "compile": {"options": []}}\n', encoding="utf-8")
        contract = Path(d) / "c.json"
        contract.write_text('{"samples": [{"input": "x"}, {"sample": "y"}, {"input": "a"}]}', encoding="utf-8")
        curated = Path(d) / "i.json"
        curated.write_text('{"inputs": ["z", {"input": "x"}]}', encoding="utf-8")
        ns = argparse.Namespace(dir=None, ext="", lines=[str(lines)], oracle_jsonl=[str(hexed)],
                                samples=[str(contract), str(curated)])
        got = [raw for _, raw in read_population(ns)]
        want = [b"a", b"b", b"61 5c 00 62", b"61", b"x", b"y", b"z"]
        ok = got == want
        print(f"  {'ok' if ok else 'FAIL'}  readers: comments and empty lines skipped, `pattern` read as written, texts distinct ({got})")
        fails += not ok
    if args.a:
        ns = argparse.Namespace(a=args.a, b=args.a, grammar=args.grammar or "regex", jobs=2, work=None)
        counts, rows = sweep(ns, [("a(b)c", b"a(b)c"), ("(", b"(")], None)
        ok = counts["verdict_moved"] == 0 and counts["ast_moved"] == 0 and counts["accepted_a"] == 1 and counts["errors"] == 0
        print(f"  {'ok' if ok else 'FAIL'}  one probe against itself: nothing moves, one accepted ({counts})")
        fails += not ok
    print(f"FAMILY-TREE-SWEEP-SELF-TEST: {'pass' if not fails else 'FAIL'}")
    return 1 if fails else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--a"); ap.add_argument("--b"); ap.add_argument("--grammar")
    ap.add_argument("--profile", action="append", help="repeatable; none = the grammar's default")
    ap.add_argument("--dir", action="append"); ap.add_argument("--ext", default="")
    ap.add_argument("--lines", action="append"); ap.add_argument("--oracle-jsonl", action="append")
    ap.add_argument("--samples", action="append")
    ap.add_argument("--out"); ap.add_argument("--jobs", type=int, default=3); ap.add_argument("--work")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test(args)
    if not (args.a and args.b and args.grammar):
        ap.error("--a, --b and --grammar are required")
    texts = read_population(args)
    if not texts:
        ap.error("the population is empty")
    worst, all_rows = 0, []
    for profile in args.profile or [None]:
        counts, rows = sweep(args, texts, profile)
        all_rows += rows
        print("FAMILY-TREE-SWEEP: grammar=%s profile=%s %s" % (args.grammar, profile or "default",
              " ".join(f"{k}={v}" for k, v in counts.items())))
        if counts["errors"]:
            worst = max(worst, 2)
        elif counts["verdict_moved"] or counts["ast_moved"]:
            worst = max(worst, 1)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write("profile\tkind\trc_a\trc_b\ttext_or_file\n")
            for r in all_rows:
                f.write("\t".join(x.replace("\t", "\\t").replace("\n", "\\n") for x in r) + "\n")
    return worst


if __name__ == "__main__":
    sys.exit(main())
