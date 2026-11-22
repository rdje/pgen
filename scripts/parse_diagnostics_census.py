#!/usr/bin/env python3
"""PARSE-DIAGNOSTICS.1 — the census of the message each PGEN parser gives when it refuses an input.

Every refused input of a population is run through `parseability_probe` and the message it prints is sorted on two axes:

  WHAT  specific        the message says what is wrong (a family service's message, a refusal naming its rule)
        generic         one of the engine's texts that say only where the parse stopped ("Parser did not consume full
                        input", "Backtrack", "Unexpected EOF", "No alternative matched"), or "Expected 'x', found 'y'"
        mechanism       it says what failed in the words of an engine mechanism, not of the language ("whole-input
                        predicate 'has_fact' not satisfied", "scan_substring capture list"): the facts are there, the
                        reader has to translate them
        limit           a resource bound was reached (a depth guard, the span bound): not a diagnosis of the text
        other           a timeout or a crash
  WHERE line_col        the message gives a file, a line and a column
        line            it gives a file and a line
        byte_offset     it gives a byte offset only ("at position N", "[furthest_position=N")
        none            neither

For a grammar that declares refusal rules (`@refusal`), a generic refusal is asked again with `--read-refusal`: if a rule
names it, it counts as `named_on_request` (the name exists, and the plain message does not give it). For a population
whose inputs carry a reference position (the PCRE2 oracle's "at offset K": where PCRE2 reports the error, which is
PCRE2's own choice, not a proof of where the mistake is), the distance from the message's position (the furthest
position when given, else the surface position) to that reference is bucketed. For a generic refusal,
the text at that position is the stuck point: a word the grammar quotes as a terminal is shown as itself, any other word
as <identifier>.

The populations are the refused inputs already on disk (the corpora's lane tables, the svpp census and bank, the PCRE2
oracle). A grammar with none is printed as `population=none`. Outputs go under --out (default
rust/target/parse_diagnostics_census, ignored): one TSV per population and `census.txt`, the lines below.

  python3 scripts/parse_diagnostics_census.py all [--probe P] [--jobs N] [--out DIR] [--only GRAMMAR]
  python3 scripts/parse_diagnostics_census.py self-test

Printed, one line per population:
  DIAG-CENSUS: grammar=G population=L inputs=N accepted=A refused=R specific=S specific_citing_a_clause=C mechanism=E generic=G
               named_on_request=Q limit=M other=O where_line_col=… where_line=… where_byte_offset=… where_none=… reference_known=K
               reference_at=… reference_within_3=… reference_further=… lane_rows_agreeing=… (SV lanes only)
  DIAG-STUCK: grammar=G population=L rank=i stuck="…" count=n   (the ten most frequent stuck points of generic refusals)
"""
import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TAG = "DIAG-CENSUS"
PROBE_DEFAULT = "rust/target/release/parseability_probe"
OUT_DEFAULT = "rust/target/parse_diagnostics_census"
CHAR = "stimuli/sv/characterization"
SVPP_CENSUS = "docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census"
PCRE2_ORACLE = "regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl"

GENERIC = [re.compile(p) for p in (
    r"Parser did not consume full input at position (\d+)",
    r"Backtrack at position (\d+)",
    r"Unexpected EOF at position (\d+)",
    r"No alternative matched at position (\d+)",
    r"Expected '.*', found '.' at position (\d+)",
)]
LIMIT = re.compile(r"Recursion depth exceeded|recursion ceiling|depth guard|span bound of the generated parser")
MECHANISM = re.compile(r"whole-input predicate|has_fact|scan_substring|obligation unresolved|Rule Stack:")
FURTHEST = re.compile(r"\[furthest_position=(\d+)")
ORIGIN = re.compile(r"\[origin=([^\]]+):(\d+):(\d+)\]")
LINE_COL = re.compile(r"[^\s:'\"()]+\.[A-Za-z0-9]+:(\d+):(\d+)")
LINE_ONLY = re.compile(r"[^\s:'\"()]+\.[A-Za-z0-9]+:(\d+)(?!\d)(?!:\d)")
CLAUSE = re.compile(r"§\s?\d|IEEE \d{3,4}")
REFUSAL = re.compile(r"GRAMMAR-REFUSAL: .*?code='([^']+)'")
PCRE2_OFFSET = re.compile(r"at offset (\d+)")


def classify(rc, err, timed_out=False):
    """The two axes of one message, and the position it reports (None when it reports none)."""
    if timed_out:
        return {"what": "other", "why": "timeout", "where": "none", "pos": None}
    if rc == 0:
        return {"what": "accepted", "why": "", "where": "none", "pos": None}
    if rc < 0 or rc >= 128:
        return {"what": "other", "why": f"crash rc={rc}", "where": "none", "pos": None}
    surface = None
    what, why = "specific", ""
    if LIMIT.search(err):
        what, why = "limit", LIMIT.search(err).group(0)
    elif MECHANISM.search(err):
        what, why = "mechanism", MECHANISM.search(err).group(0)
    else:
        for g in GENERIC:
            m = g.search(err)
            if m:
                what, why, surface = "generic", g.pattern.split(" at position")[0], int(m.group(1))
                break
    furthest = FURTHEST.search(err)
    pos = int(furthest.group(1)) if furthest else surface
    if pos is None:
        m = re.search(r"at position (\d+)", err)
        pos = int(m.group(1)) if m else None
    if ORIGIN.search(err) or LINE_COL.search(err):
        where = "line_col"
    elif LINE_ONLY.search(err):
        where = "line"
    elif pos is not None:
        where = "byte_offset"
    else:
        where = "none"
    return {"what": what, "why": why, "where": where, "pos": pos,
            "clause": bool(CLAUSE.search(err)) if what == "specific" else False}


def grammar_words(grammar):
    """The words the grammar quotes as terminals (a stuck point that is one of them is shown as itself)."""
    path = ROOT / "grammars" / f"{grammar}.ebnf"
    if not path.exists():
        return set()
    text = path.read_text(encoding="utf-8", errors="replace")
    return {w for w in re.findall(r"\"([A-Za-z_$`][A-Za-z0-9_$]*)\"", text)}


def stuck_at(data, pos, words):
    if pos is None:
        return "<no position>"
    if pos >= len(data):
        return "<end of input>"
    c = data[pos:pos + 1]
    if c in b" \t\r\n\f\v":
        return "<white space>"
    m = re.match(rb"[`$]?[A-Za-z_][A-Za-z0-9_$]*", data[pos:pos + 80])
    if m:
        w = m.group(0).decode("ascii", "replace")
        return w if w in words else ("<directive or macro>" if w.startswith("`") else "<identifier>")
    if c.isdigit():
        return "<number>"
    if c[0] >= 0x80:
        return "<non-ascii>"
    return c.decode("ascii")


def declares_refusals(grammar):
    path = ROOT / "grammars" / f"{grammar}.ebnf"
    return path.exists() and re.search(r"(?m)^@refusal:", path.read_text(encoding="utf-8", errors="replace")) is not None


def run(cmd, env=None, timeout=120):
    try:
        p = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, timeout=timeout)
        return p.returncode, (p.stderr + p.stdout).decode("utf-8", "replace"), False
    except subprocess.TimeoutExpired:
        return 124, "", True


def sv_context(suite, rel, lib_dir, no_fragments=False):
    env = dict(os.environ, PGEN_PIPELINE_LIB_DIR=lib_dir)
    if no_fragments:
        env["PGEN_PIPELINE_NO_FRAGMENTS"] = "1"
    p = subprocess.run(["bash", "-c", 'source stimuli/sv/pipeline_context_args.sh; context_args "$1" "$2"', "_", suite, rel],
                       cwd=ROOT, env=env, capture_output=True, text=True)
    args = []
    for line in p.stdout.splitlines():
        if "\t" in line:
            flag, value = line.split("\t", 1)
            args += [flag, value]
    return args


def probe_one(item, ctx):
    """Run one input; returns the row of the population's TSV."""
    probe, grammar = ctx["probe"], ctx["grammar"]
    path = item["path"]
    prof = ["--profile", item["profile"]] if item.get("profile") else []
    if item.get("sv_suite") is not None:
        args = sv_context(item["sv_suite"], path, ctx["lib_dir"])
        rc, err, to = run([probe, "--parse", grammar, path] + prof + ["--preprocess"] + args, timeout=ctx["timeout"])
        if rc == 3 and "compilation unit file " in err and "('rust/target/pipeline_prefix/" in err:
            args = sv_context(item["sv_suite"], path, ctx["lib_dir"], no_fragments=True)
            rc, err, to = run([probe, "--parse", grammar, path] + prof + ["--preprocess"] + args, timeout=ctx["timeout"])
    else:
        rc, err, to = run([probe, "--parse", grammar, path] + prof, timeout=ctx["timeout"])
    c = classify(rc, err, to)
    row = {"id": item["id"], "path": path, "profile": item.get("profile", ""), "rc": rc, **c,
           "stuck": "", "named": "", "reference": item.get("reference"), "lane": item.get("lane", "")}
    if c["what"] == "generic":
        stuck_path, stuck_pos = path, c["pos"]
        o = ORIGIN.search(err)
        if o and item.get("sv_suite") is not None:
            stuck_path = o.group(1)
            try:
                lines = (ROOT / stuck_path).read_bytes().split(b"\n")
                line = lines[int(o.group(2)) - 1]
                row["stuck"] = stuck_at(line + b"\n", int(o.group(3)) - 1, ctx["words"])
            except (OSError, IndexError, ValueError):
                row["stuck"] = "<origin unreadable>"
        else:
            try:
                row["stuck"] = stuck_at((ROOT / stuck_path).read_bytes(), stuck_pos, ctx["words"])
            except OSError:
                row["stuck"] = "<input unreadable>"
        if ctx["refusals"]:
            rrc, rout, _ = run([probe, "--read-refusal", grammar, path] + prof, timeout=ctx["timeout"])
            m = REFUSAL.search(rout)
            row["named"] = m.group(1) if m else ""
    row["message"] = " ".join(err.split())[:1000]
    return row


def summarize(grammar, label, rows, lane_check):
    refused = [r for r in rows if r["what"] != "accepted"]
    n = collections.Counter(r["what"] for r in refused)
    w = collections.Counter(r["where"] for r in refused if r["what"] in ("specific", "mechanism", "generic"))
    known = [r for r in refused if r["reference"] is not None and r["pos"] is not None]
    dist = [abs(r["pos"] - r["reference"]) for r in known]
    fields = [f"grammar={grammar}", f"population={label}", f"inputs={len(rows)}", f"accepted={len(rows) - len(refused)}",
              f"refused={len(refused)}", f"specific={n['specific']}",
              f"specific_citing_a_clause={sum(1 for r in refused if r['what'] == 'specific' and r.get('clause'))}",
              f"mechanism={n['mechanism']}", f"generic={n['generic']}", f"named_on_request={sum(1 for r in refused if r['named'])}",
              f"limit={n['limit']}", f"other={n['other']}", f"where_line_col={w['line_col']}", f"where_line={w['line']}",
              f"where_byte_offset={w['byte_offset']}", f"where_none={w['none']}", f"reference_known={len(known)}",
              f"reference_at={sum(1 for d in dist if d == 0)}", f"reference_within_3={sum(1 for d in dist if 0 < d <= 3)}",
              f"reference_further={sum(1 for d in dist if d > 3)}"]
    if lane_check is not None:
        fields.append(f"lane_rows_agreeing={lane_check[0]} of {lane_check[1]}")
    lines = [f"{TAG}: " + " ".join(fields)]
    stuck = collections.Counter(r["stuck"] for r in refused if r["what"] == "generic")
    for i, (s, k) in enumerate(stuck.most_common(10), 1):
        lines.append(f"DIAG-STUCK: grammar={grammar} population={label} rank={i} stuck={json.dumps(s)} count={k}")
    return lines


def write_rows(out, grammar, label, rows):
    cols = ["id", "path", "profile", "rc", "what", "why", "where", "pos", "stuck", "named", "reference", "lane", "message"]
    with open(out / f"{grammar}__{label}.tsv", "w", encoding="utf-8", errors="surrogateescape") as f:
        f.write("\t".join(cols) + "\n")
        for r in rows:
            f.write("\t".join("" if r.get(c) is None else str(r.get(c)).replace("\t", " ") for c in cols) + "\n")


# ---- the populations on disk ----------------------------------------------------------------------------------------------
def sv_lane(table, profile, lib):
    path = ROOT / CHAR / table
    if not path.exists():
        return None
    items = []
    for line in path.read_text(encoding="utf-8", errors="surrogateescape").splitlines():
        cols = line.split("\t")
        if len(cols) >= 3 and cols[1] in ("fail", "pp_fail", "timeout", "crash"):
            items.append({"id": cols[2], "path": cols[2], "profile": profile, "sv_suite": cols[0], "lane": cols[1]})
    return items, {"lib_dir": f"{CHAR}/{lib}", "timeout": 600}


def svpp_bank():
    manifest = ROOT / SVPP_CENSUS / "bank" / "MANIFEST.tsv"
    items = []
    for line in manifest.read_text(encoding="utf-8", errors="surrogateescape").splitlines():
        if not line or line.startswith("#"):
            continue
        c = line.split("\t")
        if c[1] != "REJECT":
            continue
        profs = [p for p in re.split(r"[ ,]+", c[4].strip())] if len(c) > 4 and c[4].strip() else [""]
        items.append({"id": c[0], "path": f"{SVPP_CENSUS}/bank/{c[0]}", "profile": profs[0]})
    return items, {"timeout": 60}


def svpp_corpus(sfx, profile):
    path = ROOT / SVPP_CENSUS / f"rejections{sfx}.tsv"
    if not path.exists():
        return None
    items = [{"id": l.split("\t")[0], "path": l.split("\t")[0], "profile": profile}
             for l in path.read_text(encoding="utf-8", errors="surrogateescape").splitlines() if l and not l.startswith("#")]
    return items, {"timeout": 120}


def vhdl_corpus():
    path = ROOT / "stimuli/vhdl/characterization/results.tsv"
    if not path.exists():
        return None
    items = [{"id": c[2], "path": c[2]} for c in (l.split("\t") for l in path.read_text(encoding="utf-8", errors="surrogateescape").splitlines())
             if len(c) >= 3 and c[1] != "pass"]
    return items, {"timeout": 120}


def pcre2_oracle(out):
    src = ROOT / PCRE2_ORACLE
    work = out / "pcre2_inputs"
    work.mkdir(parents=True, exist_ok=True)
    items = []
    for i, line in enumerate(src.read_text(encoding="utf-8").splitlines()):
        d = json.loads(line)
        f = work / f"{i:05d}.re"
        f.write_bytes(d["pattern"].encode("utf-8"))
        e = d["expected"]
        # the compile error's offset is a field of the oracle since ROUTED-IN-5 (it was searched in the message)
        items.append({"id": d["id"], "path": str(f.relative_to(ROOT)),
                      "reference": e.get("error_offset") if e["parse"] != "ok" else None, "lane": e["parse"]})
    return items, {"timeout": 30}


PARSERS = ["builtin_return_annotation", "builtin_semantic_annotation", "ebnf", "json", "regex", "return_annotation",
           "rtl_const_expr", "rtl_frontend", "semantic_annotation", "systemverilog", "systemverilog_preprocessor", "vhdl"]


def populations(out):
    return [
        ("systemverilog", "pipeline_sv_2017", lambda: sv_lane("pipeline_results.tsv", "sv_2017", "pipeline_library")),
        ("systemverilog", "pipeline_sv_2023", lambda: sv_lane("pipeline_results_sv2023.tsv", "sv_2023", "pipeline_library_sv2023")),
        ("systemverilog", "pipeline_sv_2023_tolerant",
         lambda: sv_lane("pipeline_results_sv2023_tolerant.tsv", "sv_2023_tolerant", "pipeline_library_sv2023_tolerant")),
        ("systemverilog_preprocessor", "bank_rejects", svpp_bank),
        ("systemverilog_preprocessor", "corpus_default", lambda: svpp_corpus("", "")),
        ("systemverilog_preprocessor", "corpus_sv_2023", lambda: svpp_corpus("_sv_2023", "sv_2023")),
        ("systemverilog_preprocessor", "corpus_verilog_2005", lambda: svpp_corpus("_verilog_2005", "verilog_2005")),
        ("vhdl", "corpus", vhdl_corpus),
        ("regex", "pcre2_oracle", lambda: pcre2_oracle(out)),
    ]


def cmd_all(a):
    out = (ROOT / a.out) if not os.path.isabs(a.out) else pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    probe = str((ROOT / a.probe).resolve()) if not os.path.isabs(a.probe) else a.probe
    if not os.access(probe, os.X_OK):
        print(f"{TAG}: REFUSED — no probe at {a.probe}")
        return 2
    lines, measured = [], set()
    for grammar, label, build in populations(out):
        if a.only and grammar != a.only:
            continue
        got = build()
        if got is None:
            lines.append(f"{TAG}: grammar={grammar} population={label} NOT EVALUATED — its table is not on disk")
            print(lines[-1], flush=True)
            continue
        items, extra = got
        measured.add(grammar)
        ctx = {"probe": probe, "grammar": grammar, "words": grammar_words(grammar), "refusals": declares_refusals(grammar),
               "timeout": extra.get("timeout", 120), "lib_dir": extra.get("lib_dir", "")}
        with concurrent.futures.ThreadPoolExecutor(max_workers=a.jobs) as ex:
            rows = list(ex.map(lambda it: probe_one(it, ctx), items))
        write_rows(out, grammar, label, rows)
        lane_check = None
        if items and items[0].get("sv_suite") is not None:
            status = {0: "pass", 1: "fail", 3: "pp_fail", 124: "timeout"}
            agree = sum(1 for r in rows if status.get(r["rc"], "crash" if r["rc"] >= 128 else "fail") == r["lane"])
            lane_check = (agree, len(rows))
        for line in summarize(grammar, label, rows, lane_check):
            lines.append(line)
            print(line, flush=True)
    if not a.only:
        for g in PARSERS:
            if g not in measured:
                lines.append(f"{TAG}: grammar={g} population=none — no refused input of this parser is on disk")
                print(lines[-1], flush=True)
    (out / "census.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


def cmd_self_test(_a):
    cases = [
        ("parse_full rejected sample for grammar 'json' on 'x.json': Backtrack at position 0 [furthest_position=12, +12 bytes deeper than surface position]",
         1, ("generic", "byte_offset", 12)),
        ("Error: parse_full rejected sample for grammar 'systemverilog' on 'a/b.sv': Parser did not consume full input at position 1623 [furthest_position=1622, +0 bytes deeper than surface position] [origin=a/inc.svh:86:16]",
         1, ("generic", "line_col", 1622)),
        ("Unexpected EOF at position 7", 1, ("generic", "byte_offset", 7)),
        ("Expected ';', found 'x' at position 3", 1, ("generic", "byte_offset", 3)),
        ("failed to preprocess: an unterminated string literal at a/b.sv:2 — IEEE 1800-2017 / 1800-2023 §5.9: a string \"shall be contained in a single line\"",
         3, ("specific", "line", None)),
        ("failed to preprocess: failed to resolve include `x.vh` at a/b.sv:12:1: include `x.vh` was not found in search paths",
         3, ("specific", "line_col", None)),
        ("preprocess_failed for grammar 'systemverilog' on 'a/dut.sv': failed to resolve include 'line.vh' at a/dut.sv:7: include 'line.vh' was not found in search paths",
         3, ("specific", "line", None)),
        ("preprocess_failed for grammar 'systemverilog' on 'a/u.sv': unterminated conditional block in 'a/u.sv' — IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5",
         3, ("specific", "none", None)),
        ("Recursion depth exceeded (4096 levels) at position 9", 1, ("limit", "byte_offset", 9)),
        ("preprocess_failed for grammar 'systemverilog' on 'a/loop.sv': include nesting deeper than 64 levels while entering 'a/loop.sv' (IEEE 1800-2017 §22.4: \"The number of nesting levels for include files shall be finite\")",
         3, ("specific", "none", None)),
        ("Parse Error: whole-input predicate 'has_fact' not satisfied at parse completion (phase:final obligation unresolved: args [Identifier(\"regex_defined_capture_name\"), Identifier(\"N\")])",
         1, ("mechanism", "none", None)),
        ("unbounded variable-length lookbehind is not accepted by the regex compile contract", 1, ("specific", "none", None)),
        ("", 0, ("accepted", "none", None)),
    ]
    def mismatches(table, quiet=False):
        n = 0
        for err, rc, want in table:
            c = classify(rc, err)
            got = (c["what"], c["where"], c["pos"])
            if got != want:
                n += 1
                if not quiet:
                    print(f"{TAG}-SELF-TEST: FAIL {err[:70]!r}: got {got}, want {want}")
        return n

    bad = mismatches(cases)
    checks = len(cases)
    # the comparison can go red: one expectation turned wrong must be counted as one mismatch, no more, no less
    wrong = list(cases)
    wrong[0] = (wrong[0][0], wrong[0][1], ("specific", "byte_offset", 12))
    checks += 1
    if mismatches(wrong, quiet=True) != 1:
        bad += 1
        print(f"{TAG}-SELF-TEST: FAIL a wrong expectation was not reported as exactly one mismatch")
    c = classify(3, cases[4][0])
    checks += 3
    if not c["clause"]:
        bad += 1
        print(f"{TAG}-SELF-TEST: FAIL a § clause was not seen")
    if classify(3, cases[5][0])["clause"]:
        bad += 1
        print(f"{TAG}-SELF-TEST: FAIL a message without a clause was read as citing one")
    if classify(1, "", timed_out=True)["what"] != "other":
        bad += 1
        print(f"{TAG}-SELF-TEST: FAIL a timeout was not read as other")
    words = {"module", "endmodule", "`define"}
    for data, pos, want in ((b"module m;", 0, "module"), (b"  x", 0, "<white space>"), (b"abc", 3, "<end of input>"),
                            (b"foo(", 0, "<identifier>"), (b"`define X", 0, "`define"), (b"`FOO", 0, "<directive or macro>"),
                            (b"9", 0, "<number>"), (b";", 0, ";")):
        checks += 1
        if stuck_at(data, pos, words) != want:
            bad += 1
            print(f"{TAG}-SELF-TEST: FAIL stuck_at({data!r}, {pos}) = {stuck_at(data, pos, words)!r}, want {want!r}")
    checks += 1
    m = REFUSAL.search("GRAMMAR-REFUSAL: grammar='systemverilog_preprocessor' code='backtick_outside_macro' rule='r' start=0")
    if not m or m.group(1) != "backtick_outside_macro":
        bad += 1
        print(f"{TAG}-SELF-TEST: FAIL the refusal line was not read")
    print(f"{TAG}-SELF-TEST: {'OK' if bad == 0 else 'FAILED'} checks={checks} failures={bad}")
    return 0 if bad == 0 else 1


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("all")
    p.add_argument("--probe", default=PROBE_DEFAULT)
    p.add_argument("--jobs", type=int, default=3)
    p.add_argument("--out", default=OUT_DEFAULT)
    p.add_argument("--only", default="")
    sub.add_parser("self-test")
    a = ap.parse_args()
    return cmd_all(a) if a.cmd == "all" else cmd_self_test(a)


if __name__ == "__main__":
    sys.exit(main())
