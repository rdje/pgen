#!/usr/bin/env python3
"""pcre2_tree_round_trip.py — is the tree of a pattern the pattern? PCRE2's compiled code answers.

REGEX-PCRE2-FIDELITY `ROUTED-IN-6`. The other comparisons with PCRE2 ask for a verdict. A tree can be wrong while the verdict is right:
until release 1.1.121 `\\Q.\\E+` was accepted, as it has to be, and returned the tree of `.+` (ledger REGEX-0183).

THE METHOD. The tree is written back as a pattern that leaves nothing to a reader: every literal as a code point, every quantifier as
`{m,n}`, a reference by its number or its name, no quote, no comment, no ignored white space. `pcre2test` compiles the text and the
pattern written from its tree, with its optimisations of the code switched off, and prints the compiled code and the group names. If the
tree says what the text says, the two listings are the same, but for the places of the callouts in the text.

THE TEXTS. `--kind inputs`: the patterns of PCRE2's thirty test inputs; `edited`, `short`, `narrow` and `paired`: those of pcre2_random_patterns.py,
the same seed, the same texts. A text the parser refuses has no tree and is not judged here.

THE ANSWER, one kind for each tree:
  same       one mode of one library compiles the text, and everywhere it does the two listings are the same;
  refused    no library compiles the text, so there is no code to compare: the verdict checks judge it;
  large      the compiled code is too large for the 8-bit library (error 120): not compared, because the 32-bit library would print gigabytes;
  kept       `relaxed` alone: `\\N{U+hex}` and `\\c_`, which that profile reads as releases before 1.1.113 did;
  differs    a FAULT: a library compiles the text, and other code for the tree;
  unwritten  a FAULT: a node this file does not know, but for the embedded code block `(?{...})`, which PCRE2 does not have.

What it cannot see: a difference that PCRE2 does not compile, as the spelling of a node's `kind`, the spans, or `(?<n>a)` beside `(?P<n>a)`.
No gate runs it: it needs an installed pcre2test. It writes under rust/target/ only, and pcre2test runs there.

  pcre2_tree_round_trip.py compare --probe parseability_probe --pcre2test 10.47 --wide 10.50 --kind inputs
  pcre2_tree_round_trip.py self-test
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import random
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parents[1] / "rust" / "target" / "pcre2_tree_round_trip"
MODIFIERS = "IB,no_auto_possess,no_start_optimize,hex"
KEPT_BY_RELAXED = re.compile(r"\\N\{[ \t]*U\+|\\c_")


# --- a tree, written as a pattern -------------------------------------------------------------------------------------------------

class Unwritten(Exception):
    """A node that the writer does not know."""


ANCHORS = {"start_of_line": "^", "end_of_line": "$", "start_of_input": "\\A", "end_of_input_or_before_last_newline": "\\Z", "end_of_input": "\\z",
           "word_boundary": "\\b", "non_word_boundary": "\\B", "match_start": "\\G", "keep_out": "\\K", "posix_word_start": "[[:<:]]",
           "posix_word_end": "[[:>:]]"}
QUOTES = {"double": '""', "single": "''", "backtick": "``", "caret": "^^", "percent": "%%", "hash": "##", "dollar": "$$", "brace": "{}"}
GROUPS = {"capturing_group": "", "noncapturing_group": "?:", "branch_reset_group": "?|", "atomic_group": "?>", "non_atomic_lookahead": "?*",
          "non_atomic_lookbehind": "?<*"}


def literal(c):
    if c == "\\E":          # a stray end of a quote inside a class: PCRE2 skips it
        return ""
    if not (isinstance(c, str) and len(c) == 1):
        raise Unwritten("character", c)
    return c if c.isascii() and c.isalnum() else "\\x{%x}" % ord(c)


def quoted(run):
    """The characters of a quote: an element is a character, or a pair of two, the backslash and the character after it."""
    return "".join(quoted(x) if isinstance(x, list) else "".join(map(literal, x)) for x in run)


def alternation(tree):
    first, rest = tree
    return "|".join([alternative(first)] + [alternative(body) for bar, body in rest if bar == "|" or unknown("bar", bar)])


def unknown(what, value):
    raise Unwritten(what, value)


def alternative(tree):
    return pieces(tree[0]) if tree else ""


def pieces(items):
    return "".join(atom(p["atom"]) + quantifier(p["quantifier"]) for p in items if p["type"] == "piece" or unknown("piece", p))


def quantifier(q):
    if q == []:
        return ""
    last = "" if q["max"] is None else q["max"]
    return "{%d,%s}" % (q["min"], last) + {"lazy": "?", "possessive": "+"}.get(q["greediness"] or "", "")


def escape(e):
    kind = e["kind"]
    if kind == "shorthand":
        return "\\" + e["char"] if e["char"].isascii() and e["char"].isalnum() else literal(e["char"])
    if kind in ("hex", "unicode"):      # `\u{7a}` under `relaxed`, which PCRE2 reads with an option from outside alone
        return "\\x{%s}" % (e["digits"] or "0")
    if kind == "property":
        return "\\%s{%s}" % ("P" if e["negated"] else "p", e["name"])
    forms = {"octal": "\\o{%s}", "codepoint": "\\N{U+%s}"}
    if kind in forms:
        return forms[kind] % e["digits"]
    if kind == "control":
        return "\\c" + e["char"]
    return "\\C" if kind == "single_byte" else unknown("escape", e)


def number(ref):
    return (ref["sign"] or "") + str(ref["value"])


def options(spec):
    if spec == []:
        return ""

    def letters(items):
        return "".join(x if isinstance(x, str) else x["char"] + x["restrict"] for x in items)

    seq = spec["seq"] or {"set": [], "unset": []}
    off = letters(seq["unset"])
    return ("^" if spec["reset"] else "") + letters(seq["set"]) + ("-" + off if off else "")


def captures(tree):
    """The list of groups behind `(*scs:` or of a call that returns its groups, the parentheses and commas with it."""
    if isinstance(tree, list):
        return "".join(map(captures, tree))
    if isinstance(tree, dict):
        return number(tree)
    return tree if tree in tuple("(),") else "<%s>" % tree


def callout(arg):
    if arg == []:
        return ""
    return str(arg) if isinstance(arg, int) else QUOTES[arg["quote"]][0] + arg["payload"] + QUOTES[arg["quote"]][1]


def called(target):
    if "subroutine" in target:
        return called(target["subroutine"]) + captures(target["captures"])
    if target["kind"] in ("named", "python_named"):
        return "&" + target["name"]
    return "R" if target["kind"] == "recursion" else number(target)


def condition(c):
    if isinstance(c, str):
        return "(<%s>)" % c
    kind = c.get("kind")
    if kind is None:
        return "(%s)" % number(c)
    if kind == "version":
        n = c["number"]
        return "(VERSION%s%s%s)" % (c["operator"], n["major"], "" if n["minor"] is None else ".%s" % n["minor"])
    if kind == "recursion":
        return "(R%s)" % ("" if c["group"] == [] else c["group"])
    if kind == "callout_assertion":
        return "(?C%s)%s" % (callout(c["callout"]["arg"]), condition(c["assertion"]))
    return {"define": "(DEFINE)", "recursion_named": "(R&%s)" % c.get("name")}.get(kind) or atom({**c, "type": "atom"})


def member(m):
    """One member of a class."""
    if isinstance(m, str):
        return literal(m)
    if isinstance(m, list):
        return "".join(map(member, m))
    kind = m["type"]
    if kind == "escape":
        return escape(m)
    if kind == "posix_class":
        return "[:%s%s:]" % ("^" if m["negated"] is True else "", m["name"])
    if kind == "class_quoted_literal":
        return quoted(m["body"])
    if kind == "class_quoted_range_atom":
        return literal(m["char"])
    return member(m["start"]) + "-" + member(m["end"]) if kind == "class_range" else unknown("class member", m)


def extended(tree):
    """The body of `(?[...])`, whose tree keeps the text of its characters."""
    return "".join(x if isinstance(x, str) else extended(x) if isinstance(x, list) else escape(x) if x.get("type") == "escape" else unknown("extended", x)
                   for x in tree)


def reference(a):
    kind, ref = a["kind"], a.get("ref")
    if kind == "numeric":
        return "\\g{%d}" % a["index"]
    if kind in ("named", "named_braced", "python_named"):
        return "\\k{%s}" % ref
    if kind == "numeric_backreference":
        return "\\g{%s}" % number(ref)
    return "\\g<%s>" % (ref if kind == "subroutine_named" else number(ref) if kind == "subroutine_numeric" else unknown("reference", a))


def atom(a):
    if isinstance(a, str):
        return "." if a == "." else literal(a)
    if isinstance(a, list) and len(a) == 2 and a[0] == "\\":      # two characters of a quote
        return quoted(a)
    if not isinstance(a, dict):
        unknown("atom", a)
    kind = a.get("kind")
    if a["type"] in ("anchor", "escape", "backreference"):
        return ANCHORS[kind] if a["type"] == "anchor" else escape(a) if a["type"] == "escape" else reference(a)
    if kind in GROUPS:
        return "(" + GROUPS[kind] + alternation(a["body"]) + ")"
    if kind in ("named_group", "python_named_group"):
        return "(?<%s>%s)" % (a["name"], alternation(a["body"]))
    if kind in ("lookahead", "lookbehind"):
        return "(?%s%s%s)" % ("<" if kind == "lookbehind" else "", "=" if a["positive"] else "!", alternation(a["body"]))
    if kind in ("alpha_lookaround", "script_run_group"):
        return "(*%s:%s)" % (a["name"], alternation(a["body"]))
    if kind == "scan_substring_group":
        return "(*scs:%s%s)" % (captures(a["captures"]), alternation(a["body"]))
    if kind == "quoted_literal":
        return quoted(a["body"])
    if kind == "inline_modifiers":
        return "(?%s)" % options(a["spec"])
    if kind == "scoped_inline_modifiers":
        return "(?%s:%s)" % (options(a["spec"]), alternation(a["body"]))
    if kind == "callout":
        return "(?C%s)" % callout(a["arg"])
    if kind == "directive_verb":
        verb = a["body"]
        if verb["kind"] == "mark_shorthand":
            return "(*MARK:%s)" % verb["payload"]
        return "(*%s%s)" % (verb["name"], "" if verb["payload"] == [] else verb["payload"]["separator"] + verb["payload"]["value"])
    if kind == "conditional":
        no = a["no_branch"]
        return "(?" + condition(a["condition"]) + pieces(a["yes_branch"]) + ("" if no == [] else "|" + pieces(no[1])) + ")"
    if kind == "subroutine_call":
        return "(?%s)" % called(a["target"])
    if kind == "char_class":
        return "[%s%s%s]" % ("^" if a["negated"] is True else "", "]" if a["initial_close"] is True else "", "".join(map(member, a["body"])))
    return "(?[" + extended(a["body"]) + "])" if kind == "extended_class" else unknown("atom", a)


def written(tree):
    """(the pattern, None), or (None, what could not be written)."""
    try:
        return alternation(tree), None
    except (Unwritten, KeyError, TypeError, ValueError, AttributeError) as why:
        return None, f"{type(why).__name__}: {why}"[:160]


# --- the two sides ----------------------------------------------------------------------------------------------------------------

def trees(probe, texts, profile, folder, jobs):
    """The tree of each text, None where the parser refuses it."""

    def one(given):
        k, text = given
        source, dump = folder / f"t{k}", folder / f"t{k}.json"
        source.write_bytes(text.encode("utf-8"))
        run = subprocess.run([probe, "--parse-dump-ast", "regex", str(source), str(dump), "--profile", profile], capture_output=True)
        source.unlink()
        if not dump.exists():
            if run.returncode < 0:
                raise SystemExit(f"error: the probe was stopped by signal {-run.returncode} on {text!r}")
            return None
        value = json.loads(dump.read_text(encoding="utf-8"))["content"]["Json"]["pattern"]
        dump.unlink()
        return value

    with ThreadPoolExecutor(jobs) as pool:
        return list(pool.map(one, enumerate(texts)))


def listing(line):
    """A line of pcre2test's listing without the place of a callout in the text."""
    line = re.sub(r"^(\s*Callout \d+) \d+ \d+$", r"\1", line)
    return re.sub(r"^(\s*CalloutStr .*) \d+ \d+ \d+$", r"\1", line)


def read_by_characters(text, mode):
    """Does this mode read each character of the text as one? Without UTF a library reads units: the 8-bit one bytes, the 16-bit one the
    two halves of a character above U+FFFF. The wide libraries are given the characters of a text, not its bytes (`utf8_input`)."""
    return "utf" in mode or mode == "-32" or all(c < ("\U00010000" if mode == "-16" else "\x80") for c in text)


BLOCK = 500
# Error 120: the compiled code is larger than the library's link size can address. The 32-bit library has no such limit, and prints 7 GB for
# `((?2){0,1999}((?i)%)){0,44965}`. Such a text is counted and not compared.
TOO_LARGE = False


def compiled(tool, texts, mode, folder):
    """The listing of each text's compiled code, None where it does not compile, TOO_LARGE where it fails for its size alone. pcre2test gives up a run on some errors; it is
    started again behind the text that stopped it, with a block of texts and not with all that are left: some kinds stop it often."""
    words = mode.split()
    found = []
    while len(found) < len(texts):
        modifiers = MODIFIERS + (",utf" if "utf" in words else ",utf8_input" if words else "")
        asked = ["/%s/%s\n\n" % (" ".join("%02x" % b for b in t.encode("utf-8")), modifiers) for t in texts[len(found):len(found) + BLOCK]]
        (folder / "in").write_text("".join(asked))
        run = subprocess.run([tool, "-q", *(w for w in words if w.startswith("-")), "in"], cwd=folder, capture_output=True, timeout=3600)
        part = []
        for line in run.stdout.decode("utf-8", "replace").split("\n"):
            if line.startswith("/") and line.endswith(modifiers):
                part.append([])
            elif part and line.strip():
                part[-1].append(listing(line))
        if not part or (len(part) < len(asked) and b"run abandoned" not in run.stdout):
            raise SystemExit(f"error: {tool} {mode}: {len(asked)} texts written, {len(part)} read back")
        found += part
    return [next((TOO_LARGE if line.startswith("Failed: error 120 ") else None for line in lines if line.startswith("Failed: error ")), "\n".join(lines)) for lines in found]


# --- the judgement ----------------------------------------------------------------------------------------------------------------

def judge(text, back, pairs, profile):
    """(kind, is it a fault). `pairs`: the two listings in each mode asked."""
    if back is None:
        return ("code", False) if "(?{" in text else ("unwritten", True)
    asked = [(a, b) for a, b in pairs if a is not None and a is not TOO_LARGE]
    if not asked:
        return ("large" if any(a is TOO_LARGE for a, _ in pairs) else "refused"), False
    if all(a == b for a, b in asked):
        return "same", False
    return ("kept", False) if profile == "relaxed" and KEPT_BY_RELAXED.search(text) else ("differs", True)


def verb_compare(given):
    spec = importlib.util.spec_from_file_location("pcre2_random_patterns", HERE / "pcre2_random_patterns.py")
    source = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(source)
    sys.setrecursionlimit(20000)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    tool, wide, probe = (str(Path(shutil.which(t) or t).resolve()) for t in (given.pcre2test, given.wide, given.probe))
    if given.kind in ("short", "narrow", "paired"):
        texts = source.made(given.kind, given.count, random.Random(given.seed))
    else:
        thirty = source.module("pcre2_thirty_inputs")
        seeds = {p.decode("utf-8") for _, _, p, _ in thirty.cells(thirty.testdata()[1]) if source._readable(p)}
        texts = sorted(seeds) if given.kind == "inputs" else source.edited(seeds, given.count, random.Random(given.seed))
    with tempfile.TemporaryDirectory(dir=SCRATCH) as name:
        folder = Path(name)
        rows = [(t, *written(tree)) for t, tree in zip(texts, trees(probe, texts, given.profile, folder, given.jobs)) if tree is not None]
        pairs = {k: [] for k, (_, back, _) in enumerate(rows) if back is not None}
        for program, mode in ((tool, ""), (tool, "utf"), (wide, "-16"), (wide, "-16 utf"), (wide, "-32"), (wide, "-32 utf")):
            ask = [k for k in pairs if read_by_characters(rows[k][0], mode) and (program == tool or not any(a is not None for a, _ in pairs[k]))]
            if ask:
                one, two = (compiled(program, [rows[k][i] for k in ask], mode, folder) for i in (0, 1))
                for k, a, b in zip(ask, one, two):
                    pairs[k].append((a, b))
    counts, faults = Counter(), []
    for k, (text, back, why) in enumerate(rows):
        kind, fault = judge(text, back, pairs.get(k, []), given.profile)
        counts[kind] += 1
        if fault:
            faults.append((kind, text, back or why))
    for kind, text, back in sorted(faults, key=lambda f: len(f[1]))[:given.show]:
        print(f"  {kind:9} {ascii(text)[:100]}  its tree says  {ascii(back)[:120]}")
    verdict = "FAIL" if faults or not counts["same"] else "OK"
    seed = "" if given.kind == "inputs" else f" seed={given.seed}"
    print(f"REGEX-TREE-ROUND-TRIP: {verdict} kind={given.kind}{seed} profile={given.profile} texts={len(texts)} trees={len(rows)} same={counts['same']} "
          f"refused={counts['refused']} kept={counts['kept']} code={counts['code']} large={counts['large']} faults={len(faults)}")
    return 1 if verdict == "FAIL" else 0


def self_test():
    bad, arms = [], 0

    def arm(name, got, want):
        nonlocal arms
        arms += 1
        if got != want:
            bad.append(f"{name}: {got!r}, wanted {want!r}")

    def tree(*atoms):
        return [[[{"type": "piece", "atom": a, "quantifier": q} for a, q in atoms]], []]

    plus = {"type": "quantifier", "min": 1, "max": None, "greediness": []}
    dot = {"type": "escape", "kind": "shorthand", "char": "."}
    arm("a letter and a dot", written(tree(("a", []), (".", plus))), ("a.{1,}", None))
    arm("a full stop", written(tree((dot, plus))), ("\\x{2e}{1,}", None))
    arm("a lazy and a possessive quantifier", written(tree(("a", {**plus, "max": 3, "greediness": "lazy"}), ("b", {**plus, "greediness": "possessive"}))),
        ("a{1,3}?b{1,}+", None))
    arm("an empty alternative between two", written([tree(("a", []))[0], [["|", []], ["|", tree(("b", []))[0]]]]), ("a||b", None))
    arm("a quote with a backslash pair", written(tree(({"type": "atom", "kind": "quoted_literal", "body": ["(", ["\\", "b"]]}, []))), ("\\x{28}\\x{5c}b", None))
    arm("a class", written(tree(({"type": "atom", "kind": "char_class", "negated": True, "initial_close": True, "body": [
        {"type": "class_range", "start": "a", "end": {"type": "escape", "kind": "hex", "digits": "7a"}}, "-", "\\E", {"type": "posix_class", "name": "alpha", "negated": []}]}, []))),
        ("[^]a-\\x{7a}\\x{2d}[:alpha:]]", None))
    arm("a reference and an octal escape", written(tree(({"type": "backreference", "kind": "numeric", "index": 1}, []), ({"type": "escape", "kind": "octal", "digits": "12"}, []))),
        ("\\g{1}\\o{12}", None))
    arm("options", written(tree(({"type": "atom", "kind": "inline_modifiers", "spec": {"reset": True, "seq": {"set": ["i", "x"], "unset": []}}}, []))), ("(?^ix)", None))
    arm("a condition", written(tree(({"type": "atom", "kind": "conditional", "condition": "R", "yes_branch": tree(("a", []))[0][0], "no_branch": []}, []))), ("(?(<R>)a)", None))
    arm("an unknown node", written(tree(({"type": "atom", "kind": "new"}, [])))[0], None)
    arm("a broken node", written(tree(({"type": "atom", "kind": "capturing_group"}, [])))[0], None)
    arm("the place of a numbered callout", listing("        Callout 3 14 1"), "        Callout 3")
    arm("the place of a callout with a string", listing('        CalloutStr "x 1 2" 5 8 1'), '        CalloutStr "x 1 2"')
    arm("what each mode reads by characters", [[read_by_characters(t, m) for m in ("", "utf", "-16", "-16 utf", "-32")] for t in ("a", "\u0150", "\U00010a10")],
        [[True] * 5, [False, True, True, True, True], [False, True, False, True, True]])
    arm("another line", listing("        a{2,3} 4"), "        a{2,3} 4")
    arm("the same code", judge("a", "a", [("A", "A"), ("B", "B")], "pcre2"), ("same", False))
    arm("one mode compiles the text", judge("a", "a", [(None, None), ("B", "B")], "pcre2"), ("same", False))
    arm("another code in one mode", judge("a", "a", [("A", "A"), ("B", "C")], "pcre2"), ("differs", True))
    arm("the text compiles and its tree does not", judge("a", "a", [("A", None)], "pcre2"), ("differs", True))
    arm("no library compiles the text", judge("a", "a", [(None, "A")], "pcre2"), ("refused", False))
    arm("the text is too large for the 8-bit library", judge("a", "a", [(None, None), (TOO_LARGE, TOO_LARGE)], "pcre2"), ("large", False))
    arm("too large in one mode, and other code in the other", judge("a", "a", [(TOO_LARGE, TOO_LARGE), ("A", "B")], "pcre2"), ("differs", True))
    arm("the text compiles and its tree is too large", judge("a", "a", [("A", TOO_LARGE)], "pcre2"), ("differs", True))
    arm("a reading that relaxed keeps", judge("\\N{U+41}", "x", [("A", "B")], "relaxed"), ("kept", False))
    arm("the same under the default profile", judge("\\N{U+41}", "x", [("A", "B")], "pcre2"), ("differs", True))
    arm("a code block", judge("a(?{1})", None, [], "pcre2"), ("code", False))
    arm("a node nobody wrote", judge("a", None, [], "pcre2"), ("unwritten", True))
    for line in bad:
        print(f"  {line}")
    print(f"REGEX-TREE-ROUND-TRIP-SELF-TEST: {'FAIL' if bad else 'OK'} arms={arms} failed={len(bad)}")
    return 1 if bad else 0


def main():
    sys.dont_write_bytecode = True
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    verbs = ap.add_subparsers(dest="verb", required=True)
    c = verbs.add_parser("compare")
    c.add_argument("--probe", required=True, help="a parseability_probe built from the parser to judge")
    c.add_argument("--pcre2test", required=True, help="the reference, an 8-bit pcre2test of the pinned release")
    c.add_argument("--wide", required=True, help="a pcre2test with the 16 and 32-bit libraries, of that release or a newer one")
    c.add_argument("--kind", choices=("inputs", "edited", "short", "narrow", "paired"), required=True)
    c.add_argument("--profile", choices=("pcre2", "relaxed"), default="pcre2")
    c.add_argument("--seed", type=int, default=1)
    c.add_argument("--count", type=int, default=20000)
    c.add_argument("--jobs", type=int, default=3)
    c.add_argument("--show", type=int, default=40, help="the faults to print, shortest first")
    verbs.add_parser("self-test")
    given = ap.parse_args()
    return self_test() if given.verb == "self-test" else verb_compare(given)


if __name__ == "__main__":
    sys.exit(main())
