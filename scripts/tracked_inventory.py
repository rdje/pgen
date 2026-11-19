#!/usr/bin/env python3
"""Every tracked file in one class, by an ordered rule that names its evidence: the inventory of REPO-HYGIENE.3 item 2.

The director's rule of 2026-11-18 (docs/decisions/project_generated_artifacts_stay_out_of_git.md): a file a command writes
again is never tracked. Removing the tracking that remains needs to know, for every tracked file, what it is. This script
answers that from rules, never from a hand list, and it says what it has NOT read instead of guessing.

  tracked_inventory.py                 the counts per class and rule; the full table to rust/target/tracked_inventory/
  tracked_inventory.py --list CLASS    the files of one class (or rule name), one per line
  tracked_inventory.py --self-test     every rule on literal paths, including the order between them

The classes:
  generated   a command writes it again (the first rule is scripts/check_generated_artifacts.py's classifier, the one the
              commit hook enforces, so the two can never disagree about a file it names)
  input       a test or reference input, a vendored third-party file, a standard's text: kept, never regenerated here
  authored    code, grammars, scripts, documents and configuration written by hand
  unread      a class this inventory has not read file by file yet; each such rule names the leaf item that reads it
  unclassified  no rule matches: the remainder the inventory must take to zero

The table is a LOCAL output (rust/target/, ignored): what Git keeps is the counts the leaf records, and this script.
"""
import argparse
import collections
import fnmatch
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from check_generated_artifacts import HEADER_BYTES, classify as classify_generated  # noqa: E402

OUT_DIR = ROOT / "rust" / "target" / "tracked_inventory"

# Ordered after the generated rule. (name, class, patterns, evidence). `*` crosses `/` (fnmatch).
RULES = (
    ("derived-corpus", "generated",
     ("regex_corpus_bundle/corpus/*.json", "regex_corpus_bundle/corpus/*.jsonl"),
     "written by regex_corpus_bundle/scripts/fetch_regex_corpora.py (the inventories) and normalize_pcre2_compile_oracle.py "
     "(the compile-oracle cases, skips and summary) from the vendored upstream testdata"),
    ("legacy-test-output", "generated",
     ("stability_test_results/stability_test_report.txt", "stability_test_results/pipeline_input.txt"),
     "written by tests/experimental/run_stability_tests.pl (a report, and a sample `# Generated with seed`)"),
    ("bundle-manifest", "input",
     ("regex_corpus_bundle/manifests/upstreams.lock.json",),
     "the upstream lock fetch_regex_corpora.py reads"),
    ("vendored-third-party", "input",
     ("json_corpus_bundle/third_party/*", "regex_corpus_bundle/third_party/*", "stimuli/sv/uvm/*"),
     "a third-party corpus or library, vendored as published"),
    ("standard-text", "input",
     ("docs/systemverilog/*", "docs/verilog/*", "docs/vhdl/*"),
     "a standard's text converted to Markdown (IEEE 1800-2017/2023, 1364-2005, 1076): the reference the LRM rule reads"),
    ("dependency-lock", "input",
     ("rust/Cargo.lock", "Cargo.lock"),
     "Cargo's resolution of the declared dependencies: the pinned build input the offline build reads"),
    ("code", "authored",
     ("rust/src/*", "rust/build.rs", "rust/Cargo.toml", "rust/Makefile", "rust/benches/*", "Makefile",
      "grammars/*.ebnf", "scripts/*", "rust/scripts/*", ".githooks/*", ".github/*", "knowledge-map/*", "tools/*",
      "*.rs", "*.py", "*.sh", "*.pl", "*.pm", "*.zig", "*.c", "*.h", "*.awk", "*.sed",
      "*.go", "*.jl", "regex_corpus_bundle/manifests/licenses.json", "regex_corpus_bundle/schemas/*.json",
      ".claude/*", ".cursorrules", ".windsurfrules", "rust/config/*"),
     "source code, a grammar, a script, a hook, an agent or policy configuration, or a hand-kept manifest or schema"),
    ("record", "authored",
     ("docs/contracts/*.tsv", "*.NOTE"),
     "a record kept by hand, one row per event (the grammar revision register), or a note"),
    ("documents", "authored",
     ("*.md", "LICENSE", "NOTICE", ".gitignore", ".gitattributes", ".gitmodules", "*.toml", "*.css", "*.js", "*.hbs"),
     "a document or a configuration file written by hand (a page may hold a derived block; the page itself is authored)"),
    ("test-text", "input",
     ("*.sv", "*.svh", "*.v", "*.vh", "*.vhd", "*.vhdl", "*.ebnf", "*.phpt", "*.re", "*.regex", "*.rx", "*.rgx",
      "*.pattern", "*.spec", "*.gen", "*.fragment", "tests/*.txt", "test/*.txt", "test/*.json",
     "stability_test_results/*_input.txt", "rust/perf/*"),
     "a text a parser, a test or an evidence bundle reads: an input, kept"),
    ("bundle-data-unread", "unread",
     ("docs/tasks/artifacts/*.txt", "docs/tasks/artifacts/*.tsv", "docs/tasks/artifacts/*.json",
      "docs/tasks/artifacts/*.jsonl", "docs/tasks/artifacts/*.csv", "docs/tasks/artifacts/*.out",
      "docs/tasks/artifacts/*.sha256", "docs/tasks/artifacts/*.patch", "docs/tasks/artifacts/*.diff"),
     "an evidence bundle's data: an input it reads or an output its runner wrote; read one by one under REPO-HYGIENE.3 item 2"),
    ("read-needed", "unread",
     ("parser_libs/*", "json_corpus_bundle/results/*", "rust/.last_sync_timestamp"),
     "read one by one, recorded in the leaf: the SV std facts bundles are a build input (`include_str!`) whose producer is "
     "to be read; the JSON corpus results table has no producer in any tracked script; the sync timestamp is an empty "
     "marker nothing writes"),
    ("baseline-unread", "unread",
     ("rust/test_data/*.json", "rust/test_data/*.tsv", "rust/test_data/*.txt", "rust/test_data/*.env",
      "stimuli/sv/*.tsv", "stimuli/sv/*.json"),
     "a baseline, contract or answer key a gate reads: hand-made expectations, measured values, or both (item 9 splits them)"),
)


def tracked_files():
    """(mode, path) for every index entry; mode 160000 is a submodule pointer (a gitlink), not a file."""
    out = subprocess.run(["git", "-C", str(ROOT), "ls-files", "-s", "-z"], capture_output=True, check=True).stdout
    rows = []
    for entry in out.decode("utf-8", errors="surrogateescape").split("\0"):
        if entry:
            meta, path = entry.split("\t", 1)
            rows.append((meta.split()[0], path))
    return rows


def header_of(path):
    try:
        with open(ROOT / path, "rb") as fh:
            return fh.read(HEADER_BYTES)
    except (OSError, IsADirectoryError):
        return b""


def classify(path, header, mode="100644"):
    """(class, rule, evidence) for one tracked path."""
    if mode == "160000":
        return "input", "submodule", "a submodule pointer (gitlink): a vendored corpus, fetched by `git submodule update`"
    reason = classify_generated(path, header)
    if reason:
        return "generated", "generated-artifacts", reason
    for name, cls, patterns, evidence in RULES:
        if any(fnmatch.fnmatchcase(path, pattern) for pattern in patterns):
            return cls, name, evidence
    return "unclassified", "-", "no rule matches"


def inventory():
    return [(path,) + classify(path, header_of(path), mode) for mode, path in tracked_files()]


def report(rows):
    by_class = collections.Counter(r[1] for r in rows)
    by_rule = collections.Counter((r[1], r[2]) for r in rows)
    print(f"TRACKED-INVENTORY: files={len(rows)} " + " ".join(f"{c}={by_class[c]}" for c in
          ("authored", "input", "generated", "unread", "unclassified")))
    for (cls, rule), n in sorted(by_rule.items(), key=lambda kv: (kv[0][0], -kv[1])):
        print(f"  {cls:12} {rule:22} {n:6}")
    unc = [r[0] for r in rows if r[1] == "unclassified"]
    if unc:
        ext = collections.Counter(os.path.splitext(p)[1] or "(none)" for p in unc)
        top = collections.Counter("/".join(p.split("/")[:2]) for p in unc)
        print("  unclassified by extension: " + ", ".join(f"{e} {n}" for e, n in ext.most_common(8)))
        print("  unclassified by area:      " + ", ".join(f"{a} {n}" for a, n in top.most_common(8)))
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    table = OUT_DIR / "inventory.tsv"
    with open(table, "w", encoding="utf-8") as fh:
        fh.write("path\tclass\trule\tevidence\n")
        for r in rows:
            fh.write("\t".join(r) + "\n")
    print(f"  table: {table.relative_to(ROOT)} (a local output, ignored)")


def self_test():
    cases = (
        ("generated/json_parser.rs", b"", "generated"),
        ("docs/tasks/artifacts/x/readings_1.txt", b"", "generated"),
        ("docs/tasks/artifacts/x/census.md", b"", "generated"),
        ("docs/tasks/artifacts/x/notes.md", b"# notes\n", "authored"),
        ("docs/tasks/artifacts/x/run.sh", b"#!/bin/bash\n", "authored"),
        ("docs/tasks/artifacts/x/t01.sv", b"module m; endmodule\n", "input"),
        ("docs/tasks/artifacts/x/results.txt", b"rows=3\n", "unread"),
        ("json_corpus_bundle/third_party/a/b.json", b"{}", "input"),
        ("stimuli/sv/uvm/uvm-core/src/x.svh", b"// x\n", "input"),
        ("docs/systemverilog/2017/md/section-1.md", b"# 1\n", "input"),
        ("rust/src/lib.rs", b"//! x\n", "authored"),
        ("grammars/json.ebnf", b"# json\n", "authored"),
        ("rust/test_data/grammar_quality/x_v0.json", b"{}", "unread"),
        ("rust/Cargo.lock", b"# lock\n", "input"),
        ("some/unknown.bin", b"\x00\x01", "unclassified"),
        ("regex_corpus_bundle/corpus/pcre2/canonical/cases.jsonl", b"{}", "generated"),
        ("regex_corpus_bundle/manifests/upstreams.lock.json", b"{}", "input"),
        ("tests/experimental/x.pl", b"#!/usr/bin/perl\n", "authored"),
        ("docs/tasks/artifacts/x/probe.sha256", b"ab", "unread"),
        # the order: a generated header wins over every path rule, and the generated rule wins over `*.md`
        ("docs/tasks/artifacts/x/table.md", b"<!-- generated by tool.py -->\n", "generated"),
        ("scripts/emitted.py", b"# AUTO-GENERATED by x\n", "generated"),
    )
    failed = 0
    if classify("stimuli/sv/subs/x", b"", "160000")[0] != "input":
        failed += 1
        print("  FAIL  a submodule pointer (mode 160000) is not an input")
    for path, header, want in cases:
        got = classify(path, header)[0]
        if got != want:
            failed += 1
            print(f"  FAIL  {path}: {got} (wanted {want})")
    print(f"TRACKED-INVENTORY-SELF-TEST: {len(cases) + 1} cases, {failed} failed")
    return 1 if failed else 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", metavar="CLASS_OR_RULE")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    rows = inventory()
    if args.list:
        for r in rows:
            if args.list in (r[1], r[2]):
                print(r[0])
        return 0
    report(rows)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
