#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.194: what a `/…/` terminal means, and what an uncompilable one does.

Part 1, the uncompilable terminal (GRAMORPH's two grammars): for each, the interpreter's verdict line and exit code
(`--interpret-parse`, run), `--lint-grammar`'s exit code (run), and whether `--generate-parser` writes a parser (run;
the parser is not compiled).

Part 2, the dialect: one grammar per point and one control, read by the interpreter (`--interpret-parse`, run).
Each row prints the verdict it got beside the verdict the point predicts, and `ok` when they agree.

usage (from the repo root): python3 docs/tasks/artifacts/engine_universal_services/c194_regex_terminal_probe.py
Uses the debug ast_pipeline; writes only under rust/target/regex_dialect/ (ignored). Exits 1 if a row disagrees.
"""
import os, re, subprocess, sys

REPO = os.getcwd()
B = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")
OUT = os.path.join(REPO, "rust", "target", "regex_dialect")

UNCOMPILABLE = [
    ("lookahead", r"/(?!b)[a-z]/", "a"),
    ("backreference", r"/\[(=*)\[[a-z]*\]\1\]/", "[[a]]"),
]

# (tag, point, document body, input, predicted verdict)
DIALECT = [
    ("dollar_plain", "`$` without `m` holds only at the end of the input", r'/a$/ "b"', "a\nb", False),
    ("dollar_m", "control: `(?m)$` holds before a line break", r'/(?m)a$/ "b"', "a\nb", True),
    ("dollar_end", "control: `$` holds at the end of the input", r"/a$/", "a", True),
    ("alt_first", "the first alternative that matches wins, not the longest", r"/a|ab/", "ab", False),
    ("alt_order", "control: the longer alternative written first", r"/ab|a/", "ab", True),
    ("lazy", "a lazy quantifier stops at its shortest match", r"/a+?/", "aa", False),
    ("dot_plain", "`.` stops at a line break without `s`", r"/a.b/", "a\nb", False),
    ("dot_s", "control: `(?s).` crosses a line break", r"/(?s)a.b/", "a\nb", True),
    ("caret_mid", "`^` holds at the parse position, not only at the start of the input", r'"x" /^y/', "xy", True),
    ("wordb_mid", "`\\b` sees no text before the parse position", r'"x" /\by/', "xy", True),
    ("wordb_ctl", "control: `\\B` between two word characters is refused at the same place", r'"x" /\By/', "xy", False),
    ("digit_unicode", "`\\d` is Unicode: it matches ARABIC-INDIC DIGIT THREE (U+0663)", r"/\d/", "\u0663", True),
    ("digit_ascii", "control: `[0-9]` refuses U+0663", r"/[0-9]/", "\u0663", False),
    ("digit_nou", "control: `(?-u:\\d)` refuses U+0663", r"/(?-u:\d)/", "\u0663", False),
    ("word_unicode", "`\\w` is Unicode: it matches U+00E9", r"/\w/", "\u00e9", True),
]


def run(args, timeout=300):
    p = subprocess.run([B] + args, capture_output=True, text=True, timeout=timeout, errors="replace")
    return p.returncode, p.stdout + p.stderr


def cell(tag, body, text):
    d = os.path.join(OUT, tag)
    os.makedirs(d, exist_ok=True)
    g, i = os.path.join(d, "g.ebnf"), os.path.join(d, "in.txt")
    with open(g, "w", encoding="utf-8") as f:
        f.write("@entry: true\ndocument := " + body + "\n")
    with open(i, "w", encoding="utf-8") as f:
        f.write(text)
    return d, g, i


def verdict(out):
    m = re.search(r"^INTERPRET-PARSE: .*?accepted=(true|false)", out, re.M)
    return None if m is None else m.group(1) == "true"


def main():
    print(f"binary: rust/target/debug/ast_pipeline")
    print("part 1: uncompilable terminals")
    for tag, body, text in UNCOMPILABLE:
        d, g, i = cell("u_" + tag, body, text)
        rc, out = run([g, "--interpret-entry-rule", "document", "--interpret-parse", i])
        line = next((l for l in out.splitlines() if l.startswith("INTERPRET-PARSE:")), "(no verdict line)")
        why = re.search(r"error: ([^\\\"]+)", line)
        lrc, lout = run([g, "--lint-grammar"])
        rs = os.path.join(d, "p.rs")
        if os.path.exists(rs):
            os.remove(rs)
        grc, _ = run([g, "--generate-parser", "-o", rs], timeout=600)
        print(f"  {tag} {body} on {text!r}: interpret exit {rc}, accepted={verdict(out)}, "
              f"cause in the verdict line: {why.group(1).strip() if why else '-'}; "
              f"lint exit {lrc} ({'does NOT COMPILE' if 'does NOT COMPILE' in lout else 'no compile message'}); "
              f"generate exit {grc}, parser written: {os.path.exists(rs)}")
    print("part 2: dialect (interpreter)")
    bad = 0
    for tag, point, body, text, want in DIALECT:
        _, g, i = cell("d_" + tag, body, text)
        rc, out = run([g, "--interpret-entry-rule", "document", "--interpret-parse", i])
        got = verdict(out)
        ok = got == want
        bad += not ok
        print(f"  {'ok ' if ok else 'BAD'} {tag}: document := {body} on {text!r}: accepted={got} "
              f"(predicted {want}; exit {rc}) — {point}")
    print(f"rows disagreeing: {bad} of {len(DIALECT)}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
