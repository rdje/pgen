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

`--self-test` reads each of these forms from a small input and output written by the test itself.
"""

from __future__ import annotations

import argparse
import json
import re
from collections import Counter
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Tuple


ROOT = Path(__file__).resolve().parents[1]
REPO_ROOT = ROOT.parent
LOCKFILE = ROOT / "manifests" / "upstreams.lock.json"

DEFAULT_OUTPUT_JSONL = ROOT / "corpus" / "pcre2" / "canonical" / "pcre2_compile_oracle_cases.jsonl"
DEFAULT_SUMMARY_JSON = ROOT / "corpus" / "pcre2" / "canonical" / "pcre2_compile_oracle_summary.json"
DEFAULT_SKIP_JSONL = ROOT / "corpus" / "pcre2" / "canonical" / "pcre2_compile_oracle_skips.jsonl"

# Suffix modifiers under which the RAW pattern text is not what pcre2_compile
# sees, so pairing the raw text with the observed verdict is unsound by
# construction: `hex` re-encodes the pattern from hex bytes, `literal`/`glob`
# change the compile entrypoint, and `expand` (REGEX-PCRE2-FIDELITY.3.18)
# macro-expands `\[...]{n}` repetitions BEFORE compiling — e.g. testinput2's
# `/\[AB]{6000000000000000000000}/expand`, whose raw text is a plain err-105
# reject (`pcre2test` 10.47) while the ingested expectation said "ok".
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


def build_case(
    upstream: Dict[str, Any],
    relative_file: str,
    case: Dict[str, Any],
    pattern: str,
    raw_suffix: str,
    suffix_tokens: List[str],
) -> Dict[str, Any]:
    normalized_tokens = [token.lower() for token in suffix_tokens]
    tags = ["upstream-pcre2test", "compile-oracle"]
    tags.extend(f"suffix:{token}" for token in normalized_tokens)

    notes = []
    if raw_suffix:
        notes.append(f"pcre2test_suffix={raw_suffix}")

    line_number = case["line"]
    failed = case["verdict"] == "fail"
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
            "options": suffix_tokens,
            "newline": None,
            "bsr": None,
            "jit": None,
        },
        "expected": {
            "parse": case["verdict"],
            "error_layer": "compile" if failed else None,
            "error_code": case["code"],
            "error_offset": case["offset"],
            "error_message": case["message"] if failed else None,
            "later_stage": case["later_stage"],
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
    max_cases: int = 0,
) -> Tuple[List[Dict[str, Any]], List[Dict[str, Any]], Dict[str, Any]]:
    """The emitted rows, the declined cases and the counts of one input / expected-output pair."""
    input_lines = input_bytes.split(b"\n")
    cases = read_verdicts(input_lines, output_bytes.split(b"\n"))

    rows: List[Dict[str, Any]] = []
    skips: List[Dict[str, Any]] = []
    option_counts: Counter[str] = Counter()
    unsupported_token_counts: Counter[str] = Counter()
    skip_reason_counts: Counter[str] = Counter()
    no_verdict_reason_counts: Counter[str] = Counter()
    expected_parse_counts: Counter[str] = Counter()
    delimiter_counts: Counter[str] = Counter()
    later_stage_total = 0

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
        if case["verdict"] == "none":
            # pcre2test compiled nothing here, so there is no verdict to hold a parser to: declined, never "ok".
            no_verdict_reason_counts[case["no_verdict_reason"]] += 1
            decline(case, "no_compile_verdict", no_verdict_reason=case["no_verdict_reason"],
                    pcre2test_message=case["message"])
            continue
        try:
            pattern = case["pattern"].decode("utf-8")
            raw_suffix = case["modifiers"].decode("utf-8")
        except UnicodeDecodeError:
            decline(case, "utf8_decode_failure")
            continue

        suffix_tokens = split_suffix_tokens(raw_suffix)
        normalized_tokens = [token.lower() for token in suffix_tokens]
        unsupported = sorted(set(normalized_tokens) & UNSUPPORTED_SUFFIX_TOKENS)
        if unsupported:
            unsupported_token_counts.update(unsupported)
            decline(case, "unsupported_suffix_token", unsupported_suffix_tokens=unsupported, raw_suffix=raw_suffix)
            continue

        expected_parse_counts[case["verdict"]] += 1
        option_counts.update(normalized_tokens)
        if case["later_stage"] is not None:
            later_stage_total += 1
        rows.append(build_case(upstream, relative_file, case, pattern, raw_suffix, suffix_tokens))

        if max_cases > 0 and len(rows) >= max_cases:
            break

    counts = {
        "pattern_specs_detected_input": len(cases),
        # the output's side of the same population: the patterns whose last line the expected output echoes
        "pattern_specs_detected_output": sum(1 for case in cases if case["no_verdict_reason"] != "not_echoed"),
        "cases_emitted": len(rows),
        "max_cases": max_cases,
        "expected_parse_counts": dict(sorted(expected_parse_counts.items())),
        "skip_reason_counts": dict(sorted(skip_reason_counts.items())),
        "no_compile_verdict_reason_counts": dict(sorted(no_verdict_reason_counts.items())),
        "unsupported_suffix_token_counts": dict(sorted(unsupported_token_counts.items())),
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
        ([b"/(?<n>a)(?<n>b)/"], [b"Failed: error 143 at offset 13: two named subpatterns have the same name (PCRE2_DUPNAMES not set)"], []),
    ]
    input_lines: List[bytes] = []
    output_lines: List[bytes] = [b"PCRE2 version self-test", b""]
    for case_lines, after_pattern, after_subjects in blocks:
        comments = all(line.startswith(b"#") for line in case_lines)
        subjects = [line for line in case_lines if line.startswith(b"    ")]
        pattern_lines = [line for line in case_lines if not line.startswith(b"    ")]
        input_lines += case_lines + ([] if comments else [b""])
        output_lines += pattern_lines + after_pattern + subjects + after_subjects + ([] if comments else [b""])
    rows, skips, counts = normalize(upstream, "selftest/input", b"\n".join(input_lines), b"\n".join(output_lines))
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

    check("fifteen lines begin a case; the command lines and the subjects after #pop are none of them",
          counts["pattern_specs_detected_input"] == 15)
    check("every case is echoed", counts["pattern_specs_detected_output"] == 15)
    check("cells and declined cases close over the cases",
          counts["cases_emitted"] + sum(counts["skip_reason_counts"].values()) == 15)
    check("a pattern with no failure compiles",
          expected("abc") == {"parse": "ok", "error_layer": None, "error_code": None, "error_offset": None,
                              "error_message": None, "later_stage": None})
    check("a quotation mark delimits a pattern, and its compile error is its own",
          expected("a(b") == {"parse": "fail", "error_layer": "compile", "error_code": 114, "error_offset": 3,
                              "error_message": "missing closing parenthesis", "later_stage": None})
    check("an apostrophe delimits a pattern and an escaped delimiter stays in it", expected("x\\'y").get("parse") == "ok")
    check("a pattern runs over two lines",
          by_pattern.get("a\nb", {}).get("source", {}).get("line_end") == by_pattern.get("a\nb", {}).get("source", {}).get("line_start", -9) + 1)
    check("a backslash after the closing delimiter joins the pattern",
          expected("abc\\").get("error_code") == 101 and by_pattern["abc\\"]["wrapper"]["trailing_backslash"] is True)
    replaced = [row for row in rows if row["compile"]["options"] == ["replace=[$9]"]]
    check("a substitution error leaves the pattern compiled, recorded as a later stage",
          len(replaced) == 1 and replaced[0]["expected"]["parse"] == "ok" and replaced[0]["expected"]["error_code"] is None
          and replaced[0]["expected"]["later_stage"] == {"code": -49, "in_replacement": True, "message": "unknown substring", "where": "after a subject"})
    check("a negative code after a subject is a later stage",
          expected("a+").get("parse") == "ok" and (expected("a+").get("later_stage") or {}).get("code") == -47)
    check("a line pcre2test refuses has no verdict and is declined",
          skipped.get("/x/bad_modifier", {}).get("reason") == "no_compile_verdict"
          and skipped["/x/bad_modifier"]["no_verdict_reason"] == "refused_by_pcre2test" and "x" not in by_pattern)
    check("a percent sign delimits a pattern that holds a slash", by_pattern.get("a/b", {}).get("wrapper", {}).get("delimiter") == "%")
    check("a grave accent delimits a pattern", by_pattern.get("ab", {}).get("wrapper", {}).get("delimiter") == "`")
    check("a brace is no delimiter: the line and its subject are one declined case",
          [skip["no_verdict_reason"] for skip in skips if skip["raw_line_preview"] == "{ab}"] == ["invalid_delimiter"])
    check("a subject after #pop begins no pattern", "not a pattern" not in by_pattern)
    check("a hex pattern is declined", skipped.get("/61 62/hex", {}).get("reason") == "unsupported_suffix_token")
    check("a pattern that is not UTF-8 is declined", any(skip["reason"] == "utf8_decode_failure" for skip in skips))
    check("an escaped slash does not close the pattern", "a\\/b" in by_pattern)
    check("the compile error of the last pattern is not given to the one before it",
          expected("a\\/b").get("parse") == "ok" and expected("(?<n>a)(?<n>b)").get("error_code") == 143)
    check("the summary counts the later stages", counts["compiled_with_later_stage_failure"] == 2)

    # controls: the same input against an output that lacks one echo, and an input whose pattern is never closed
    cut = [line for line in output_lines if line != b"`ab`"]
    _, cut_skips, cut_counts = normalize(upstream, "selftest/input", b"\n".join(input_lines), b"\n".join(cut))
    check("control: a pattern the output does not echo is declined as not echoed",
          cut_counts["pattern_specs_detected_output"] == 14
          and [skip["raw_line_preview"] for skip in cut_skips if skip.get("no_verdict_reason") == "not_echoed"] == ["`ab`"])
    _, open_skips, _ = normalize(upstream, "selftest/input", b"/never closed\n    x\n", b"/never closed\n    x\n")
    check("control: a pattern that is never closed is declined as unterminated",
          [skip.get("no_verdict_reason") for skip in open_skips] == ["unterminated"])
    _, digit_skips, _ = normalize(upstream, "selftest/input", b"abc\n\n", b"abc\n\n")
    check("control: a line that begins with a letter is no pattern",
          [skip.get("no_verdict_reason") for skip in digit_skips] == ["invalid_delimiter"])

    print(f"PCRE2-COMPILE-ORACLE-NORMALIZER-SELF-TEST: checks={passed + failed} passed={passed} failed={failed}")
    return 0 if failed == 0 else 1


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--output-jsonl", type=Path, default=DEFAULT_OUTPUT_JSONL)
    parser.add_argument("--summary-json", type=Path, default=DEFAULT_SUMMARY_JSON)
    parser.add_argument("--skip-jsonl", type=Path, default=DEFAULT_SKIP_JSONL)
    parser.add_argument("--max-cases", type=int, default=0)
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

    relative_file = input_path.relative_to(upstream_root).as_posix()
    rows, skips, counts = normalize(upstream, relative_file, input_path.read_bytes(), output_path.read_bytes(),
                                    args.max_cases)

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
                "skip_reason_counts": counts["skip_reason_counts"],
                "unsupported_suffix_token_counts": counts["unsupported_suffix_token_counts"],
            },
            ensure_ascii=False,
        )
    )


if __name__ == "__main__":
    main()
