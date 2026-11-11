#!/usr/bin/env python3
"""docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py - does the svpp tree hold every byte of its file?

SV-CORPUS-GRAD.13c.2v.35 (svpp release 1.0.17, AST-dump schema 9; ledger SVPP-0032).

THE FINDING. Through release 1.0.16 the tree dropped the text at every position no annotation named: a directive's keyword
and the layout before it, its line end, the `endif line, separators recorded only as a kind, the punctuation of a formal
list. A census of comments (../svpp_dropped_text_census/) measured the comments; it cannot see a dropped parenthesis.

THE CHECK. An object's fields are sorted in the dump, so the dump alone does not say what order they were read in. The
grammar does: an annotation `-> {a: $2, b: $4, kind: "x"}` says `a` is position 2, `b` is position 4, and `kind` is a
label the grammar writes. This tool reads every annotation, keys each by its set of field names, and walks a tree in that
order, joining its strings. If the result is not the file's text, a byte is in no field, or a field is out of order.

The text compared is the text the parser reads (rust/src/source_text.rs): UTF-8, and a file that is not UTF-8 as
ISO 8859-1. Rebuilt and encoded the same way it is the file's bytes.

VERBS
  table      --grammar G                           the derived order table; two annotations with one key set and two orders: rc 1
  file       --grammar G --tree DUMP --source F    one tree against its source
  population --grammar G --profile P --list L (--probe PROBE | --interpreter AST_PIPELINE) [--jobs N] [--label X]
             every file of L: parse, dump, rebuild, compare. A refused file is counted, not compared.
  added      --old-probe A --new-probe B --profile P --list L [--jobs N]
             is each new tree the old tree plus ADDED fields, with the same verdict?
  --self-test                                      each rule above on throwaway data

EXIT 0 holds; 1 a difference, a changed shape, a moved verdict, a conflict; 2 refused (an input that is missing).
"""
import argparse
import concurrent.futures
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
WORK = ROOT / "rust" / "target" / "svpp_round_trip"
FAMILY = "systemverilog_preprocessor"
# Labels the grammar writes (a constant, or a child's constant projected as in `kind: $2.kind`): never source text.
LABELS = ("kind", "type", "operator")


def split_fields(body):
    """`a: $2, b: [$1, $2.text], k: "x,y"` -> [("a", "$2"), ("b", "[$1, $2.text]"), ("k", '"x,y"')]."""
    parts, depth, quoted, start = [], 0, False, 0
    for i, ch in enumerate(body):
        if ch == '"':
            quoted = not quoted
        elif not quoted and ch in "[{(":
            depth += 1
        elif not quoted and ch in "]})":
            depth -= 1
        elif not quoted and depth == 0 and ch == ",":
            parts.append(body[start:i])
            start = i + 1
    parts.append(body[start:])
    return [(name.strip(), value.strip()) for name, value in (part.split(":", 1) for part in parts if ":" in part)]


def annotations(grammar_text):
    """[(rule, {field: its first position, or None for a label or a constant})] for every object annotation."""
    out, rule = [], None
    for line in re.sub(r"(?m)^\s*#.*$", "", grammar_text).split("\n"):
        head = re.match(r"^([a-z_0-9]+)\s*:=", line)
        if head:
            rule = head.group(1)
        for ann in re.finditer(r"->\s*\{(.*)\}\s*$", line):
            fields = {}
            for name, value in split_fields(ann.group(1)):
                first = re.search(r"\$(\d+)", value)
                fields[name] = int(first.group(1)) if first and name not in LABELS else None
            if fields:
                out.append((rule, fields))
    return out


def order_table(grammar_text):
    """{key set: (fields in source order, the first rule seen)}, and the key sets two annotations order differently."""
    table, conflicts = {}, []
    for rule, fields in annotations(grammar_text):
        key = frozenset(fields)
        ordered = tuple(name for name, _ in sorted(((n, p) for n, p in fields.items() if p is not None), key=lambda x: x[1]))
        if key in table and table[key][0] != ordered:
            a, b = table[key][0], ordered
            longer, shorter = (a, b) if len(a) >= len(b) else (b, a)
            if [x for x in longer if x in shorter] == list(shorter):
                table[key] = (longer, table[key][1])     # one alternative writes a constant where the other has a position
                continue
            conflicts.append((sorted(key), table[key], (ordered, rule)))
        table.setdefault(key, (ordered, rule))
    return table, conflicts


def decoded(path):
    raw = open(path, "rb").read()
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return raw.decode("iso-8859-1")


def unparse(node, table, unknown):
    if isinstance(node, str):
        return node
    if isinstance(node, list):
        return "".join(unparse(x, table, unknown) for x in node)
    if isinstance(node, dict):
        key = frozenset(node)
        if key not in table:
            if key == frozenset(("items", "type")):     # the entry rule's object: its items, and the label the engine adds
                return unparse(node["items"], table, unknown)
            unknown.add(tuple(sorted(key)))
            return ""
        return "".join(unparse(node[name], table, unknown) for name in table[key][0])
    return ""


def tree_of(doc):
    return doc["content"]["Json"] if isinstance(doc, dict) and "content" in doc else doc


def first_difference(a, b):
    return next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))


def dump(args, tool, kind, path, profile, grammar=None):
    """The tree of `path`, or None when the parser refuses it."""
    WORK.mkdir(parents=True, exist_ok=True)
    fd, out = tempfile.mkstemp(suffix=".json", dir=WORK)
    os.close(fd)
    try:
        if kind == "probe":
            run = subprocess.run([tool, "--parse-dump-ast", FAMILY, path, out, "--profile", profile],
                                 capture_output=True, text=True, errors="replace", timeout=args.timeout)
            accepted = "parse_full passed" in run.stdout + run.stderr
        else:
            run = subprocess.run([tool, grammar, "--interpret-parse", path, "--interpret-parse-ast-json", out, "--grammar-profile", profile],
                                 capture_output=True, text=True, errors="replace", timeout=args.timeout)
            accepted = "accepted=true" in run.stdout
        if not accepted or not os.path.getsize(out):
            return None
        return tree_of(json.load(open(out, encoding="utf-8")))
    finally:
        if os.path.exists(out):
            os.unlink(out)


def read_list(path):
    if not Path(path).is_file():
        print(f"SVPP-ROUND-TRIP: REFUSED - no list {path}", file=sys.stderr)
        raise SystemExit(2)
    return [line.strip() for line in open(path) if line.strip()]


def cmd_table(args):
    table, conflicts = order_table(open(args.grammar, encoding="utf-8").read())
    for key, (ordered, rule) in sorted(table.items(), key=lambda kv: (kv[1][1] or "", sorted(kv[0]))):
        print(f"{rule:32} {' '.join(ordered):64} labels and constants: {' '.join(sorted(set(key) - set(ordered))) or '-'}")
    for key, a, b in conflicts:
        print(f"CONFLICT {' '.join(key)}: {a[1]} reads {' '.join(a[0])}; {b[1]} reads {' '.join(b[0])}")
    print(f"SVPP-ROUND-TRIP-TABLE: key_sets={len(table)} conflicts={len(conflicts)}")
    return 1 if conflicts else 0


def cmd_file(args):
    table, conflicts = order_table(open(args.grammar, encoding="utf-8").read())
    if conflicts:
        print(f"SVPP-ROUND-TRIP: REFUSED - the grammar orders {len(conflicts)} key set(s) two ways; run `table`", file=sys.stderr)
        return 2
    source, unknown = decoded(args.source), set()
    rebuilt = unparse(tree_of(json.load(open(args.tree, encoding="utf-8"))), table, unknown)
    same = rebuilt == source and not unknown
    at = first_difference(rebuilt, source)
    print(f"SVPP-ROUND-TRIP: same={'true' if same else 'false'} source_chars={len(source)} rebuilt_chars={len(rebuilt)} unknown_objects={len(unknown)}"
          + ("" if same else f" first_difference={at} source={source[at:at + 40]!r} rebuilt={rebuilt[at:at + 40]!r}"))
    return 0 if same else 1


def cmd_population(args):
    table, conflicts = order_table(open(args.grammar, encoding="utf-8").read())
    if conflicts:
        print(f"SVPP-ROUND-TRIP: REFUSED - the grammar orders {len(conflicts)} key set(s) two ways; run `table`", file=sys.stderr)
        return 2
    tool, kind = (args.probe, "probe") if args.probe else (args.interpreter, "interpreter")
    if not tool or not Path(tool).is_file():
        print(f"SVPP-ROUND-TRIP: REFUSED - no parser to run ({tool})", file=sys.stderr)
        return 2
    files = read_list(args.list)

    def one(path):
        try:
            tree = dump(args, tool, kind, path, args.profile, args.grammar)
        except subprocess.TimeoutExpired:
            return path, "timeout", ""
        if tree is None:
            return path, "refused", ""
        source, unknown = decoded(path), set()
        rebuilt = unparse(tree, table, unknown)
        if rebuilt == source and not unknown:
            return path, "same", ""
        at = first_difference(rebuilt, source)
        return path, "differs", f"at={at} source={source[max(0, at - 20):at + 30]!r} rebuilt={rebuilt[max(0, at - 20):at + 30]!r} unknown={sorted(unknown)[:2]}"

    counts, shown = {}, 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        for path, verdict, detail in pool.map(one, files):
            counts[verdict] = counts.get(verdict, 0) + 1
            if verdict in ("differs", "timeout") and shown < 12:
                shown += 1
                print(f"  {verdict}: {path} {detail}"[:420])
    print(f"SVPP-ROUND-TRIP-POPULATION: label={args.label or '-'} profile={args.profile} files={len(files)} "
          + " ".join(f"{k}={counts.get(k, 0)}" for k in ("same", "differs", "refused", "timeout")))
    return 1 if counts.get("differs") or counts.get("timeout") or not files else 0


def project(new, old, added):
    """`new` cut down to the fields `old` has at the same place; the names cut away are collected."""
    if isinstance(new, dict) and isinstance(old, dict):
        added.update(k for k in new if k not in old)
        return {k: project(new[k], old[k], added) if k in new else "<MISSING>" for k in old}
    if isinstance(new, list) and isinstance(old, list) and len(new) == len(old):
        return [project(a, b, added) for a, b in zip(new, old)]
    return new


def cmd_added(args):
    for probe in (args.old_probe, args.new_probe):
        if not Path(probe).is_file():
            print(f"SVPP-ADDED-FIELDS-ONLY: REFUSED - no probe {probe}", file=sys.stderr)
            return 2
    files = read_list(args.list)

    def one(path):
        old = dump(args, args.old_probe, "probe", path, args.profile)
        new = dump(args, args.new_probe, "probe", path, args.profile)
        if (old is None) != (new is None):
            return path, "verdict_moved", set()
        if old is None:
            return path, "both_refuse", set()
        added = set()
        if project(new, old, added) != old:
            return path, "shape_changed", added
        return path, "added_only" if new != old else "identical", added

    counts, names, shown = {}, set(), 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        for path, verdict, added in pool.map(one, files):
            counts[verdict] = counts.get(verdict, 0) + 1
            names |= added
            if verdict in ("verdict_moved", "shape_changed") and shown < 8:
                shown += 1
                print(f"  {verdict}: {path}")
    print(f"SVPP-ADDED-FIELDS-ONLY: profile={args.profile} files={len(files)} "
          + " ".join(f"{k}={counts.get(k, 0)}" for k in ("identical", "added_only", "shape_changed", "verdict_moved", "both_refuse"))
          + " added_names=" + ",".join(sorted(names)))
    return 1 if counts.get("shape_changed") or counts.get("verdict_moved") or not files else 0


def self_test():
    passed = failed = 0

    def check(title, condition):
        nonlocal passed, failed
        passed, failed = (passed + 1, failed) if condition else (passed, failed + 1)
        print(f"  {'PASS' if condition else 'FAIL'}  {title}")

    grammar = '''
item := kw value tail newline? -> {value: $2, comment: $3, keyword: $1, end: $4}
pair := name eq value -> {kind: "pair", name: $1, value: $3, assign: $2}
wrap := item -> {kind: $1.kind, body: [$1, $2.text]}
alt  := a b c -> {name: $2, formals: $3, end: $1}
      | a b   -> {name: $2, formals: [], end: $1}
'''
    table, conflicts = order_table(grammar)
    check("an annotation's fields are ordered by their positions, not as written",
          table[frozenset(("value", "comment", "keyword", "end"))][0] == ("keyword", "value", "comment", "end"))
    check("a label is never source text, and a constant has no position",
          table[frozenset(("kind", "name", "value", "assign"))][0] == ("name", "assign", "value"))
    check("a projected label is a label; a list's first position orders its field", table[frozenset(("kind", "body"))][0] == ("body",))
    check("a constant in one alternative and a position in the other is one order", not conflicts
          and table[frozenset(("name", "formals", "end"))][0] == ("end", "name", "formals"))
    _, clash = order_table("a := x y -> {p: $1, q: $2}\nb := x y -> {p: $2, q: $1}\n")
    check("two annotations that order one key set two ways are a CONFLICT", len(clash) == 1)
    tree = {"items": [{"kind": "pair", "name": [[" "], "a"], "assign": [[], "="], "value": [["/*c*/"], "1"]}], "type": "file"}
    unknown = set()
    check("a tree rebuilds its text in source order, labels left out", unparse(tree, table, unknown) == " a=/*c*/1" and not unknown)
    dropped = {"items": [{"kind": "pair", "name": [[" "], "a"], "value": [["/*c*/"], "1"]}], "type": "file"}
    unknown = set()
    check("an object whose key set no annotation has is reported, and rebuilds nothing",
          unparse(dropped, table, unknown) == "" and unknown == {("kind", "name", "value")})
    check("a dropped byte is a difference at its place", first_difference(" a/*c*/1", " a=/*c*/1") == 2)
    WORK.mkdir(parents=True, exist_ok=True)
    probe_file = WORK / f"selftest.{os.getpid()}.txt"
    probe_file.write_bytes(b"// \xa9 2021\n")
    check("a file that is not UTF-8 is read as ISO 8859-1, as the parser reads it", decoded(probe_file) == "// © 2021\n")
    probe_file.write_bytes("// ©\n".encode("utf-8"))
    check("a UTF-8 file is read as UTF-8", decoded(probe_file) == "// ©\n")
    probe_file.unlink()
    added = set()
    old = {"a": [1, {"b": "x"}], "kind": "k"}
    new = {"a": [1, {"b": "x", "end": "\n"}], "kind": "k", "keyword": "kw"}
    check("a new tree that is the old one plus fields projects onto it, and the names are collected",
          project(new, old, added) == old and added == {"end", "keyword"})
    check("a changed value is not an added field", project({"a": [1, {"b": "y"}], "kind": "k"}, old, set()) != old)
    check("a list that grew is a changed shape", project({"a": [1, {"b": "x"}, 2], "kind": "k"}, old, set()) != old)
    check("a field that went away is a changed shape", project({"a": [1, {"b": "x"}]}, old, set()) != old)
    print(f"SVPP-ROUND-TRIP-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    if argv[:1] == ["--self-test"]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="verb", required=True)
    for name in ("table", "file", "population", "added"):
        p = sub.add_parser(name)
        p.add_argument("--timeout", type=int, default=900)
        p.add_argument("--jobs", type=int, default=4)
        if name != "added":
            p.add_argument("--grammar", required=True)
        if name == "file":
            p.add_argument("--tree", required=True)
            p.add_argument("--source", required=True)
        if name in ("population", "added"):
            p.add_argument("--profile", required=True)
            p.add_argument("--list", required=True)
        if name == "population":
            p.add_argument("--probe")
            p.add_argument("--interpreter")
            p.add_argument("--label", default="")
        if name == "added":
            p.add_argument("--old-probe", required=True)
            p.add_argument("--new-probe", required=True)
    args = ap.parse_args(argv)
    return {"table": cmd_table, "file": cmd_file, "population": cmd_population, "added": cmd_added}[args.verb](args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
