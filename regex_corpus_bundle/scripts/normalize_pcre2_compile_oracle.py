#!/usr/bin/env python3
"""Normalize PCRE2 testinput/testoutput compile expectations into JSONL.

This script pairs `testdata/testinput2` with `testdata/testoutput2` and emits a
UTF-8-safe, suffix-filtered compile-oracle corpus. Each JSONL row records
whether PCRE2 accepted or rejected the pattern at compile time.

THE INPUT IS READ AS pcre2test READS IT (REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, 2026-11-22; the vendored manual of the pinned
release, `doc/html/pcre2test.html`, sections PATTERN SYNTAX, COMMAND LINES and SUBJECT LINE SYNTAX):
  - "In between sets of test data, a line that begins with # is interpreted as a command line." After `#pop` or `#popcopy`
    the lines up to the next empty line are subjects of the popped pattern, so none of them begins a pattern;
  - "A pattern line must start with one of the following characters": the fifteen of PATTERN_DELIMITERS below. "This is
    interpreted as the pattern's delimiter." A non-blank line that starts with anything else is no pattern (pcre2test prints
    `** Invalid pattern delimiter` and skips to the next empty line);
  - "A regular expression may be continued over several input lines, in which case the newline characters are included
    within it." A backslash before the delimiter keeps it in the pattern, and "the escape and the delimiter form part of
    the pattern";
  - "If the terminating delimiter is immediately followed by a backslash, for example, /abc/\\ a backslash is added to
    the end of the pattern";
  - the rest of that line is the modifier list; "An empty line or the end of the file signals the end of the subject
    lines for a test".
Until 2026-11-22 a pattern was a line that begins with `/` and closes on that line. In 10.47's `testinput2` that reader
found 2,239 of the 2,311 patterns: it missed the 52 written with another delimiter (40 `"`, 9 `'`, 2 `%`, 1 `-`) and the
patterns that run over several lines, and it gave a missed pattern's `Failed:` line to the pattern before it.

THE VERDICT IS READ BY WALKING BOTH FILES IN STEP. pcre2test echoes every input line, so the output lines between the echo
of a pattern's last line and the echo of the next input line are what compiling that pattern printed:
  - `Failed: error N at offset M: message` with N positive is a compile error (PCRE2's compile errors are numbered from
    100): the case is `fail`, with its code, offset and message;
  - a `** ` line there (`** Unrecognized modifier …`, `** Invalid value in …`) means pcre2test refused the line and
    compiled nothing: the case has no compile verdict and is declined, never counted as accepted;
  - anything else: the pattern compiled, and the case is `ok`.
A `Failed:` line with a NEGATIVE code, or one that ends `in replacement`, comes from a later stage (matching,
substitution, the test harness's memory or API): the pattern compiled. It is recorded as `expected.later_stage` and takes no
part in the compile verdict. Until 2026-11-22 any `Failed:` line before the next pattern made the case a compile failure:
110 cases of 10.47's file were recorded so (40 substitution errors, 70 negative codes).

THE QUESTION EACH CELL ASKS IS THE DEFAULT-OPTION ONE (`ROUTED-IN-5`, part 2, 2026-11-22). The expected output holds
PCRE2's verdict under each pattern's own modifiers, and 1,617 of the 2,311 patterns carry some: `dupnames`,
`alt_extended_class`, `allow_empty_class`, `extended` and others change the syntax PCRE2 reads. A parser of PCRE2's default
syntax is held to the verdict under default options. For the 694 patterns with no modifier that is the expected output's
verdict. For the others it is measured: a pcre2test that reproduces the expected output on every pattern is run on each
pattern alone, with no modifier and no command line, and the patterns whose verdict, code or offset differ are written to
an ADOPTED RECORD, `manifests/pcre2_default_option_verdicts.tsv` (`--adopt-default-options`: a hand's act, no gate writes
it; `--verify-default-options` measures again wherever such a tool is installed). `expected` is the default-option verdict,
with `verdict_source` saying where it comes from; `expected.own_options` keeps what the expected output holds. Under this
question a modifier is no reason to decline a pattern: every readable UTF-8 pattern text is a cell.

`--self-test` reads each of these forms from a small input and output written by the test itself.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import re
import subprocess
from collections import Counter
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Tuple


ROOT = Path(__file__).resolve().parents[1]
REPO_ROOT = ROOT.parent
LOCKFILE = ROOT / "manifests" / "upstreams.lock.json"

DEFAULT_OUTPUT_JSONL = ROOT / "corpus" / "pcre2" / "canonical" / "pcre2_compile_oracle_cases.jsonl"
DEFAULT_SUMMARY_JSON = ROOT / "corpus" / "pcre2" / "canonical" / "pcre2_compile_oracle_summary.json"
DEFAULT_SKIP_JSONL = ROOT / "corpus" / "pcre2" / "canonical" / "pcre2_compile_oracle_skips.jsonl"
# The adopted record of default-option verdicts (tracked), and where the two verbs that run pcre2test keep their files.
DEFAULT_OPTIONS_RECORD = ROOT / "manifests" / "pcre2_default_option_verdicts.tsv"
ADOPTION_SCRATCH = REPO_ROOT / "rust" / "target" / "pcre2_default_options"

# Suffix modifiers under which the RAW pattern text is not what pcre2_compile
# sees, so pairing the raw text with the observed verdict is unsound by
# construction: `hex` re-encodes the pattern from hex bytes, `literal`/`glob`
# change the compile entrypoint, and `expand` (REGEX-PCRE2-FIDELITY.3.18)
# macro-expands `\[...]{n}` repetitions BEFORE compiling — e.g. testinput2's
# `/\[AB]{6000000000000000000000}/expand`, whose raw text is a plain err-105
# reject (`pcre2test` 10.47) while the ingested expectation said "ok".
# Since the cells ask the default-option question (ROUTED-IN-5, part 2) such a pattern is no longer declined: its raw text
# is asked with no modifier. The set now marks, in `expected.own_options`, that the verdict under the pattern's own
# modifiers is about another text than the cell's.
UNSUPPORTED_SUFFIX_TOKENS = {"expand", "glob", "hex", "literal"}

# The three forms pcre2test prints: `Failed: error 114 at offset 3: missing closing parenthesis`,
# `Failed: error -49 at offset 3 in replacement: unknown substring`, `Failed: error -48: no more memory`.
FAILED_RE = re.compile(rb"^Failed: error (-?\d+)(?: at offset (\d+))?( in replacement)?(?:: (.*))?$")
# The manual's list (PATTERN SYNTAX): "A pattern line must start with one of the following characters".
PATTERN_DELIMITERS = b"/!\"'`-=_:;,%&@~"
# The commands after which the lines up to the next empty line are subjects of a pattern taken from the stack.
SUBJECTS_FOLLOW_COMMANDS = (b"#pop", b"#popcopy")


def load_json(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def write_json(path: Path, payload: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as handle:
        json.dump(payload, handle, indent=2, ensure_ascii=False)
        handle.write("\n")


def write_jsonl(path: Path, rows: Iterable[Dict[str, Any]]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as handle:
        for row in rows:
            handle.write(json.dumps(row, ensure_ascii=False))
            handle.write("\n")


def resolve_pcre2_upstream(lockfile: Dict[str, Any]) -> Dict[str, Any]:
    for upstream in lockfile.get("upstreams", []):
        if upstream.get("name") == "pcre2":
            return upstream
    raise SystemExit("error: lockfile does not contain a pcre2 upstream")


def compact_line_preview(line: bytes, max_bytes: int = 96) -> str:
    preview = line[:max_bytes]
    try:
        rendered = preview.decode("utf-8")
    except UnicodeDecodeError:
        rendered = preview.decode("utf-8", errors="replace")
    return rendered.replace("\n", "\\n").replace("\r", "\\r")


def split_suffix_tokens(raw_suffix: str) -> List[str]:
    return [token.strip() for token in raw_suffix.split(",") if token.strip()]


def read_input(lines: List[bytes]) -> List[Dict[str, Any]]:
    """The patterns of a pcre2test input file, as pcre2test finds them (the module's header gives the rules).

    Each case: `line` and `end_line` (1-based, the pattern's first and last line), `delimiter`, `pattern` (bytes, or None
    when the line cannot begin a pattern or the pattern is never closed, with `unreadable` saying which), `modifiers`
    (bytes), `trailing_backslash`, and `last_line` (1-based, the last subject line, or `end_line`)."""
    cases: List[Dict[str, Any]] = []
    index, count = 0, len(lines)

    def blank(line: bytes) -> bool:
        return line.strip(b" \t\r") == b""

    while index < count:
        line = lines[index]
        if blank(line):
            index += 1
            continue
        if line.startswith(b"#"):
            command = line.split()[0]
            index += 1
            if command in SUBJECTS_FOLLOW_COMMANDS:
                while index < count and not blank(lines[index]):
                    index += 1
            continue
        start = index
        delimiter = line[:1]
        case: Dict[str, Any] = {"line": start + 1, "end_line": start + 1, "delimiter": delimiter, "pattern": None,
                                "modifiers": b"", "trailing_backslash": False, "unreadable": None}
        if delimiter not in PATTERN_DELIMITERS:
            case["unreadable"] = "invalid_delimiter"
        else:
            closing = delimiter
            buffer = line[1:]
            found = -1
            while True:
                scan = 0
                while scan < len(buffer):
                    byte = buffer[scan:scan + 1]
                    if byte == b"\\":
                        scan += 2          # the character after a backslash is never the closing delimiter
                        continue
                    if byte == closing:
                        found = scan
                        break
                    scan += 1
                if found >= 0 or index + 1 >= count:
                    break
                index += 1
                buffer = buffer + b"\n" + lines[index]
            if found < 0:
                case["unreadable"] = "unterminated"
            else:
                pattern, rest = buffer[:found], buffer[found + 1:]
                if rest.startswith(b"\\"):
                    pattern, rest = pattern + b"\\", rest[1:]
                    case["trailing_backslash"] = True
                case.update(pattern=pattern, modifiers=rest.strip(b" \t\r"))
            case["end_line"] = index + 1
        index += 1
        while index < count and not blank(lines[index]):
            index += 1
        case["last_line"] = index
        cases.append(case)
    return cases


def echo_positions(input_lines: List[bytes], output_lines: List[bytes]) -> List[Optional[int]]:
    """For each input line, the index of the output line that echoes it (the first equal line after the echo before
    it), or None when the output never repeats it."""
    positions: List[Optional[int]] = []
    cursor = 0
    for line in input_lines:
        probe = cursor
        while probe < len(output_lines) and output_lines[probe] != line:
            probe += 1
        if probe >= len(output_lines):
            positions.append(None)
            continue
        positions.append(probe)
        cursor = probe + 1
    return positions


def read_verdicts(input_lines: List[bytes], output_lines: List[bytes]) -> List[Dict[str, Any]]:
    """`read_input`'s cases, each with what the expected output says of it: `verdict` (`ok`, `fail`, or `none` with
    `no_verdict_reason`), the compile error's `code`, `offset` and `message`, and `later_stage` (a failure after the
    compile: `code`, `in_replacement`, `message`, `where`)."""
    cases = read_input(input_lines)
    echo = echo_positions(input_lines, output_lines)

    def echo_after(line_number: int) -> Optional[int]:
        """The output index where the input line AFTER the 1-based `line_number` is echoed (the output's end when the
        input ends there)."""
        return echo[line_number] if line_number < len(echo) else len(output_lines)

    for case in cases:
        case.update(verdict="none", no_verdict_reason=None, code=None, offset=None, message=None, later_stage=None)
        if case["pattern"] is None:
            case["no_verdict_reason"] = case["unreadable"]
            continue
        shown = echo[case["end_line"] - 1]
        compiled_until = echo_after(case["end_line"])
        case_until = echo_after(case["last_line"])
        if shown is None or compiled_until is None or case_until is None:
            case["no_verdict_reason"] = "not_echoed"
            continue
        case["verdict"] = "ok"
        for line in output_lines[shown + 1:compiled_until]:
            if line.startswith(b"** "):
                case.update(verdict="none", no_verdict_reason="refused_by_pcre2test", message=line.decode("latin-1"))
                break
            match = FAILED_RE.match(line)
            if not match:
                continue
            code = int(match.group(1))
            message = (match.group(4) or b"").decode("latin-1")
            if code > 0 and not match.group(3):
                case.update(verdict="fail", code=code, offset=int(match.group(2)) if match.group(2) else None,
                            message=message)
            else:
                case["later_stage"] = {"code": code, "in_replacement": bool(match.group(3)), "message": message,
                                       "where": "before a subject"}
            break
        if case["verdict"] == "ok" and case["later_stage"] is None:
            for line in output_lines[compiled_until:case_until]:
                match = FAILED_RE.match(line.strip())
                if match:
                    case["later_stage"] = {"code": int(match.group(1)), "in_replacement": bool(match.group(3)),
                                           "message": (match.group(4) or b"").decode("latin-1"),
                                           "where": "after a subject"}
                    break
    return cases


def default_options_input(cases: List[Dict[str, Any]]) -> Tuple[List[bytes], List[int]]:
    """The input that asks each readable pattern under PCRE2's default options: the pattern alone, as the file writes it
    between its delimiters (the backslash after the closing delimiter kept), with no modifier, no subject and no command
    line. Returns its lines and, for each pattern in order, the pattern's first line in the original input."""
    lines: List[bytes] = []
    origins: List[int] = []
    for case in cases:
        if case["pattern"] is None:
            continue
        delimiter = case["delimiter"]
        if case["trailing_backslash"]:
            text = delimiter + case["pattern"][:-1] + delimiter + b"\\"
        else:
            text = delimiter + case["pattern"] + delimiter
        lines += text.split(b"\n") + [b""]
        origins.append(case["line"])
    return lines, origins


def default_option_rows(
    own_cases: List[Dict[str, Any]], default_cases: List[Dict[str, Any]], origins: List[int]
) -> Tuple[List[Dict[str, Any]], Dict[str, int]]:
    """The record's rows: each pattern whose verdict, error code or error offset under default options (`default_cases`,
    read from the tool's output on `default_options_input`) is not the one the expected output holds under the pattern's
    own modifiers (`own_cases`). A pattern with no verdict there (a line pcre2test refuses) always has a row."""
    readable = [case for case in own_cases if case["pattern"] is not None]
    if len(readable) != len(default_cases) or len(readable) != len(origins):
        raise SystemExit(f"error: the default-option run holds {len(default_cases)} patterns, the input {len(readable)}")
    rows: List[Dict[str, Any]] = []
    counts = {"patterns": len(readable), "without_modifier": 0, "without_modifier_rows": 0, "with_modifier": 0}
    for own, default, origin in zip(readable, default_cases, origins):
        if own["line"] != origin or own["pattern"] != default["pattern"]:
            raise SystemExit(f"error: the default-option run lost its place at line {own['line']} of the input")
        if default["verdict"] not in ("ok", "fail"):
            raise SystemExit(f"error: no verdict under default options for the pattern at line {own['line']} "
                             f"({default['no_verdict_reason']})")
        bare = own["modifiers"] == b""
        counts["without_modifier" if bare else "with_modifier"] += 1
        if (own["verdict"], own["code"], own["offset"]) == (default["verdict"], default["code"], default["offset"]):
            continue
        if bare:
            counts["without_modifier_rows"] += 1
        rows.append({"line": own["line"], "own_parse": own["verdict"], "own_code": own["code"], "own_offset": own["offset"],
                     "default_parse": default["verdict"], "default_code": default["code"],
                     "default_offset": default["offset"], "default_message": default["message"] or ""})
    return rows, counts


RECORD_COLUMNS = ["line", "own_parse", "own_code", "own_offset", "default_parse", "default_code", "default_offset",
                  "default_message"]
RECORD_HEADER = """\
# PCRE2's compile verdict on a pattern of testdata/testinput2 under its DEFAULT options, for each pattern where that is not
# the verdict the expected output (testoutput2) holds under the pattern's own modifiers. A pattern with no row here has the
# expected output's verdict under default options too.
#
# AN ADOPTED RECORD, not a generated file: no gate and no build writes it. It is written by hand with
#   python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py --adopt-default-options [--pcre2test PATH]
# which runs a pcre2test that first reproduces the expected output on every pattern (the qualification below), then asks each
# pattern alone with no modifier and no command line. `--verify-default-options` measures again and compares, wherever such a
# tool is installed. The normalizer applies the rows; it refuses a record adopted for another test file (the digests below).
# REGEX-PCRE2-FIDELITY ROUTED-IN-5, part 2. The `#@` lines are the record's facts, a tab between name and value.
"""


def record_text(meta: Dict[str, str], rows: List[Dict[str, Any]]) -> str:
    def cell(value: Any) -> str:
        return "-" if value is None else str(value).replace("\t", " ").replace("\n", " ")

    lines = [RECORD_HEADER.rstrip("\n")]
    lines += [f"#@ {key}\t{value}" for key, value in meta.items()]
    lines.append("\t".join(RECORD_COLUMNS))
    for row in sorted(rows, key=lambda r: r["line"]):
        lines.append("\t".join(cell(row[column]) for column in RECORD_COLUMNS))
    return "\n".join(lines) + "\n"


def load_default_options_record(path: Path) -> Tuple[Dict[str, str], Dict[int, Dict[str, Any]]]:
    """The record's facts and its rows by the pattern's first line."""
    if not path.is_file():
        raise SystemExit(f"error: missing the default-option record: {path} (adopt it: --adopt-default-options)")
    meta: Dict[str, str] = {}
    rows: Dict[int, Dict[str, Any]] = {}
    columns: Optional[List[str]] = None

    def number(text: str) -> Optional[int]:
        return None if text == "-" else int(text)

    for line in path.read_text(encoding="utf-8").split("\n"):
        if line.startswith("#@ "):
            key, _, value = line[3:].partition("\t")
            meta[key] = value
        elif line.startswith("#") or not line:
            continue
        elif columns is None:
            columns = line.split("\t")
            if columns != RECORD_COLUMNS:
                raise SystemExit(f"error: {path} has the columns {columns}, expected {RECORD_COLUMNS}")
        else:
            cells = line.split("\t")
            if len(cells) != len(RECORD_COLUMNS):
                raise SystemExit(f"error: {path}: a row of {len(cells)} cells: {line[:80]!r}")
            raw = dict(zip(RECORD_COLUMNS, cells))
            row = {"line": int(raw["line"]), "own_parse": raw["own_parse"], "own_code": number(raw["own_code"]),
                   "own_offset": number(raw["own_offset"]), "default_parse": raw["default_parse"],
                   "default_code": number(raw["default_code"]), "default_offset": number(raw["default_offset"]),
                   "default_message": raw["default_message"]}
            if row["line"] in rows:
                raise SystemExit(f"error: {path}: two rows for line {row['line']}")
            if row["default_parse"] not in ("ok", "fail"):
                raise SystemExit(f"error: {path}: line {row['line']} has the default verdict {row['default_parse']!r}")
            rows[row["line"]] = row
    if columns is None:
        raise SystemExit(f"error: {path} holds no column line")
    if str(len(rows)) != meta.get("rows"):
        raise SystemExit(f"error: {path} holds {len(rows)} rows and says rows={meta.get('rows')!r}")
    return meta, rows


def sha256_of(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def resolve_tool(tool: str) -> str:
    """The tool as it will be run. `measure_default_options` runs it from the test data's directory (pcre2test resolves
    the files a test names against its working directory), so a tool given by a path (`rust/target/…/pcre2test`,
    `./pcre2test`) is made absolute first; a bare name is left to the search path. Found on 2026-11-23, verifying the
    record with a pcre2test built in scratch: a relative path answered `-version` from the caller's directory, then
    the first run from the other directory ended in a FileNotFoundError traceback."""
    return str(Path(tool).resolve()) if os.sep in tool else tool


def measure_default_options(tool: str, input_bytes: bytes, output_bytes: bytes, testdata_dir: Path) -> Dict[str, Any]:
    """Run `tool` twice: on the input as it is (does it reproduce the expected output? the qualification), then on every
    pattern alone under default options. Scratch files go under rust/target. Returns `tool_version`, `available`,
    `qualified`, `disagreements` (the lines where the tool and the expected output part), `rows` and `counts`."""
    tool = resolve_tool(tool)
    result: Dict[str, Any] = {"tool": tool, "available": False, "qualified": False, "tool_version": None,
                              "disagreements": [], "rows": [], "counts": {}}
    try:
        version = subprocess.run([tool, "-version"], capture_output=True, text=True, timeout=60)
    except (OSError, subprocess.TimeoutExpired):
        return result
    first = (version.stdout or version.stderr).strip().splitlines()
    if version.returncode != 0 or not first or not first[0].startswith("PCRE2 version"):
        return result
    result.update(available=True, tool_version=first[0].strip())
    ADOPTION_SCRATCH.mkdir(parents=True, exist_ok=True)

    def run(stem: str, data: bytes, cwd: Path) -> bytes:
        source, target = ADOPTION_SCRATCH / f"{stem}.in", ADOPTION_SCRATCH / f"{stem}.out"
        source.write_bytes(data)
        if target.exists():
            target.unlink()
        try:
            subprocess.run([tool, str(source), str(target)], cwd=str(cwd), capture_output=True, timeout=1800)
        except (OSError, subprocess.TimeoutExpired):
            return b""  # no output: the qualification below fails and the verb says NOT VERIFIED HERE
        return target.read_bytes() if target.is_file() else b""

    input_lines = input_bytes.split(b"\n")
    own = read_verdicts(input_lines, output_bytes.split(b"\n"))
    # the test file loads `./testbtables`, so the tool runs where the test data is; its output goes to scratch
    again = read_verdicts(input_lines, run("own_modifiers", input_bytes, testdata_dir).split(b"\n"))
    result["disagreements"] = [a["line"] for a, b in zip(own, again)
                               if (a["verdict"], a["code"], a["offset"]) != (b["verdict"], b["code"], b["offset"])]
    result["counts"]["patterns"] = len(own)
    if result["disagreements"] or len(own) != len(again):
        return result
    result["qualified"] = True
    default_lines, origins = default_options_input(own)
    default_cases = read_verdicts(default_lines, run("default_options", b"\n".join(default_lines), ADOPTION_SCRATCH).split(b"\n"))
    rows, counts = default_option_rows(own, default_cases, origins)
    result["rows"] = rows
    result["counts"].update(counts)
    return result


def default_options_verb(verb: str, tool: str, record_path: Path, upstream: Dict[str, Any], upstream_root: Path) -> int:
    """`adopt`: measure and write the record. `verify`: measure and compare with the record. One printed line decides:
    `PCRE2-DEFAULT-OPTIONS: ADOPTED|VERIFIED|DIFFERS|NOT VERIFIED HERE …`."""
    testdata = upstream_root / "testdata"
    input_bytes, output_bytes = (testdata / "testinput2").read_bytes(), (testdata / "testoutput2").read_bytes()
    measured = measure_default_options(tool, input_bytes, output_bytes, testdata)
    if not measured["available"]:
        print(f"PCRE2-DEFAULT-OPTIONS: NOT VERIFIED HERE (no pcre2test answers `{tool} -version`)")
        return 0 if verb == "verify" else 2
    if not measured["qualified"]:
        print(f"PCRE2-DEFAULT-OPTIONS: NOT VERIFIED HERE ({measured['tool_version']} does not reproduce the expected output of "
              f"{upstream['ref']}: {len(measured['disagreements'])} of {measured['counts']['patterns']} patterns differ, first "
              f"at line {measured['disagreements'][0] if measured['disagreements'] else '?'})")
        return 0 if verb == "verify" else 2
    counts = measured["counts"]
    if counts["without_modifier_rows"]:
        # a pattern with no modifier is asked the same question twice; a difference means a command line of the file decided
        print(f"PCRE2-DEFAULT-OPTIONS: {counts['without_modifier_rows']} pattern(s) with no modifier read differently once "
              "the file's command lines are dropped; each has a row")
    if verb == "adopt":
        meta = {
            "upstream_ref": upstream["ref"],
            "testinput2_sha256": sha256_of(input_bytes),
            "testoutput2_sha256": sha256_of(output_bytes),
            "tool_version": measured["tool_version"],
            "qualification": f"{counts['patterns']} of {counts['patterns']} patterns: under each pattern's own modifiers the "
                             "tool's verdict, error code and offset are the expected output's",
            "adopted": datetime.date.today().isoformat(),
            "patterns": str(counts["patterns"]),
            "without_modifier": str(counts["without_modifier"]),
            "without_modifier_rows": str(counts["without_modifier_rows"]),
            "with_modifier": str(counts["with_modifier"]),
            "rows": str(len(measured["rows"])),
        }
        record_path.parent.mkdir(parents=True, exist_ok=True)
        record_path.write_text(record_text(meta, measured["rows"]), encoding="utf-8")
        print(f"PCRE2-DEFAULT-OPTIONS: ADOPTED rows={len(measured['rows'])} patterns={counts['patterns']} "
              f"without_modifier={counts['without_modifier']} with_modifier={counts['with_modifier']} "
              f"tool=\"{measured['tool_version']}\" record={repo_relative(record_path)}")
        return 0
    meta, recorded = load_default_options_record(record_path)
    key = lambda row: (row["own_parse"], row["own_code"], row["own_offset"], row["default_parse"], row["default_code"],
                       row["default_offset"])
    now = {row["line"]: row for row in measured["rows"]}
    differing = sorted(line for line in set(now) | set(recorded)
                       if line not in now or line not in recorded or key(now[line]) != key(recorded[line]))
    if differing:
        print(f"PCRE2-DEFAULT-OPTIONS: DIFFERS rows_recorded={len(recorded)} rows_measured={len(now)} "
              f"lines_that_differ={len(differing)} first={differing[:8]} tool=\"{measured['tool_version']}\" "
              f"recorded_with=\"{meta.get('tool_version')}\"")
        return 1
    print(f"PCRE2-DEFAULT-OPTIONS: VERIFIED rows={len(recorded)} patterns={counts['patterns']} "
          f"tool=\"{measured['tool_version']}\" recorded_with=\"{meta.get('tool_version')}\"")
    return 0


def build_case(
    upstream: Dict[str, Any],
    relative_file: str,
    case: Dict[str, Any],
    pattern: str,
    raw_suffix: str,
    suffix_tokens: List[str],
    asked: Dict[str, Any],
) -> Dict[str, Any]:
    normalized_tokens = [token.lower() for token in suffix_tokens]
    tags = ["upstream-pcre2test", "compile-oracle"]
    tags.extend(f"suffix:{token}" for token in normalized_tokens)

    notes = []
    if raw_suffix:
        notes.append(f"pcre2test_suffix={raw_suffix}")

    line_number = case["line"]
    failed = asked["parse"] == "fail"
    own_failed = case["verdict"] == "fail"
    return {
        "id": f"pcre2:{relative_file}:line_{line_number}",
        "flavor": "pcre2",
        "tier": "canonical",
        "pattern": pattern,
        "source": {
            "repo": upstream["repo"],
            "ref": upstream["ref"],
            "file": relative_file,
            "case_ref": f"line_{line_number}",
            "line_start": line_number,
            "line_end": case["end_line"],
            "parent_case_id": None,
        },
        "wrapper": {
            "kind": "pcre2test",
            "delimiter": case["delimiter"].decode("latin-1"),
            "trailing_backslash": case["trailing_backslash"],
            "modifiers": None,
            "callsite": None,
        },
        "compile": {
            # the modifiers the test file gives the pattern; the verdict in `expected` is under NONE of them
            "options": suffix_tokens,
            "newline": None,
            "bsr": None,
            "jit": None,
        },
        "expected": {
            # PCRE2's verdict on the pattern text under its default options: what a parser of the default syntax is held to
            "parse": asked["parse"],
            "error_layer": "compile" if failed else None,
            "error_code": asked["code"],
            "error_offset": asked["offset"],
            "error_message": asked["message"] if failed else None,
            "verdict_source": asked["source"],
            # what the expected output holds under the pattern's own modifiers (`none`: pcre2test compiled nothing)
            "own_options": {
                "parse": case["verdict"],
                "no_verdict_reason": case["no_verdict_reason"],
                "error_code": case["code"] if own_failed else None,
                "error_offset": case["offset"] if own_failed else None,
                "error_message": case["message"] if own_failed else None,
                "later_stage": case["later_stage"],
                # false under `hex`, `literal`, `expand`, `glob`: that verdict is about another text than `pattern`
                "raw_text_is_what_was_compiled": not (set(normalized_tokens) & UNSUPPORTED_SUFFIX_TOKENS),
            },
        },
        "subjects": [],
        "tags": tags,
        "notes": notes,
    }


def repo_relative(path: Path) -> str:
    """`path` spelled relative to the repository root when it lives inside it.

    Repo-root-relative paths are project policy precisely so a recorded path does not depend
    on where the clone lives — the same reason `stimuli/run_external_corpus.sh` emits a
    relative column 3 (CORPUS-GRAD-ALL.2.1, which found a tracked artifact rooted at a
    foreign checkout)."""
    try:
        return str(Path(path).resolve().relative_to(REPO_ROOT))
    except ValueError:
        return str(path)


def normalize(
    upstream: Dict[str, Any],
    relative_file: str,
    input_bytes: bytes,
    output_bytes: bytes,
    record_rows: Dict[int, Dict[str, Any]],
    max_cases: int = 0,
) -> Tuple[List[Dict[str, Any]], List[Dict[str, Any]], Dict[str, Any]]:
    """The emitted rows, the declined cases and the counts of one input / expected-output pair, each pattern asked under
    default options: `record_rows` holds the patterns whose verdict there is not the expected output's."""
    input_lines = input_bytes.split(b"\n")
    cases = read_verdicts(input_lines, output_bytes.split(b"\n"))

    rows: List[Dict[str, Any]] = []
    skips: List[Dict[str, Any]] = []
    option_counts: Counter[str] = Counter()
    skip_reason_counts: Counter[str] = Counter()
    no_verdict_reason_counts: Counter[str] = Counter()
    expected_parse_counts: Counter[str] = Counter()
    own_parse_counts: Counter[str] = Counter()
    source_counts: Counter[str] = Counter()
    delimiter_counts: Counter[str] = Counter()
    later_stage_total = 0
    used_rows = set()

    def decline(case: Dict[str, Any], reason: str, **more: Any) -> None:
        skip_reason_counts[reason] += 1
        skips.append(
            {
                "source": {
                    "repo": upstream["repo"],
                    "ref": upstream["ref"],
                    "file": relative_file,
                    "line_start": case["line"],
                    "line_end": case["end_line"],
                },
                "reason": reason,
                **more,
                "raw_line_preview": compact_line_preview(b"\n".join(input_lines[case["line"] - 1:case["end_line"]])),
            }
        )

    for case in cases:
        delimiter_counts[case["delimiter"].decode("latin-1")] += 1
        if case["pattern"] is None:
            # no pattern was read on this line (pcre2test reads none either), so there is no text to ask about
            no_verdict_reason_counts[case["no_verdict_reason"]] += 1
            decline(case, "no_pattern", no_verdict_reason=case["no_verdict_reason"])
            continue
        try:
            pattern = case["pattern"].decode("utf-8")
            raw_suffix = case["modifiers"].decode("utf-8")
        except UnicodeDecodeError:
            decline(case, "utf8_decode_failure")
            continue

        suffix_tokens = split_suffix_tokens(raw_suffix)
        normalized_tokens = [token.lower() for token in suffix_tokens]
        record = record_rows.get(case["line"])
        if record is not None:
            used_rows.add(case["line"])
            if (record["own_parse"], record["own_code"], record["own_offset"]) != (case["verdict"], case["code"], case["offset"]):
                raise SystemExit(
                    f"error: the default-option record's row for line {case['line']} was adopted against another verdict "
                    f"under the pattern's own modifiers ({record['own_parse']} {record['own_code']}) than the expected "
                    f"output holds ({case['verdict']} {case['code']}); adopt the record again"
                )
            asked = {"parse": record["default_parse"], "code": record["default_code"], "offset": record["default_offset"],
                     "message": record["default_message"], "source": "default_options_record"}
        elif case["verdict"] in ("ok", "fail"):
            asked = {"parse": case["verdict"], "code": case["code"], "offset": case["offset"], "message": case["message"],
                     "source": "expected_output" if not suffix_tokens else "expected_output_same_under_default_options"}
        else:
            raise SystemExit(
                f"error: the pattern at line {case['line']} has no verdict in the expected output "
                f"({case['no_verdict_reason']}) and no row in the default-option record; adopt the record again"
            )

        expected_parse_counts[asked["parse"]] += 1
        own_parse_counts[case["verdict"]] += 1
        if case["verdict"] == "none":
            no_verdict_reason_counts[case["no_verdict_reason"]] += 1
        source_counts[asked["source"]] += 1
        option_counts.update(normalized_tokens)
        if case["later_stage"] is not None:
            later_stage_total += 1
        rows.append(build_case(upstream, relative_file, case, pattern, raw_suffix, suffix_tokens, asked))

        if max_cases > 0 and len(rows) >= max_cases:
            break

    unused = sorted(set(record_rows) - used_rows)
    if unused and max_cases == 0:
        # a row for a line that begins no emitted pattern: the record and the test file have parted
        declined_lines = {skip["source"]["line_start"] for skip in skips}
        stray = [line for line in unused if line not in declined_lines]
        if stray:
            raise SystemExit(f"error: the default-option record holds rows for lines that begin no pattern: {stray[:8]}")

    counts = {
        "pattern_specs_detected_input": len(cases),
        # the output's side of the same population: the patterns whose last line the expected output echoes
        "pattern_specs_detected_output": sum(1 for case in cases if case["no_verdict_reason"] != "not_echoed"),
        "cases_emitted": len(rows),
        "max_cases": max_cases,
        "question": "PCRE2's compile verdict on the pattern text under its default options",
        "expected_parse_counts": dict(sorted(expected_parse_counts.items())),
        "verdict_source_counts": dict(sorted(source_counts.items())),
        "own_options_parse_counts": dict(sorted(own_parse_counts.items())),
        "skip_reason_counts": dict(sorted(skip_reason_counts.items())),
        "no_compile_verdict_reason_counts": dict(sorted(no_verdict_reason_counts.items())),
        "compile_option_counts": dict(sorted(option_counts.items())),
        "delimiter_counts": dict(sorted(delimiter_counts.items())),
        "patterns_over_several_lines": sum(1 for case in cases if case["end_line"] > case["line"]),
        "patterns_with_trailing_backslash": sum(1 for case in cases if case["trailing_backslash"]),
        "compiled_with_later_stage_failure": later_stage_total,
    }
    return rows, skips, counts


def self_test() -> int:
    """Each form the header names, read from an input and an expected output written here."""
    upstream = {"repo": "self-test", "ref": "self-test"}
    blocks = [
        # (the input lines of one case, what pcre2test prints after the pattern, what it prints after the subjects)
        ([b"# a comment line", b"#forbid_utf"], [], []),
        ([b"/abc/", b"    abc"], [], [b" 0: abc"]),
        ([b'"a(b"'], [b"Failed: error 114 at offset 3: missing closing parenthesis"], []),
        ([b"'x\\'y'I"], [b"Capture group count = 0"], []),
        ([b"/a", b"b/", b"    x"], [], [b"No match"]),
        ([b"/abc/\\"], [b"Failed: error 101 at offset 4: \\ at end of pattern"], []),
        ([b"/abd/replace=[$9]", b"    abd"], [], [b"Failed: error -49 at offset 3 in replacement: unknown substring"]),
        ([b"/x/bad_modifier"], [b'** Unrecognized modifier "bad_modifier"'], []),
        ([b"%a/b%", b"    a/b"], [], [b" 0: a/b"]),
        ([b"/a+/", b"    aaa"], [], [b"Failed: error -47: match limit exceeded"]),
        ([b"`ab`"], [], []),
        ([b"{ab}", b"    ab"], [b"** Invalid pattern delimiter '{' (x7b)."], []),
        ([b"#pop", b"    /not a pattern/"], [], []),
        ([b"/61 62/hex"], [], []),
        ([b"/\xff/"], [], []),
        ([b"/a\\/b/"], [], []),
        ([b"/(?<n>a)(?<n>b)/dupnames"], [], []),
    ]
    input_lines: List[bytes] = []
    output_lines: List[bytes] = [b"PCRE2 version self-test", b""]
    for case_lines, after_pattern, after_subjects in blocks:
        comments = all(line.startswith(b"#") for line in case_lines)
        subjects = [line for line in case_lines if line.startswith(b"    ")]
        pattern_lines = [line for line in case_lines if not line.startswith(b"    ")]
        input_lines += case_lines + ([] if comments else [b""])
        output_lines += pattern_lines + after_pattern + subjects + after_subjects + ([] if comments else [b""])
    input_bytes, output_bytes = b"\n".join(input_lines), b"\n".join(output_lines)
    own = read_verdicts(input_lines, output_lines)
    line_of = {case["pattern"]: case["line"] for case in own if case["pattern"] is not None}
    # the record of this small file: the refused line compiles under default options, and the duplicate names do not
    record = {
        line_of[b"x"]: {"line": line_of[b"x"], "own_parse": "none", "own_code": None, "own_offset": None,
                        "default_parse": "ok", "default_code": None, "default_offset": None, "default_message": ""},
        line_of[b"(?<n>a)(?<n>b)"]: {"line": line_of[b"(?<n>a)(?<n>b)"], "own_parse": "ok", "own_code": None,
                                     "own_offset": None, "default_parse": "fail", "default_code": 143,
                                     "default_offset": 13, "default_message": "two named subpatterns have the same name"},
    }
    rows, skips, counts = normalize(upstream, "selftest/input", input_bytes, output_bytes, record)
    by_pattern = {row["pattern"]: row for row in rows}
    skipped = {skip["raw_line_preview"]: skip for skip in skips}

    passed = failed = 0

    def check(label: str, condition: bool) -> None:
        nonlocal passed, failed
        if condition:
            passed += 1
            print(f"  PASS  {label}")
        else:
            failed += 1
            print(f"  FAIL  {label}")

    def expected(pattern: str) -> Dict[str, Any]:
        return by_pattern.get(pattern, {}).get("expected", {})

    def refuses(label: str, record_rows: Dict[int, Dict[str, Any]], words: str) -> None:
        try:
            normalize(upstream, "selftest/input", input_bytes, output_bytes, record_rows)
        except SystemExit as stop:
            check(label, words in str(stop))
        else:
            check(label, False)

    # ---- the reader
    check("fifteen lines begin a case; the command lines and the subjects after #pop are none of them",
          counts["pattern_specs_detected_input"] == 15)
    check("every case is echoed", counts["pattern_specs_detected_output"] == 15)
    check("cells and declined cases close over the cases",
          counts["cases_emitted"] + sum(counts["skip_reason_counts"].values()) == 15)
    check("a pattern with no failure compiles, and with no modifier its verdict is the expected output's",
          expected("abc").get("parse") == "ok" and expected("abc").get("verdict_source") == "expected_output"
          and expected("abc").get("own_options", {}).get("parse") == "ok")
    check("a quotation mark delimits a pattern, and its compile error is its own",
          {key: expected("a(b").get(key) for key in ("parse", "error_layer", "error_code", "error_offset", "error_message")}
          == {"parse": "fail", "error_layer": "compile", "error_code": 114, "error_offset": 3,
              "error_message": "missing closing parenthesis"})
    check("an apostrophe delimits a pattern and an escaped delimiter stays in it",
          expected("x\\'y").get("parse") == "ok"
          and expected("x\\'y").get("verdict_source") == "expected_output_same_under_default_options")
    check("a pattern runs over two lines",
          by_pattern.get("a\nb", {}).get("source", {}).get("line_end") == by_pattern.get("a\nb", {}).get("source", {}).get("line_start", -9) + 1)
    check("a backslash after the closing delimiter joins the pattern",
          expected("abc\\").get("error_code") == 101 and by_pattern["abc\\"]["wrapper"]["trailing_backslash"] is True)
    check("a substitution error leaves the pattern compiled, recorded as a later stage of its own run",
          expected("abd").get("parse") == "ok" and expected("abd").get("error_code") is None
          and expected("abd").get("own_options", {}).get("later_stage")
          == {"code": -49, "in_replacement": True, "message": "unknown substring", "where": "after a subject"})
    check("a negative code after a subject is a later stage",
          expected("a+").get("parse") == "ok" and (expected("a+").get("own_options", {}).get("later_stage") or {}).get("code") == -47)
    check("a percent sign delimits a pattern that holds a slash", by_pattern.get("a/b", {}).get("wrapper", {}).get("delimiter") == "%")
    check("a grave accent delimits a pattern", by_pattern.get("ab", {}).get("wrapper", {}).get("delimiter") == "`")
    check("a brace is no delimiter: the line and its subject are one declined case, with no pattern to ask about",
          [(skip["reason"], skip["no_verdict_reason"]) for skip in skips if skip["raw_line_preview"] == "{ab}"]
          == [("no_pattern", "invalid_delimiter")])
    check("a subject after #pop begins no pattern", "not a pattern" not in by_pattern)
    check("a pattern that is not UTF-8 is declined", [skip["reason"] for skip in skips if skip["reason"] != "no_pattern"] == ["utf8_decode_failure"])
    check("an escaped slash does not close the pattern", "a\\/b" in by_pattern)
    check("the summary counts the later stages", counts["compiled_with_later_stage_failure"] == 2)

    # ---- the default-option question
    check("a line pcre2test refuses under its modifiers is asked through the record",
          expected("x").get("parse") == "ok" and expected("x").get("verdict_source") == "default_options_record"
          and expected("x").get("own_options", {}).get("parse") == "none"
          and expected("x").get("own_options", {}).get("no_verdict_reason") == "refused_by_pcre2test")
    check("a verdict that an option gave is replaced by the default-option one, the own verdict kept beside it",
          {key: expected("(?<n>a)(?<n>b)").get(key) for key in ("parse", "error_code", "error_offset", "verdict_source")}
          == {"parse": "fail", "error_code": 143, "error_offset": 13, "verdict_source": "default_options_record"}
          and expected("(?<n>a)(?<n>b)").get("own_options", {}).get("parse") == "ok")
    check("a hex pattern's raw text is a cell under the default question", expected("61 62").get("parse") == "ok")
    check("thirteen cells: eleven by the expected output, two by the record",
          counts["cases_emitted"] == 13 and counts["verdict_source_counts"].get("default_options_record") == 2)
    default_lines, origins = default_options_input(own)
    check("the default-option input holds each pattern alone: no modifier, no subject, no command line",
          b"'x\\'y'" in default_lines and b"'x\\'y'I" not in default_lines and b"/abd/" in default_lines
          and not any(line.startswith(b"#") or line.startswith(b"    ") for line in default_lines)
          and len(origins) == 14)
    check("it keeps the backslash after the closing delimiter and a pattern's two lines",
          b"/abc/\\" in default_lines and default_lines[default_lines.index(b"/a"):default_lines.index(b"/a") + 2] == [b"/a", b"b/"])
    # the tool's answer, written here: every pattern echoed, the duplicate names refused
    answer: List[bytes] = []
    for line in default_lines:
        answer.append(line)
        if line == b"/(?<n>a)(?<n>b)/":
            answer.append(b"Failed: error 143 at offset 13: two named subpatterns have the same name")
        if line == b'"a(b"':
            answer.append(b"Failed: error 114 at offset 3: missing closing parenthesis")
        if line == b"/abc/\\":
            answer.append(b"Failed: error 101 at offset 4: \\ at end of pattern")
    measured, tally = default_option_rows(own, read_verdicts(default_lines, answer), origins)
    check("the record's rows are the patterns whose verdict differs, and the one that had none",
          sorted(row["line"] for row in measured) == sorted(record)
          and tally == {"patterns": 14, "without_modifier": 9, "without_modifier_rows": 0, "with_modifier": 5})
    meta = {"upstream_ref": "self-test", "rows": str(len(measured))}
    scratch = ADOPTION_SCRATCH / "self_test_record.tsv"
    scratch.parent.mkdir(parents=True, exist_ok=True)
    scratch.write_text(record_text(meta, measured), encoding="utf-8")
    read_meta, read_rows = load_default_options_record(scratch)
    check("a record written is the record read", read_meta == meta and read_rows == {row["line"]: row for row in measured}
          and all(read_rows[line]["default_parse"] == record[line]["default_parse"] for line in record))
    scratch.unlink()

    check("a tool named without a directory is left to the search path", resolve_tool("pcre2test") == "pcre2test")
    by_path = resolve_tool(os.path.join("some", "dir", "pcre2test"))
    check("a tool given by a relative path is run by its absolute path",
          os.path.isabs(by_path) and by_path.endswith(os.path.join(os.sep + "some", "dir", "pcre2test")))

    # ---- controls
    cut = [line for line in output_lines if line != b"`ab`"]
    _, cut_skips, cut_counts = normalize(upstream, "selftest/input", input_bytes, b"\n".join(cut),
                                         {**record, line_of[b"ab"]: dict(record[line_of[b"x"]], line=line_of[b"ab"])})
    check("control: a pattern the output does not echo counts on one side only",
          cut_counts["pattern_specs_detected_output"] == 14 and cut_counts["pattern_specs_detected_input"] == 15)
    unclosed = read_verdicts([b"/never closed", b"    x", b""], [b"/never closed", b"    x", b""])
    check("control: a pattern that is never closed is no pattern", [case["no_verdict_reason"] for case in unclosed] == ["unterminated"])
    lettered = read_verdicts([b"abc", b""], [b"abc", b""])
    check("control: a line that begins with a letter is no pattern", [case["no_verdict_reason"] for case in lettered] == ["invalid_delimiter"])
    refuses("control: a pattern with no verdict and no row in the record stops the run",
            {line: row for line, row in record.items() if line != line_of[b"x"]}, "no row in the default-option record")
    refuses("control: a row adopted against another verdict of the expected output stops the run",
            {**record, line_of[b"abc"]: dict(record[line_of[b"x"]], line=line_of[b"abc"], own_parse="fail", own_code=199)},
            "adopted against another verdict")
    refuses("control: a row for a line that begins no pattern stops the run",
            {**record, 9999: dict(record[line_of[b"x"]], line=9999)}, "begin no pattern")

    print(f"PCRE2-COMPILE-ORACLE-NORMALIZER-SELF-TEST: checks={passed + failed} passed={passed} failed={failed}")
    return 0 if failed == 0 else 1


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--output-jsonl", type=Path, default=DEFAULT_OUTPUT_JSONL)
    parser.add_argument("--summary-json", type=Path, default=DEFAULT_SUMMARY_JSON)
    parser.add_argument("--skip-jsonl", type=Path, default=DEFAULT_SKIP_JSONL)
    parser.add_argument("--max-cases", type=int, default=0)
    parser.add_argument("--default-options-record", type=Path, default=DEFAULT_OPTIONS_RECORD,
                        help="the adopted record of default-option verdicts (tracked)")
    parser.add_argument("--pcre2test", default="pcre2test", help="the pcre2test the two verbs below run")
    parser.add_argument("--adopt-default-options", action="store_true",
                        help="measure every pattern under default options with a qualified pcre2test and WRITE the record")
    parser.add_argument("--verify-default-options", action="store_true",
                        help="measure again and compare with the record; prints NOT VERIFIED HERE without a qualified tool")
    parser.add_argument("--self-test", action="store_true", help="read every form the header names from texts written here")
    args = parser.parse_args()

    if args.self_test:
        raise SystemExit(self_test())

    if args.max_cases < 0:
        raise SystemExit("error: --max-cases must be >= 0")

    lockfile = load_json(LOCKFILE)
    upstream = resolve_pcre2_upstream(lockfile)
    upstream_root = ROOT / upstream["destination"]
    input_path = upstream_root / "testdata" / "testinput2"
    output_path = upstream_root / "testdata" / "testoutput2"

    if not input_path.is_file():
        raise SystemExit(f"error: missing PCRE2 input file: {input_path}")
    if not output_path.is_file():
        raise SystemExit(f"error: missing PCRE2 output file: {output_path}")

    if args.adopt_default_options or args.verify_default_options:
        if args.adopt_default_options and args.verify_default_options:
            raise SystemExit("error: one verb at a time")
        raise SystemExit(default_options_verb("adopt" if args.adopt_default_options else "verify", args.pcre2test,
                                              args.default_options_record, upstream, upstream_root))

    input_bytes, output_bytes = input_path.read_bytes(), output_path.read_bytes()
    record_meta, record_rows = load_default_options_record(args.default_options_record)
    for name, data in (("testinput2_sha256", input_bytes), ("testoutput2_sha256", output_bytes)):
        if record_meta.get(name) != sha256_of(data):
            raise SystemExit(
                f"error: {repo_relative(args.default_options_record)} was adopted for another {name.split('_')[0]} "
                f"({str(record_meta.get(name))[:12]}… against {sha256_of(data)[:12]}…); adopt it again for this test file"
            )

    relative_file = input_path.relative_to(upstream_root).as_posix()
    rows, skips, counts = normalize(upstream, relative_file, input_bytes, output_bytes, record_rows, args.max_cases)

    if counts["pattern_specs_detected_input"] != counts["pattern_specs_detected_output"]:
        raise SystemExit(
            "error: input/output case count drift for testinput2/testoutput2 "
            f"({counts['pattern_specs_detected_input']} != {counts['pattern_specs_detected_output']}): "
            "the expected output does not echo every pattern of the input"
        )

    summary = {
        "source": "pcre2",
        "repo": upstream["repo"],
        "ref": upstream["ref"],
        "mode": "compile-oracle-normalization",
        "input_file": "testdata/testinput2",
        "output_file": "testdata/testoutput2",
        **counts,
        "default_options_record": {
            "path": repo_relative(args.default_options_record),
            "rows": len(record_rows),
            "tool_version": record_meta.get("tool_version"),
            "adopted": record_meta.get("adopted"),
        },
        # ⛔ REPO-ROOT-RELATIVE, NEVER THE PATH AS GIVEN (DONE-BAR-VISIBILITY.3c).
        # This block records WHERE the artifact was written, which is a property of the
        # INVOCATION and not of the census — so writing the caller's path made the tracked
        # summary a function of whose machine ran it. Measured 2026-08-30: the committed
        # artifact carried absolute paths into a home-directory checkout on a different
        # VOLUME from this repository, which (a) violates the repo-root-relative path policy
        # and (b) made the summary non-reproducible BY CONSTRUCTION, so no freshness gate
        # could ever compare it byte-for-byte against a fresh run. A path outside the repo
        # is left as-is rather than mangled: a scratch run says plainly that it went
        # somewhere else.
        "outputs": {
            "jsonl": repo_relative(args.output_jsonl),
            "summary_json": repo_relative(args.summary_json),
            "skip_jsonl": repo_relative(args.skip_jsonl),
        },
    }

    write_jsonl(args.output_jsonl, rows)
    write_json(args.summary_json, summary)
    write_jsonl(args.skip_jsonl, skips)

    print(
        json.dumps(
            {
                "cases_emitted": len(rows),
                "expected_parse_counts": counts["expected_parse_counts"],
                "verdict_source_counts": counts["verdict_source_counts"],
                "skip_reason_counts": counts["skip_reason_counts"],
            },
            ensure_ascii=False,
        )
    )


if __name__ == "__main__":
    main()
