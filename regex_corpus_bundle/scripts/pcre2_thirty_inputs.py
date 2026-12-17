#!/usr/bin/env python3
"""pcre2_thirty_inputs.py — the regex parser's verdict on every pattern of PCRE2's thirty test inputs, held case by case.

REGEX-PCRE2-FIDELITY `ROUTED-IN-6`. The compile oracle (normalize_pcre2_compile_oracle.py) reads one of PCRE2's thirty inputs,
`testinput2`, under default options. This reads them all: testinput1 to testinput29 and testinputheap of the pinned release.

WHAT A CELL ASKS. The pattern's text alone, with no modifier and no command line: a parser of PCRE2's syntax reads no option from
outside the pattern. PCRE2 gives two verdicts on such a text, without UTF and with UTF, and they part where the text holds a
character above U+00FF, for example. The parser reads no mode, so its verdict is right when it is the verdict of ONE mode of ONE
library (the contract's rule, docs/decisions/feedback_rgx_unicode_only_8bit_test_divergence.md). Hence the three kinds of cell:
  - both modes of the 8-bit library compile it      the parser has to accept it;
  - one mode compiles it, the other refuses         the parser has to accept it;
  - both refuse it                                  the parser has to refuse it, or the cell has a row in the table of dispositions
                                                    with the reason: the 16-bit or 32-bit library compiles it (the row names which,
                                                    in which mode), or a decided divergence.
A refusal where a mode compiles has NO table: there is none, and the first one stops the check. `relaxed` refuses nothing that the
default profile accepts.

THE REFERENCE IS AN ADOPTED RECORD (regex_corpus_bundle/manifests/pcre2_thirty_inputs_verdicts.tsv), not a generated file: no gate
and no build writes it. It holds one row for each pattern that at least one mode refuses; a pattern with no row compiles in both.
`adopt` writes it by hand with a pcre2test of the pinned release that first reproduces the expected outputs (below); `verify`
measures again wherever such a tool is installed. The digests of the thirty inputs stand in its head, and `cases` refuses a record
adopted for other files.

THE READER is the oracle's own, with three forms that testinput2 does not need:
  - a pattern compiled with `push` takes no subject lines (pcre2test's manual, "Saving and restoring compiled patterns"): the lines
    under it, up to the next empty line, are patterns and commands again;
  - four `** ` lines are warnings after which pcre2test goes on; they are no refusal;
  - under the POSIX interface a compile failure is printed `Failed: POSIX code N: message`.

Verbs:
  cases --out JSONL                 the cells, as rust/src/bin/regex_corpus_probe.rs reads them
  check --cases JSONL --observations JSONL --summary JSON --relaxed-observations JSONL --relaxed-summary JSON [--table TSV]
                                    the comparison; prints one line per input and REGEX-THIRTY-INPUTS: OK|FAIL …
                                    (regex_corpus_probe writes a row for a refusal and for a mismatch, none for an accepted text that was
                                    expected to be; its summary says how many cells it read and refused, and the two are held together)
  adopt  --pcre2test PATH           measure and write the record (a hand's act)
  verify --pcre2test PATH           measure and compare; prints PCRE2-THIRTY-INPUTS: VERIFIED|DIFFERS|NOT VERIFIED HERE …
  self-test                         the reader's forms and every way the check can fail, from texts written here
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

BUNDLE = Path(__file__).resolve().parents[1]
REPO = BUNDLE.parent
RECORD = BUNDLE / "manifests" / "pcre2_thirty_inputs_verdicts.tsv"
TABLE = REPO / "rust" / "test_data" / "grammar_quality" / "regex_pcre2_thirty_inputs_dispositions_v0.tsv"
SCRATCH = REPO / "rust" / "target" / "pcre2_thirty_inputs"
NAMES = [f"testinput{n}" for n in range(1, 30)] + ["testinputheap"]
# The inputs that the pinned 8-bit build without JIT reproduces; testinput3 asks for a French locale, the others for another build.
REPRODUCED = [f"testinput{n}" for n in (1, 2, 4, 5, 6, 7, 9, 10, 15, 16, 18, 19, 20, 21, 24, 25, 26, 27)]
CLASSES = {
    "wide_code_point": {"134", "173"},
    "mark_name_length": {"176"},
    "group_name_length": {"142", "148"},
    "utf_option_of_another_width": {"160"},
    "code_block": {"111"},
}
WIDTHS = ("16", "16_utf", "32", "32_utf")
WARNINGS = (b"** Ignored with POSIX interface", b"** Applies only to compile when pattern is stacked with 'push'",
            b"** Ignored when compiled pattern is stacked with 'push'", b"** regerror() message truncated")
POSIX_FAILED_RE = re.compile(rb"^Failed: POSIX code (\d+): ?(.*)$")

_spec = importlib.util.spec_from_file_location("pcre2_compile_oracle", Path(__file__).resolve().parent / "normalize_pcre2_compile_oracle.py")
oracle = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(oracle)


# --- the reader -------------------------------------------------------------------------------------------------------------------

def _push_default(lines):
    """For each 1-based line, whether a `#pattern` line above it left `push` in force."""
    state, on = {}, False
    for index, line in enumerate(lines):
        if line.startswith(b"#pattern") and line[8:9] in (b" ", b"\t"):
            for item in (part.strip() for part in line[8:].decode("latin-1").split(",")):
                on = True if item == "push" else False if item == "-push" else on
        state[index + 1] = on
    return state


def read_cases(lines):
    """The oracle reader's cases, with the lines under a pushed pattern read again as patterns and commands."""
    push = _push_default(lines)

    def pushed(case):
        if case["pattern"] is None:
            return False
        modifiers = [part.strip() for part in case["modifiers"].decode("latin-1").split(",")]
        return ("push" in modifiers or (push[case["line"]] and "pushcopy" not in modifiers)) and "-push" not in modifiers

    def walk(first, last):
        out = []
        for case in oracle.read_input(lines[first - 1:last]):
            for key in ("line", "end_line", "last_line"):
                case[key] += first - 1
            tail = (case["end_line"] + 1, case["last_line"])
            if pushed(case) and tail[1] >= tail[0]:
                case["last_line"] = case["end_line"]
                out.append(case)
                out.extend(walk(*tail))
            else:
                out.append(case)
        return out

    return walk(1, len(lines))


def read_verdicts(input_lines, output_lines):
    """Each case with `verdict` (`ok`, `fail`, `none`) and `code`, as the output of pcre2test holds them."""
    cases = read_cases(input_lines)
    echo = oracle.echo_positions(input_lines, output_lines)
    for case in cases:
        case.update(verdict="none", code=None, reason=case["unreadable"])
        if case["pattern"] is None:
            continue
        shown = echo[case["end_line"] - 1]
        until = echo[case["end_line"]] if case["end_line"] < len(echo) else len(output_lines)
        if shown is None or until is None:
            case["reason"] = "not_echoed"
            continue
        case["verdict"] = "ok"
        for line in output_lines[shown + 1:until]:
            if line.startswith(WARNINGS):
                continue
            if line.startswith(b"** "):
                case.update(verdict="none", reason="refused_by_pcre2test")
                break
            if POSIX_FAILED_RE.match(line):
                case.update(verdict="fail", code="posix")
                break
            match = oracle.FAILED_RE.match(line)
            if match:
                if int(match.group(1)) > 0 and not match.group(3):
                    case.update(verdict="fail", code=str(int(match.group(1))))
                break
    return cases


# --- the pinned release -----------------------------------------------------------------------------------------------------------

def testdata():
    upstream = oracle.resolve_pcre2_upstream(oracle.load_json(oracle.LOCKFILE))
    return upstream["ref"], BUNDLE / "third_party" / "upstream" / "pcre2" / upstream["ref"] / "testdata"


def inputs_digest(folder):
    whole = hashlib.sha256()
    for name in NAMES:
        whole.update(name.encode() + b"\0" + hashlib.sha256((folder / name).read_bytes()).hexdigest().encode() + b"\n")
    return whole.hexdigest()


def cells(folder):
    """Every readable pattern: (input, line, pattern bytes, the case), in file order."""
    for name in NAMES:
        for case in read_cases((folder / name).read_bytes().split(b"\n")):
            if case["pattern"] is not None:
                yield name, case["line"], case["pattern"], case


# --- the record -------------------------------------------------------------------------------------------------------------------

RECORD_HEAD = """\
# PCRE2's compile verdict on each pattern of its thirty test inputs, the text alone, in the two modes of the 8-bit library.
# One row for each pattern that at least one mode refuses; a pattern with no row compiles in both.
#   input, line     the pattern's first line in testdata/<input> of the pinned release
#   no_utf, utf     `ok`, or PCRE2's error code, without UTF and with UTF
#
# AN ADOPTED RECORD, not a generated file: no gate and no build writes it. It is written by hand with
#   python3 regex_corpus_bundle/scripts/pcre2_thirty_inputs.py adopt --pcre2test PATH
# and measured again by `verify`. The `#@` lines are the record's facts. REGEX-PCRE2-FIDELITY ROUTED-IN-6.
"""


def load_record(path):
    facts, rows = {}, {}
    for number, line in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        if line.startswith("#@ "):
            name, _, value = line[3:].partition("\t")
            facts[name] = value
        elif line and not line.startswith("#") and line != "input\tline\tno_utf\tutf":
            cellsof = line.split("\t")
            if len(cellsof) != 4 or cellsof[0] not in NAMES or not cellsof[1].isdigit() or (cellsof[0], int(cellsof[1])) in rows:
                raise SystemExit(f"error: {path}:{number} is no row of the record: {line!r}")
            rows[(cellsof[0], int(cellsof[1]))] = (cellsof[2], cellsof[3])
    return facts, rows


def measure(tool, folder):
    """(version, qualification text or None with the reason, rows). Each text is asked alone, every one in its own place of one run;
    pcre2test abandons a run on some errors, so the rest is asked again in a new run."""
    tool = oracle.resolve_tool(tool)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    try:
        version = subprocess.run([tool, "-version"], capture_output=True, text=True, timeout=60).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return None, None, {}
    with tempfile.TemporaryDirectory(dir=SCRATCH) as room:
        room = Path(room)

        def run(source, where):
            target = room / "out"
            if target.exists():
                target.unlink()
            subprocess.run([tool, "-q", str(source), str(target)], cwd=str(where), capture_output=True, timeout=1800)
            return target.read_bytes() if target.exists() else b""

        same = total = 0
        # the inputs load files beside them and two of them save files there: they run in a copy, never in the vendored folder
        copy = room / "testdata"
        shutil.copytree(folder, copy)
        for name in REPRODUCED:
            lines = (folder / name).read_bytes().split(b"\n")
            want = read_verdicts(lines, (folder / f"testoutput{name[9:]}").read_bytes().split(b"\n"))
            have = read_verdicts(lines, run(copy / name, copy).split(b"\n"))
            total += len(want)
            same += sum((a["verdict"], a["code"]) == (b["verdict"], b["code"]) for a, b in zip(want, have))
        if same != total:
            return version, f"NOT QUALIFIED: {same} of {total} patterns", {}
        rows = {}
        everything = list(cells(folder))
        for position, modifier in enumerate((b"", b"utf")):
            todo = everything
            while todo:
                lines = []
                for _, _, pattern, case in todo:
                    quote = case["delimiter"]
                    text = quote + (pattern[:-1] + quote + b"\\" if case["trailing_backslash"] else pattern + quote) + modifier
                    lines += text.split(b"\n") + [b""]
                source = room / "in"
                source.write_bytes(b"\n".join(lines))
                output = run(source, room)
                part = oracle.read_verdicts(lines, output.split(b"\n"))
                if len(part) != len(todo):
                    raise SystemExit(f"error: the run lost its place: {len(todo)} texts, {len(part)} verdicts")
                stop = len(part)
                if b"** pcre2test run abandoned" in output:
                    stop = max(1, next((k for k, case in enumerate(part) if case["no_verdict_reason"] == "not_echoed"), len(part)))
                for (name, line, _, _), case in zip(todo[:stop], part):
                    if case["verdict"] == "none":
                        raise SystemExit(f"error: {name} line {line} has no verdict: {case['no_verdict_reason']}")
                    verdict = "ok" if case["verdict"] == "ok" else str(case["code"])
                    rows.setdefault((name, line), ["ok", "ok"])[position] = verdict
                todo = todo[stop:]
    qualified = f"{same} of {total} patterns of the {len(REPRODUCED)} inputs of this build: the tool's verdict and error code are the expected output's"
    return version, qualified, {key: tuple(value) for key, value in rows.items() if tuple(value) != ("ok", "ok")}


def widths_that_differ(tool, folder):
    """(rows asked, rows whose libraries are not the ones the table names), or None when the tool has the 8-bit library alone."""
    tool = oracle.resolve_tool(tool)
    for width in ("16", "32"):
        if subprocess.run([tool, "-C", f"pcre2-{width}"], capture_output=True, text=True, timeout=60).stdout.strip() != "1":
            return None
    table = load_table(TABLE)
    texts = {f"{name}:{line}": (pattern, case) for name, line, pattern, case in cells(folder)}
    differ = []
    with tempfile.TemporaryDirectory(dir=SCRATCH) as room:
        source, target = Path(room) / "in", Path(room) / "out"
        for key, row in table.items():
            pattern, case = texts[key]
            quote, have = case["delimiter"], []
            for width in WIDTHS:
                modifier = b"utf" if width.endswith("_utf") else b""
                text = quote + (pattern[:-1] + quote + b"\\" if case["trailing_backslash"] else pattern + quote) + modifier
                lines = text.split(b"\n") + [b""]
                source.write_bytes(b"\n".join(lines))
                target.write_bytes(b"")
                subprocess.run([tool, "-q", f"-{width[:2]}", str(source), str(target)], cwd=room, capture_output=True, timeout=60)
                if oracle.read_verdicts(lines, target.read_bytes().split(b"\n"))[0]["verdict"] == "ok":
                    have.append(width)
            if have != row["widths"]:
                differ.append((key, row["widths"], have))
    return len(table), differ


def verb_measure(verb, tool):
    ref, folder = testdata()
    version, qualified, rows = measure(tool, folder)
    quiet = 0 if verb == "verify" else 2
    if version is None:
        print(f"PCRE2-THIRTY-INPUTS: NOT VERIFIED HERE (no pcre2test answers `{tool} -version`)")
        return quiet
    if qualified.startswith("NOT"):
        print(f"PCRE2-THIRTY-INPUTS: NOT VERIFIED HERE ({version} does not reproduce the expected outputs of {ref}: {qualified})")
        return quiet
    if verb == "verify":
        facts, held = load_record(RECORD)
        differ = sorted(key for key in set(rows) | set(held) if rows.get(key) != held.get(key))
        if differ or facts.get("inputs_sha256") != inputs_digest(folder):
            print(f"PCRE2-THIRTY-INPUTS: DIFFERS rows={len(rows)} record={len(held)} differ={len(differ)} first={differ[:3]}")
            return 1
        widths = widths_that_differ(tool, folder)
        if widths is not None and widths[1]:
            print(f"PCRE2-THIRTY-INPUTS: DIFFERS the table's libraries: {len(widths[1])} of {widths[0]} rows, first={widths[1][0]}")
            return 1
        asked = "not asked (this tool has the 8-bit library alone)" if widths is None else f"{widths[0]} rows as the table names them"
        print(f"PCRE2-THIRTY-INPUTS: VERIFIED rows={len(rows)} tool={version} other_libraries={asked}")
        return 0
    import datetime
    facts = {"upstream_ref": ref, "inputs_sha256": inputs_digest(folder), "tool_version": version, "qualification": qualified,
             "adopted": datetime.date.today().isoformat(), "patterns": str(sum(1 for _ in cells(folder)))}
    body = "".join(f"#@ {name}\t{value}\n" for name, value in facts.items()) + "input\tline\tno_utf\tutf\n"
    order = {name: place for place, name in enumerate(NAMES)}
    body += "".join(f"{n}\t{l}\t{a}\t{b}\n" for (n, l), (a, b) in sorted(rows.items(), key=lambda item: (order[item[0][0]], item[0][1])))
    RECORD.write_text(RECORD_HEAD + body, encoding="utf-8")
    print(f"PCRE2-THIRTY-INPUTS: ADOPTED rows={len(rows)} tool={version}")
    return 0


# --- the cells and the comparison -------------------------------------------------------------------------------------------------

def verb_cases(out):
    _, folder = testdata()
    facts, record = load_record(RECORD)
    if facts.get("inputs_sha256") != inputs_digest(folder):
        raise SystemExit("error: the record was adopted for other test inputs; measure again (`adopt`)")
    written = skipped = 0
    known = set()
    with open(out, "w", encoding="utf-8") as handle:
        for name, line, pattern, case in cells(folder):
            known.add((name, line))
            try:
                text = pattern.decode("utf-8")
            except UnicodeDecodeError:
                skipped += 1
                continue
            modes = record.get((name, line), ("ok", "ok"))
            handle.write(json.dumps({"id": f"{name}:{line}", "pattern": text,
                                     "source": {"file": name, "case_ref": f"{name}:{line}", "line_start": line, "line_end": case["end_line"]},
                                     "expected": {"parse": "ok" if "ok" in modes else "fail", "no_utf": modes[0], "utf": modes[1]},
                                     "tags": ["pcre2", "thirty_inputs"]}, ensure_ascii=False) + "\n")
            written += 1
    if set(record) - known:
        raise SystemExit(f"error: the record names patterns that the inputs do not have: {sorted(set(record) - known)[:3]}")
    print(f"PCRE2-THIRTY-INPUTS-CASES: patterns={written + skipped} cells={written} not_utf8={skipped} refused_by_a_mode={len(record)}")
    return 0


def load_table(path):
    rows = {}
    for number, line in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        if not line or line.startswith("#") or line.startswith("input\tline\t"):
            continue
        row = line.split("\t")
        if len(row) != 7 or row[2] not in CLASSES or row[4] not in ("kept_by_rule", "decided_divergence") or not row[6].strip():
            raise SystemExit(f"error: {path}:{number} is no row of the table: {line!r}")
        widths = [] if row[5] == "-" else row[5].split(",")
        if not set(widths) <= set(WIDTHS) or bool(widths) != (row[4] == "kept_by_rule"):
            raise SystemExit(f"error: {path}:{number}: `kept_by_rule` names the libraries that compile the text, and nothing else does: {line!r}")
        key = f"{row[0]}:{row[1]}"
        if key in rows:
            raise SystemExit(f"error: {path}:{number} repeats {key}")
        rows[key] = {"class": row[2], "codes": row[3], "disposition": row[4], "widths": widths}
    return rows


def read_jsonl(path):
    return [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]


def verdicts(cases, rows, summary):
    """(each cell's verdict, the faults of the run): a cell without a row is an accepted text that was expected to be accepted."""
    faults, out = [], {}
    seen = {row["id"]: row["actual_parse"] for row in rows}
    for case in cases:
        verdict = seen.pop(case["id"], "ok" if case["expected"]["parse"] == "ok" else None)
        if verdict is None:
            faults.append(f"{case['id']}: the run holds no verdict for it")
        out[case["id"]] = verdict
    if seen:
        faults.append(f"the run holds {len(seen)} cells that are not in the list, first {sorted(seen)[0]}")
    refused = sum(row["actual_parse"] == "fail" for row in rows)
    if summary["cases_executed"] != len(cases) or summary["parse_fail_total"] != refused:
        faults.append(f"the run read {summary['cases_executed']} of {len(cases)} cells and counts {summary['parse_fail_total']} refusals, its rows hold {refused}")
    return out, faults


def judge(cases, observed, relaxed, table):
    """(the printed lines, the faults)."""
    faults, seen, per_input = [], set(), {}
    total = Counter()
    for case in cases:
        key, modes = case["id"], (case["expected"]["no_utf"], case["expected"]["utf"])
        if observed.get(key) is None or relaxed.get(key) is None:
            faults.append(f"{key}: no observation")
            continue
        row = per_input.setdefault(case["source"]["file"], Counter())
        kind = ("both_compile" if modes == ("ok", "ok") else "one_compiles" if "ok" in modes else "both_refuse")
        verdict = "agrees"
        if observed[key] == "fail" and kind != "both_refuse":
            verdict = "refused_wrongly"
            faults.append(f"{key}: refused, PCRE2 compiles it (no UTF {modes[0]}, UTF {modes[1]}): {case['pattern']!r}")
        elif observed[key] == "ok" and kind == "both_refuse":
            verdict = "disposed"
            seen.add(key)
            held = table.get(key)
            if held is None:
                faults.append(f"{key}: accepted, both modes refuse it ({modes[0]}, {modes[1]}) and the table has no row: {case['pattern']!r}")
            elif held["codes"] != f"{modes[0]},{modes[1]}" or not set(modes) <= CLASSES[held["class"]]:
                faults.append(f"{key}: the table's row says {held['class']} {held['codes']}, PCRE2 says {modes[0]},{modes[1]}")
        if observed[key] == "ok" and relaxed[key] == "fail":
            faults.append(f"{key}: `relaxed` refuses what the default profile accepts")
        for counter in (row, total):
            counter["cells"] += 1
            counter[kind] += 1
            counter[verdict] += 1
            counter["relaxed_accepts_more"] += observed[key] == "fail" and relaxed[key] == "ok"
    for key in sorted(set(table) - seen):
        faults.append(f"{key}: the table has a row and the parser does not accept the cell; the row leaves in the commit that closed it")
    fields = ("cells", "both_compile", "one_compiles", "both_refuse", "agrees", "disposed", "refused_wrongly", "relaxed_accepts_more")
    lines = [f"  {name}: " + " ".join(f"{field}={per_input[name][field]}" for field in fields) for name in NAMES if name in per_input]
    lines.append(f"REGEX-THIRTY-INPUTS: {'FAIL' if faults else 'OK'} inputs={len(per_input)} "
                 + " ".join(f"{field}={total[field]}" for field in fields) + f" faults={len(faults)}")
    return lines, faults


def verb_check(given):
    cases = read_jsonl(given.cases)
    default, faults = verdicts(cases, read_jsonl(given.observations), oracle.load_json(Path(given.summary)))
    relaxed, more = verdicts(cases, read_jsonl(given.relaxed_observations), oracle.load_json(Path(given.relaxed_summary)))
    lines, found = judge(cases, default, relaxed, load_table(given.table))
    for fault in (faults + more + found)[:40]:
        print("  FAULT " + fault)
    print("\n".join(lines))
    if faults or more:
        print(f"REGEX-THIRTY-INPUTS: FAIL the runs are not whole, faults={len(faults) + len(more)}")
    return 1 if faults or more or found else 0


# --- self-test --------------------------------------------------------------------------------------------------------------------

def self_test():
    wrong, arms = [], []

    def arm(name, got, want):
        arms.append(name)
        if got != want:
            wrong.append(f"{name}: got {got!r}, want {want!r}")

    source = b"/a/push\n/b/\n#pop info\n\n/c/i\n    text\n\n#pattern push\n/d/\n/e/pushcopy\n  text\n\n#pattern -push\n/f/posix\n\n/g(/posix\n\n/h/\n"
    arm("patterns under a pushed one", [(c["line"], c["pattern"]) for c in read_cases(source.split(b"\n"))],
        [(1, b"a"), (2, b"b"), (5, b"c"), (9, b"d"), (10, b"e"), (14, b"f"), (16, b"g("), (18, b"h")])
    shown = source.replace(b"/f/posix\n", b"/f/posix\n** Ignored with POSIX interface: x\n").replace(b"/g(/posix\n", b"/g(/posix\nFailed: POSIX code 14: no )\n")
    shown = shown.replace(b"/h/\n", b"/h/\nFailed: error 114 at offset 1: missing\n")
    arm("verdicts", [(c["line"], c["verdict"], c["code"]) for c in read_verdicts(source.split(b"\n"), shown.split(b"\n"))],
        [(1, "ok", None), (2, "ok", None), (5, "ok", None), (9, "ok", None), (10, "ok", None), (14, "ok", None), (16, "fail", "posix"), (18, "fail", "114")])

    def case(line, no_utf, utf):
        parse = "ok" if "ok" in (no_utf, utf) else "fail"
        return {"id": f"testinput1:{line}", "pattern": "x", "source": {"file": "testinput1"}, "expected": {"parse": parse, "no_utf": no_utf, "utf": utf}}

    cases = [case(1, "ok", "ok"), case(2, "134", "ok"), case(3, "147", "147"), case(4, "134", "134")]
    default = {"testinput1:1": "ok", "testinput1:2": "ok", "testinput1:3": "fail", "testinput1:4": "ok"}
    relaxed = dict(default, **{"testinput1:3": "ok"})
    table = {"testinput1:4": {"class": "wide_code_point", "codes": "134,134", "disposition": "kept_by_rule"}}
    faults = lambda *changed: len(judge(cases, *changed)[1])
    arm("a clean run", faults(default, relaxed, table), 0)
    arm("a refusal where both modes compile", faults(dict(default, **{"testinput1:1": "fail"}), relaxed, table), 1)
    arm("a refusal where one mode compiles", faults(dict(default, **{"testinput1:2": "fail"}), relaxed, table), 1)
    arm("an acceptance with no row", faults(default, relaxed, {}), 1)
    arm("an acceptance whose row has another code", faults(default, relaxed, {"testinput1:4": dict(table["testinput1:4"], codes="134,173")}), 1)
    arm("an acceptance whose class does not hold the code", faults(default, relaxed, {"testinput1:4": dict(table["testinput1:4"], **{"class": "code_block"})}), 1)
    arm("a row that nothing needs", faults(dict(default, **{"testinput1:4": "fail"}), relaxed, table), 1)
    arm("a narrower relaxed profile", faults(default, dict(relaxed, **{"testinput1:1": "fail"}), table), 1)
    arm("a cell without an observation", faults({k: v for k, v in default.items() if k != "testinput1:3"}, relaxed, table), 1)
    arm("the last line says it", judge(cases, default, relaxed, table)[0][-1].startswith("REGEX-THIRTY-INPUTS: OK inputs=1 cells=4 "), True)
    # the probe's rows: a refusal and a mismatch have one, an accepted text that was expected to be has none
    rows = [{"id": "testinput1:3", "actual_parse": "fail"}, {"id": "testinput1:4", "actual_parse": "ok"}]
    whole = {"cases_executed": 4, "parse_fail_total": 1}
    arm("the rows of a run", verdicts(cases, rows, whole), (default, []))
    arm("a run that lost a refused cell", len(verdicts(cases, rows[1:], whole)[1]), 2)
    arm("a run that read fewer cells", len(verdicts(cases, rows, dict(whole, cases_executed=3))[1]), 1)
    arm("a run whose count of refusals is another", len(verdicts(cases, rows, dict(whole, parse_fail_total=2))[1]), 1)
    arm("a run of other cells", len(verdicts(cases[:3], rows, dict(whole, cases_executed=3))[1]), 1)
    for line in wrong:
        print("  FAILED " + line)
    print(f"PCRE2-THIRTY-INPUTS-SELF-TEST: {'FAIL' if wrong else 'OK'} arms={len(arms)} failed={len(wrong)}")
    return 1 if wrong else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    verbs = parser.add_subparsers(dest="verb", required=True)
    verbs.add_parser("cases").add_argument("--out", required=True)
    check = verbs.add_parser("check")
    for name in ("--cases", "--observations", "--summary", "--relaxed-observations", "--relaxed-summary"):
        check.add_argument(name, required=True)
    check.add_argument("--table", type=Path, default=TABLE)
    for verb in ("adopt", "verify"):
        verbs.add_parser(verb).add_argument("--pcre2test", default="pcre2test")
    verbs.add_parser("self-test")
    given = parser.parse_args()
    if given.verb == "cases":
        return verb_cases(given.out)
    if given.verb == "check":
        return verb_check(given)
    return self_test() if given.verb == "self-test" else verb_measure(given.verb, given.pcre2test)


if __name__ == "__main__":
    sys.exit(main())
