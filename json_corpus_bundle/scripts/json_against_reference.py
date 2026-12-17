#!/usr/bin/env python3
"""json_against_reference.py — the json parser and a second JSON reader on texts that nobody wrote: the same verdict, the same value.

JSON-RFC8259. The banks of the gate hold what their authors thought of, and they ask for a verdict. This compares the tree as well.
The second reader is Python's `json` module, which reads RFC 8259 with one extension, the names NaN, Infinity and -Infinity; they are
switched off here. It keeps the spelling of a number, the order of the members and a repeated name, so the two values can be compared
without a rounding or a choice.

THE TEXTS, deterministic for a seed: `values`, texts built from the rules of the standard with any white space it allows; `edited`, those and
JSONTestSuite's, after one to three random edits of a character; `short`, one to eight pieces of the syntax side by side.

  json_against_reference.py compare --probe parseability_probe [--profile rfc_4627] --kind values|edited|short --seed 1 --count 20000
  json_against_reference.py self-test
"""
import argparse
import json
import random
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRATCH = ROOT / "rust" / "target" / "json_against_reference"
SUITE = ROOT / "json_corpus_bundle" / "third_party" / "upstream"
BLANKS = ("", "", "", "", " ", "\n", "\t", "\r\n", "  ")
CHARACTERS = ["a", "b", "0", " ", "/", "\x7f", "é", " ", "﻿", "\U0001f600", "'", "{", "]", ",", ":"]
ESCAPES = ['\\"', "\\\\", "\\/", "\\b", "\\f", "\\n", "\\r", "\\t", "\\u0041", "\\u00e9", "\\uD83D\\uDE00", "\\ud800", "\\uDFAA", "\\u0000", "\\uAbCd"]
PIECES = ["{", "}", "[", "]", ",", ":", '"', "\\", "/", " ", "\n", "\t", "\x0b", "\x0c", " ", "﻿", "0", "1", "-", "+", ".", "e", "E", "e+", "01", "-0", "1.5", "0.0e-0",
          "true", "false", "null", "True", "nul", "NaN", "Infinity", '"a"', '""', '"a":1', '"a":', "[]", "{}", "[1]", '{"a":1}', "\\u0041", '"\\u00e9"', '"\\x"', "'a'", "//", "/**/", "\x00", "a", "é"]


# --- the texts --------------------------------------------------------------------------------------------------------------------

def value(rng, depth):
    """A text of the rule `value`."""
    blank = lambda: rng.choice(BLANKS)
    kind = rng.choice("onnsssk" if depth <= 0 else "ooaannsssk")
    if kind == "n":
        whole = rng.choice(("0", str(rng.randrange(1, 10)), str(rng.randrange(1, 10 ** rng.randrange(1, 25)))))
        return rng.choice(("", "-")) + whole + rng.choice(("", "", "." + str(rng.randrange(1000)).zfill(rng.randrange(1, 5)))) + rng.choice(
            ("", "", rng.choice("eE") + rng.choice(("", "+", "-")) + str(rng.randrange(400)).zfill(rng.randrange(1, 4))))
    if kind == "s":
        return string(rng)
    if kind == "k":
        return rng.choice(("true", "false", "null"))
    n = 0 if depth <= 0 else rng.choice((0, 1, 1, 2, 3, 5))
    if kind == "a":
        return "[" + (blank() + ",".join(blank() + value(rng, depth - 1) + blank() for _ in range(n)) if n else blank()) + "]"
    return "{" + (",".join(blank() + string(rng) + blank() + ":" + blank() + value(rng, depth - 1) + blank() for _ in range(n)) if n else blank()) + "}"


def string(rng):
    return '"' + "".join(rng.choice(CHARACTERS) if rng.random() < .6 else rng.choice(ESCAPES) for _ in range(rng.choice((0, 1, 1, 2, 3, 6)))) + '"'


def edited(seeds, rng):
    t = list(rng.choice(seeds))
    for _ in range(rng.choice((1, 1, 2, 3))):
        i, kind = rng.randrange(len(t) + 1), rng.randrange(4)
        if kind == 0:
            t.insert(i, rng.choice(PIECES))
        elif t and kind == 1:
            del t[min(i, len(t) - 1)]
        elif t and kind == 2:
            t[min(i, len(t) - 1)] = rng.choice(PIECES)
        elif len(t) > 1:
            i = min(i, len(t) - 2)
            t[i], t[i + 1] = t[i + 1], t[i]
    return "".join(t)


def texts(kind, count, rng):
    seeds = []
    if kind == "edited":
        seeds = [value(rng, 3) for _ in range(300)]
        for path in sorted(SUITE.rglob("*.json")):
            try:
                text = path.read_bytes().decode("utf-8")
            except UnicodeDecodeError:
                continue
            if 0 < len(text) < 400:
                seeds.append(text)
    found, seen = [], set()
    while len(found) < count:
        if kind == "values":
            text = rng.choice(BLANKS) + value(rng, 4) + rng.choice(BLANKS)
        elif kind == "edited":
            text = edited(seeds, rng)
        else:
            text = "".join(rng.choice(PIECES) for _ in range(rng.randrange(1, 9)))
        if text and text not in seen:
            seen.add(text)
            found.append(text)
    return found


# --- the two values: ("o", pairs), ("a", values), ("n", spelling), ("s", text), True, False, None ---------------------------------

def refuse(name):
    raise ValueError(name)


def arrays(v):
    """Python's value, with a mark on an array as the hooks put one on an object and on a number."""
    if isinstance(v, list):
        return ("a", [arrays(x) for x in v])
    if isinstance(v, str):
        return ("s", v)
    return ("o", [(k, arrays(x)) for k, x in v[1]]) if isinstance(v, tuple) and v[0] == "o" else v


def reference(text, profile=None):
    """(accepted, value) by Python's reader."""
    try:
        v = arrays(json.loads(text, object_pairs_hook=lambda p: ("o", p), parse_int=lambda s: ("n", s), parse_float=lambda s: ("n", s), parse_constant=refuse))
    except ValueError:
        return False, None
    return (False, None) if profile == "rfc_4627" and not (isinstance(v, tuple) and v[0] in "oa") else (True, v)


def spelled(lexeme):
    """The text that a string's spelling stands for, written here from RFC 8259, section 7."""
    if len(lexeme) < 2 or lexeme[0] != '"' or lexeme[-1] != '"':
        raise ValueError(f"not a string with its quotation marks: {lexeme!r}")
    out, i, body = [], 0, lexeme[1:-1]
    while i < len(body):
        if body[i] != "\\":
            out.append(body[i])
            i += 1
        elif body[i + 1] == "u":
            out.append(chr(int(body[i + 2:i + 6], 16)))
            i += 6
        else:
            out.append({"b": "\b", "f": "\f", "n": "\n", "r": "\r", "t": "\t"}.get(body[i + 1], body[i + 1]))
            i += 2
    return "".join(out).encode("utf-16", "surrogatepass").decode("utf-16", "surrogatepass")


def of_tree(node):
    kind = node["type"]
    if kind == "object":
        return ("o", [(spelled(m["key"]), of_tree(m["value"])) for m in node["members"]])
    if kind == "array":
        return ("a", [of_tree(e) for e in node["elements"]])
    if kind == "string":
        return ("s", spelled(node["value"]))
    if kind == "number":
        return ("n", node["value"])
    if kind == "boolean" and isinstance(node["value"], bool):
        return node["value"]
    if kind == "null":
        return None
    raise ValueError(f"unknown node {node!r}")


# --- the comparison ---------------------------------------------------------------------------------------------------------------

def judge(tree, wanted):
    """`tree`: the parser's, None for a refusal. `wanted`: (accepted, value)."""
    if tree is None:
        return "refused_wrongly" if wanted[0] else "both_refuse"
    if not wanted[0]:
        return "accepted_wrongly"
    try:
        if tree["type"] != "json":
            return "other_value"
        return "same_value" if of_tree(tree["value"]) == wanted[1] else "other_value"
    except (KeyError, TypeError, ValueError, IndexError):
        return "other_value"


def verb_compare(given):
    probe = str(Path(shutil.which(given.probe) or given.probe).resolve())
    sample = texts(given.kind, given.count, random.Random(given.seed))
    SCRATCH.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=SCRATCH) as name:
        folder = Path(name)

        def one(item):
            k, text = item
            source, dump = folder / f"t{k}", folder / f"t{k}.json"
            source.write_bytes(text.encode("utf-8"))
            if given.interpret:
                command = [probe, given.interpret, "--interpret-parse", str(source), *(["--grammar-profile", given.profile] if given.profile else []), "--interpret-parse-ast-json", str(dump)]
            else:
                command = [probe, "--parse-dump-ast", "json", str(source), str(dump), *(["--profile", given.profile] if given.profile else [])]
            run = subprocess.run(command, capture_output=True)
            source.unlink()
            if run.returncode < 0:
                raise SystemExit(f"error: the probe was stopped by signal {-run.returncode} on {text!r}")
            if not dump.exists():
                return None
            tree = json.loads(dump.read_text(encoding="utf-8"))["content"]["Json"]
            dump.unlink()
            return tree

        with ThreadPoolExecutor(given.jobs) as pool:
            trees = list(pool.map(one, enumerate(sample)))
    counts, faults = Counter(), []
    for text, tree in zip(sample, trees):
        kind = judge(tree, reference(text, given.profile))
        counts[kind] += 1
        if kind not in ("same_value", "both_refuse"):
            faults.append((kind, text))
    for kind, text in sorted(faults, key=lambda f: len(f[1]))[:given.show]:
        print(f"  {kind:17} {ascii(text)[:180]}")
    verdict = "FAIL" if faults or not counts["same_value"] else "OK"
    print(f"JSON-AGAINST-REFERENCE: {verdict} kind={given.kind} seed={given.seed} profile={given.profile or 'default'} texts={len(sample)} same_value={counts['same_value']} "
          f"both_refuse={counts['both_refuse']} refused_wrongly={counts['refused_wrongly']} accepted_wrongly={counts['accepted_wrongly']} other_value={counts['other_value']}")
    return 1 if verdict == "FAIL" else 0


def self_test():
    bad, arms = [], 0

    def arm(name, got, want):
        nonlocal arms
        arms += 1
        if got != want:
            bad.append(f"{name}: {got!r}, wanted {want!r}")

    def doc(node):
        return {"type": "json", "value": node}

    one = {"type": "number", "value": "1e3"}
    pair = {"type": "pair", "key": '"a"', "value": one}
    arm("a number keeps its spelling", reference("1e3"), (True, ("n", "1e3")))
    arm("a repeated name and its order", reference('{"a":1,"a":2}'), (True, ("o", [("a", ("n", "1")), ("a", ("n", "2"))])))
    arm("an array in an object", reference('{"a":[null]}'), (True, ("o", [("a", ("a", [None]))])))
    arm("no name that JSON lacks", [reference(t)[0] for t in ("NaN", "Infinity", "-Infinity", "[NaN]")], [False] * 4)
    arm("RFC 4627 takes an object or an array", [reference(t, "rfc_4627")[0] for t in ("1", '"a"', "[]", "{}")], [False, False, True, True])
    arm("the escapes", spelled('"\\"\\\\\\/\\b\\f\\n\\r\\t\\u0041"'), '"\\/\b\f\n\r\tA')
    arm("a pair of surrogates", spelled('"\\uD83D\\uDE00"'), "\U0001f600")
    arm("a lone surrogate", spelled('"\\ud800"'), "\ud800")
    arm("the same value", judge(doc(one), reference("1e3")), "same_value")
    arm("another spelling", judge(doc({"type": "number", "value": "1000"}), reference("1e3")), "other_value")
    arm("the same object", judge(doc({"type": "object", "members": [pair]}), reference('{"a":1e3}')), "same_value")
    arm("a member lost", judge(doc({"type": "object", "members": []}), reference('{"a":1e3}')), "other_value")
    arm("a string without its marks", judge(doc({"type": "string", "value": "a"}), reference('"a"')), "other_value")
    arm("true for false", judge(doc({"type": "boolean", "value": True}), reference("false")), "other_value")
    arm("0 for false", judge(doc({"type": "boolean", "value": 0}), reference("false")), "other_value")
    arm("refused wrongly", judge(None, reference("1")), "refused_wrongly")
    arm("accepted wrongly", judge(doc(one), reference("01")), "accepted_wrongly")
    arm("both refuse", judge(None, reference("01")), "both_refuse")
    for kind in ("values", "short"):
        a, b = (texts(kind, 300, random.Random(5)) for _ in range(2))
        arm(f"the same seed, the same texts: {kind}", a == b and len(set(a)) == 300, True)
    arm("every text of the rules is JSON", all(reference(t)[0] for t in texts("values", 300, random.Random(6))), True)
    for line in bad:
        print(f"  {line}")
    print(f"JSON-AGAINST-REFERENCE-SELF-TEST: {'FAIL' if bad else 'OK'} arms={arms} failed={len(bad)}")
    return 1 if bad else 0


def main():
    sys.dont_write_bytecode = True
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    verbs = ap.add_subparsers(dest="verb", required=True)
    c = verbs.add_parser("compare")
    c.add_argument("--probe", required=True, help="a parseability_probe built from the parser to judge")
    c.add_argument("--interpret", metavar="GRAMMAR", help="--probe is an ast_pipeline, and it reads by this grammar")
    c.add_argument("--profile", choices=("rfc_8259", "rfc_4627"))
    c.add_argument("--kind", choices=("values", "edited", "short"), required=True)
    c.add_argument("--seed", type=int, default=1)
    c.add_argument("--count", type=int, default=20000)
    c.add_argument("--jobs", type=int, default=3)
    c.add_argument("--show", type=int, default=40, help="the faults to print, shortest first")
    verbs.add_parser("self-test")
    given = ap.parse_args()
    return self_test() if given.verb == "self-test" else verb_compare(given)


if __name__ == "__main__":
    sys.exit(main())
