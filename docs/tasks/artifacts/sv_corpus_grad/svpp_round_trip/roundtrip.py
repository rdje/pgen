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
             With --coverage-out FILE it also writes how many objects of each annotation SHAPE the rebuilt trees held.
  added      --old-probe A --new-probe B --profile P --list L [--jobs N]
             is each new tree the old tree plus ADDED fields, with the same verdict?
  coverage   --grammar G FILE...                   the FILEs of `population --coverage-out`, summed: an object annotation
             whose shape no rebuilt tree held is NEVER HELD, and rc 1. (SV-CORPUS-GRAD.13c.2v.40: `differs=0` over
             16,336 files said nothing of a shape none of them holds; two operators of a 1800-2023 condition were so.)
  --self-test                                      each rule above on throwaway data

A SHAPE is an object annotation's field names with the constants it writes (`kind: "binary", operator: "<->"`). Scalar
and array annotations (`-> $text`, `-> [$1, $2*]`) leave no object in the tree and are not counted.

EXIT 0 holds; 1 a difference, a changed shape, a moved verdict, a conflict, a shape never held; 2 refused (an input that is missing).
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


ELEMENT = re.compile(r"[&!]?([a-z_0-9]+)[?*+]?")
PROJECTION = re.compile(r"\$(\d+)\.([a-z_]+)")


def alternatives(grammar_text):
    """{rule: [(the alternative's elements as written, its object annotation's fields or None)]}, in grammar order.

    A rule is its head line and its `|` lines; a line that opens with `->` annotates the alternative above it."""
    rules, rule = {}, None
    for line in re.sub(r"(?m)^\s*#.*$", "", grammar_text).split("\n"):
        head = re.match(r"^([a-z_0-9]+)\s*:=(.*)$", line)
        if head:
            rule, text = head.group(1), head.group(2)
            rules[rule] = []
        elif rule and re.match(r"^\s+\|", line):
            text = line.split("|", 1)[1]
        elif rule and rules[rule] and line.strip().startswith("->"):
            ann = re.search(r"->\s*\{(.*)\}\s*$", line)
            if ann:
                rules[rule][-1] = (rules[rule][-1][0], split_fields(ann.group(1)))
            continue
        else:
            continue
        ann = re.search(r"->\s*\{(.*)\}\s*$", text)
        rules[rule].append(((text[:ann.start()] if ann else text).strip(), split_fields(ann.group(1)) if ann else None))
    return rules


def element(body, position):
    """The rule at `position` of an alternative written as plain rule references, or None when it is written otherwise."""
    tokens = body.split()
    if not tokens or not all(ELEMENT.fullmatch(tok) for tok in tokens) or not 1 <= position <= len(tokens):
        return None
    return ELEMENT.fullmatch(tokens[position - 1]).group(1)


def written_constants(rules, rule, field):
    """The string constants every alternative of `rule` writes for `field`; None unless every alternative writes one."""
    values = set()
    for _, fields in rules.get(rule, ()) or [("", None)]:
        value = dict(fields or ()).get(field, "")
        if not re.fullmatch(r'"[^"]*"', value):
            return None
        values.add(value[1:-1])
    return values


def shapes_of(grammar_text):
    """({shape: the rules that annotate it}, {shape: why it is never an object of a tree}, [projections it could not read]).

    A shape is (key set, the string constants written). A LABEL projected from a child (`kind: $2.kind`) is one shape per
    constant the child writes. A child read ONLY through projections never stands in a tree as an object: its own shapes
    are set aside, each with the parent that unpacks it."""
    rules = alternatives(grammar_text)
    read = sorted((rule, tuple(sorted(name for name, _ in fields))) for rule, alts in rules.items() for _, fields in alts if fields)
    if read != sorted((rule, tuple(sorted(fields))) for rule, fields in annotations(grammar_text)):
        print("SVPP-ROUND-TRIP: REFUSED - the rule reader and the annotation reader do not see the same annotations", file=sys.stderr)
        raise SystemExit(2)
    shapes, unresolved, unpacked_by, whole = {}, [], {}, set()
    for rule, alts in rules.items():
        for body, fields in alts:
            plain = all(ELEMENT.fullmatch(tok) for tok in body.split())
            names = [ELEMENT.fullmatch(tok).group(1) for tok in body.split()] if plain else re.findall(r"[a-z_0-9]+", body)
            if not fields or not plain:
                whole.update(names)                         # no object annotation here, or not readable: its elements may stand whole
                if not fields:
                    continue
            text = ", ".join(value for _, value in fields)
            for position, child in enumerate(names, 1) if plain else ():
                refs = re.findall(rf"\${position}(?!\d)(\.[a-z_]+)?", text)
                if refs and all(refs):
                    unpacked_by.setdefault(child, set()).add(rule)
                else:
                    whole.add(child)
            key = frozenset(name for name, _ in fields)
            expansions = [{name: value[1:-1] for name, value in fields if re.fullmatch(r'"[^"]*"', value)}]
            for name, value in fields:
                projected = PROJECTION.fullmatch(value)
                if not projected or name not in LABELS:
                    continue
                child = element(body, int(projected.group(1)))
                values = written_constants(rules, child, projected.group(2)) if child else None
                if values is None:
                    unresolved.append(f"{rule}.{name}")
                    continue
                expansions = [dict(e, **{name: v}) for e in expansions for v in sorted(values)]
            for constants in expansions:
                shapes.setdefault((key, tuple(sorted(constants.items()))), []).append(rule)
    aside = {}
    for shape, owners in list(shapes.items()):
        if all(owner in unpacked_by and owner not in whole for owner in owners):
            aside[shape] = "unpacked by " + ", ".join(sorted(set().union(*(unpacked_by[o] for o in owners))))
            del shapes[shape]
    return shapes, aside, unresolved


def shape_label(shape):
    key, constants = shape
    written = dict(constants)
    return "{" + ", ".join(f'{name}: "{written[name]}"' if name in written else name for name in sorted(key)) + "}"


def shapes_by_key(shapes):
    by_key = {}
    for key, constants in shapes:
        by_key.setdefault(key, []).append(constants)
    return by_key


def count_shapes(node, by_key, counts):
    """Every object of the tree, counted under the shape(s) of its key set that write the most of its constants."""
    if isinstance(node, list):
        for x in node:
            count_shapes(x, by_key, counts)
    elif isinstance(node, dict):
        key = frozenset(node)
        fits = [c for c in by_key.get(key, ()) if all(node.get(name) == value for name, value in c)]
        if fits:
            most = max(len(c) for c in fits)
            for constants in fits:
                if len(constants) == most:
                    counts[(key, constants)] = counts.get((key, constants), 0) + 1
        for value in node.values():
            count_shapes(value, by_key, counts)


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
    shapes, _, _ = shapes_of(open(args.grammar, encoding="utf-8").read())
    by_key = shapes_by_key(shapes)

    def one(path):
        try:
            tree = dump(args, tool, kind, path, args.profile, args.grammar)
        except subprocess.TimeoutExpired:
            return path, "timeout", "", {}
        if tree is None:
            return path, "refused", "", {}
        source, unknown = decoded(path), set()
        rebuilt = unparse(tree, table, unknown)
        if rebuilt == source and not unknown:
            held = {}
            if args.coverage_out:
                count_shapes(tree, by_key, held)
            return path, "same", "", held
        at = first_difference(rebuilt, source)
        return path, "differs", f"at={at} source={source[max(0, at - 20):at + 30]!r} rebuilt={rebuilt[max(0, at - 20):at + 30]!r} unknown={sorted(unknown)[:2]}", {}

    counts, shown, held = {}, 0, {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        for path, verdict, detail, file_held in pool.map(one, files):
            counts[verdict] = counts.get(verdict, 0) + 1
            for shape, n in file_held.items():
                held[shape] = held.get(shape, 0) + n
            if verdict in ("differs", "timeout") and shown < 12:
                shown += 1
                print(f"  {verdict}: {path} {detail}"[:420])
    coverage = ""
    if args.coverage_out:
        with open(args.coverage_out, "w", encoding="utf-8") as handle:
            json.dump({"label": args.label, "profile": args.profile, "rebuilt": counts.get("same", 0),
                       "held": {shape_label(shape): n for shape, n in sorted(held.items(), key=lambda kv: shape_label(kv[0]))}},
                      handle, indent=1, sort_keys=True)
            handle.write("\n")
        coverage = f" shapes_held={len(held)} of {len(shapes)}"
    print(f"SVPP-ROUND-TRIP-POPULATION: label={args.label or '-'} profile={args.profile} files={len(files)} "
          + " ".join(f"{k}={counts.get(k, 0)}" for k in ("same", "differs", "refused", "timeout")) + coverage)
    return 1 if counts.get("differs") or counts.get("timeout") or not files else 0


def cmd_coverage(args):
    shapes, aside, unresolved = shapes_of(open(args.grammar, encoding="utf-8").read())
    if unresolved:
        print(f"SVPP-ROUND-TRIP-COVERAGE: REFUSED - {len(unresolved)} projected label(s) whose child's constants this tool "
              f"cannot read: {', '.join(unresolved)}", file=sys.stderr)
        return 2
    labels = {shape_label(shape): rules for shape, rules in shapes.items()}
    total, rebuilt, strangers = {}, 0, set()
    for path in args.files:
        if not Path(path).is_file():
            print(f"SVPP-ROUND-TRIP-COVERAGE: REFUSED - no coverage file {path}", file=sys.stderr)
            return 2
        doc = json.load(open(path, encoding="utf-8"))
        rebuilt += doc.get("rebuilt", 0)
        for label, n in doc.get("held", {}).items():
            if label not in labels:
                strangers.add(label)
            total[label] = total.get(label, 0) + n
    if strangers:
        print(f"SVPP-ROUND-TRIP-COVERAGE: REFUSED - {len(strangers)} counted shape(s) are not this grammar's "
              f"(a coverage file of another grammar?): {sorted(strangers)[:2]}", file=sys.stderr)
        return 2
    never = sorted(label for label in labels if not total.get(label))
    for label in never:
        print(f"  NEVER HELD  {label}  ({', '.join(sorted(set(labels[label])))})")
    if args.show:
        for label in sorted(labels, key=lambda l: (total.get(l, 0), l)):
            print(f"  {total.get(label, 0):>9}  {label}  ({', '.join(sorted(set(labels[label])))})")
        for shape, why in sorted(aside.items(), key=lambda kv: shape_label(kv[0])):
            print(f"  set aside  {shape_label(shape)}  ({why})")
    print(f"SVPP-ROUND-TRIP-COVERAGE: shapes={len(labels)} held={len(labels) - len(never)} never={len(never)} "
          f"set_aside={len(aside)} populations={len(args.files)} rebuilt_trees={rebuilt}")
    return 1 if never or not args.files else 0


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
    ops = '''
cond := a op_and cond -> {kind: "binary", operator: "&&", left: $1, right: $3, operator_token: $2}
      | a op_iff cond -> {kind: "binary", operator: "<->", left: $1, right: $3, operator_token: $2}
      | a -> $1
wrap := cond -> {kind: $1.kind, body: $1}
name := word -> {kind: "identifier", name: $1}
list := name more* -> [$1, $2*]
'''
    shapes, aside, unresolved = shapes_of(ops)
    check("a shape is an object annotation's names with the constants it writes; a scalar and an array are none",
          sorted(shape_label(s) for s in shapes) == ['{body, kind}', '{kind: "binary", left, operator: "&&", operator_token, right}',
                                                     '{kind: "binary", left, operator: "<->", operator_token, right}',
                                                     '{kind: "identifier", name}'])
    check("a label projected from a child that does not write a constant in every alternative is reported, not guessed",
          unresolved == ["wrap.kind"] and not aside)
    unpack = '''
item := &ahead part -> {kind: $2.kind, body: $2.body}
      | line -> {kind: "line", body: $1}
part := one -> {kind: "one", body: $1}
      | two -> {kind: "two", body: $1}
frag := layout piece -> {kind: $2.kind, body: [$1, $2.text]}
piece := /a/ -> {kind: "a", text: $1}
       | /b/ -> {kind: "b", text: $1}
keep := piece -> {whole: $1}
'''
    got, set_aside, cannot = shapes_of(unpack.replace("keep := piece -> {whole: $1}\n", ""))
    check("a projected label is one shape per constant its child writes",
          not cannot and {'{body, kind: "one"}', '{body, kind: "two"}', '{body, kind: "a"}', '{body, kind: "b"}', '{body, kind: "line"}'}
          == {shape_label(s) for s in got})
    check("a child read only through projections is never an object of a tree: its shapes are set aside, with the parent",
          {shape_label(s): why for s, why in set_aside.items()} == {'{kind: "a", text}': "unpacked by frag", '{kind: "b", text}': "unpacked by frag"})
    got, set_aside, _ = shapes_of(unpack)
    check("the same child also read whole somewhere stays in the count",
          not set_aside and '{kind: "a", text}' in {shape_label(s) for s in got})
    held = {}
    leaf = {"kind": "identifier", "name": "A"}
    count_shapes([{"kind": "binary", "operator": "&&", "left": leaf, "right": leaf, "operator_token": "&&"}], shapes_by_key(shapes), held)
    check("an object counts under the shape whose constants it carries, and its children are counted too",
          {shape_label(s): n for s, n in held.items()} == {'{kind: "binary", left, operator: "&&", operator_token, right}': 1,
                                                           '{kind: "identifier", name}': 2})
    check("two operators of one key set are two shapes: one held says nothing of the other",
          not any('"<->"' in shape_label(s) for s in held))
    held = {}
    count_shapes({"kind": "anything", "body": "x"}, shapes_by_key(shapes), held)
    check("a projected label fits whatever value the tree holds", [shape_label(s) for s in held] == ["{body, kind}"])
    WORK.mkdir(parents=True, exist_ok=True)
    g_file, c_file = WORK / f"selftest.{os.getpid()}.ebnf", WORK / f"selftest.{os.getpid()}.cov.json"
    g_file.write_text(ops.replace("wrap := cond -> {kind: $1.kind, body: $1}\n", ""), encoding="utf-8")
    and_only = {'{kind: "binary", left, operator: "&&", operator_token, right}': 3, '{kind: "identifier", name}': 6}
    c_file.write_text(json.dumps({"rebuilt": 2, "held": and_only}), encoding="utf-8")
    quiet = argparse.Namespace(grammar=str(g_file), files=[str(c_file)], show=False)
    with open(os.devnull, "w") as null:
        out, sys.stdout = sys.stdout, null
        try:
            rc_never = cmd_coverage(quiet)
            c_file.write_text(json.dumps({"rebuilt": 3, "held": {**and_only, '{kind: "binary", left, operator: "<->", operator_token, right}': 1}}), encoding="utf-8")
            rc_held = cmd_coverage(quiet)
            c_file.write_text(json.dumps({"rebuilt": 1, "held": {"{no, such}": 1}}), encoding="utf-8")
            err, sys.stderr = sys.stderr, null
            try:
                rc_stranger = cmd_coverage(quiet)
            finally:
                sys.stderr = err
            rc_none = cmd_coverage(argparse.Namespace(grammar=str(g_file), files=[], show=False))
            g_file.write_text(ops, encoding="utf-8")
            err, sys.stderr = sys.stderr, null
            try:
                rc_unread = cmd_coverage(quiet)
            finally:
                sys.stderr = err
        finally:
            sys.stdout = out
    check("a shape no rebuilt tree held is rc 1", rc_never == 1)
    check("every shape held is rc 0", rc_held == 0)
    check("a counted shape the grammar does not have is a refusal (rc 2), never a pass", rc_stranger == 2)
    check("no coverage file is rc 1: an empty proof holds nothing", rc_none == 1)
    check("a grammar with a projected label this tool cannot read is a refusal (rc 2)", rc_unread == 2)
    g_file.unlink()
    c_file.unlink()
    print(f"SVPP-ROUND-TRIP-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    if argv[:1] == ["--self-test"]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="verb", required=True)
    for name in ("table", "file", "population", "added", "coverage"):
        p = sub.add_parser(name)
        p.add_argument("--timeout", type=int, default=900)
        p.add_argument("--jobs", type=int, default=4)
        if name != "added":
            p.add_argument("--grammar", required=True)
        if name == "coverage":
            p.add_argument("files", nargs="*")
            p.add_argument("--show", action="store_true", help="every shape with its count, fewest first")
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
            p.add_argument("--coverage-out")
        if name == "added":
            p.add_argument("--old-probe", required=True)
            p.add_argument("--new-probe", required=True)
    args = ap.parse_args(argv)
    return {"table": cmd_table, "file": cmd_file, "population": cmd_population, "added": cmd_added,
            "coverage": cmd_coverage}[args.verb](args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
