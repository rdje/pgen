#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.194: what a `/…/` terminal means, and what an uncompilable one does.

Part 1, the uncompilable terminal (GRAMORPH's two grammars): for each, the interpreter's verdict line and exit code
(`--interpret-parse`, run), `--lint-grammar`'s exit code (run), and whether `--generate-parser` writes a parser (run;
the parser is not compiled).

Part 2, the dialect: one grammar per point and one control, read by the interpreter (`--interpret-parse`, run).
Each row prints the verdict it got beside the verdict the point predicts, and `ok` when they agree.

Part 3, matching across the terminal (GRAMORPH's follow-up of 2026-12-22): a pattern matches once at the position
and what follows it in the grammar never makes it match again; the idiom for a name that is not a reserved word.
Read with the interpreter, as part 2.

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


# Part 3: (tag, point, document body and further rules, input, predicted verdict)
NAME = r"name := !reserved /[A-Za-z_][A-Za-z_0-9]*/"
WORD = r"word_continue := /[A-Za-z_0-9]/"
ACROSS = [
    ("giveback", "a pattern gives back nothing: `\"a\"` after `/a+/` finds no `a` left", r'/a+/ "a"', "aaa", False),
    ("noretry", "what follows a pattern never makes it try another alternative: `!word_continue` fails after `else`, "
     "and `elseif` is read as a name", "name\n" + NAME + "\nreserved := /(?:else|elseif)/ !word_continue\n" + WORD,
     "elseif", True),
    ("noretry_ctl", "control: the longer alternative written first", "name\n" + NAME +
     "\nreserved := /(?:elseif|else)/ !word_continue\n" + WORD, "elseif", False),
    ("inside", "inside one pattern the engine does backtrack: with the boundary in the pattern, the order is free",
     "name\n" + NAME + "\nreserved := /(?:else|elseif)(?-u:\\b)/", "elseif", False),
    ("idiom_word", "the idiom refuses a reserved word", "name\n" + NAME + "\nreserved := /(?:else|elseif)(?-u:\\b)/",
     "else", False),
    ("idiom_longer", "the idiom accepts a name that begins with a reserved word", "name\n" + NAME +
     "\nreserved := /(?:else|elseif)(?-u:\\b)/", "elsex", True),
    ("idiom_list", "the idiom between names separated by layout: the second name is a reserved word", "name+\n" + NAME +
     "\nreserved := /(?:else|elseif)(?-u:\\b)/", "x else", False),
    ("idiom_list_ctl", "control: the same list without a reserved word", "name+\n" + NAME +
     "\nreserved := /(?:else|elseif)(?-u:\\b)/", "x elsex", True),
    ("choice", "a grammar choice of literals reads the longest, so its order is free too", "name\n" + NAME +
     "\nreserved := (\"else\" | \"elseif\") !word_continue\n" + WORD, "elseif", False),
    ("layout", "a lookahead after a terminal skips layout first: `!word_continue` sees the `x` past the blank, so "
     "`else` is read as a name", "name+\n" + NAME + "\nreserved := (\"else\" | \"elseif\") !word_continue\n" + WORD,
     "else x", True),
    ("glued", "with `@glued: true` on `word_continue`, the lookahead reads the byte right after `else`: refused",
     "name+\n" + NAME + "\nreserved := (\"else\" | \"elseif\") !word_continue\n@glued: true\n" + WORD, "else x", False),
    ("glued_ctl", "control: the glued form accepts a name that begins with a reserved word",
     "name+\n" + NAME + "\nreserved := (\"else\" | \"elseif\") !word_continue\n@glued: true\n" + WORD, "elsex x", True),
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
    print("part 3: matching across the terminal (interpreter)")
    bad3 = 0
    for tag, point, body, text, want in ACROSS:
        _, g, i = cell("x_" + tag, body, text)
        rc, out = run([g, "--interpret-entry-rule", "document", "--interpret-parse", i])
        got = verdict(out)
        ok = got == want
        bad3 += not ok
        print(f"  {'ok ' if ok else 'BAD'} {tag}: on {text!r}: accepted={got} (predicted {want}; exit {rc}) — {point}")
    print(f"rows disagreeing: {bad3} of {len(ACROSS)}")
    sys.exit(1 if bad or bad3 else 0)


if __name__ == "__main__":
    main()
