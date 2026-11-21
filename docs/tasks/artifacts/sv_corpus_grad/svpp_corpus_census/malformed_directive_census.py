#!/usr/bin/env python3
"""SVPP-MALFORMED-DIRECTIVE-CENSUS: which directive words does the PARSER read inside a malformed directive of a conditional
group, over the bank's cases, under one profile?

WHY (SV-CORPUS-GRAD.13c.2v.44, 2026-11-12). `pp_group_item := pp_item | pp_malformed_directive` is declared ordered: inside a
conditional group a directive that does not meet its own rule is kept as text (1800-2017 and 1800-2023 §22.6, 1364-2005 §19.4:
a group the compiler ignores "shall still follow the ... lexical conventions"). The line's lexemes are `group_lexeme :=
text_lexeme | group_directive_word`, and `group_directive_word` has one alternative per directive keyword (fifteen).

No generated sample puts that reading before the parser. The random stress never picks the second alternative of an ordered
rule. The steered runs (the family quality gate, `target_drive.py`) count its branches completed, and their samples hold NO
malformed-directive item under any profile: the generator finishes those branches in helper probes that are not file-level
samples, and text written from a later alternative of an ordered rule is read by the parser through the earlier one wherever
that one matches. Measured the same day: the bank held three of the fifteen words. So the bank pins them, and this counts it.

  python3 malformed_directive_census.py --probe PROBE --profile P --list FILES.txt [--require-words N]
  python3 malformed_directive_census.py --self-test

Each file of the list is parsed under the profile and its tree dumped; a refused file is counted and skipped. A
malformed-directive item is an object `{kind: "malformed_directive", body}`; a directive word is counted when it stands
anywhere in an item's text. The fifteen words are read from the grammar's `group_directive_word` rule, never typed here.

Prints `SVPP-MALFORMED-DIRECTIVE-CENSUS: profile=P files=F parsed=A files_holding_one=H items=I directive_words_held=K of T
not_held=...`. EXIT 0; 1 when K is under `--require-words`; 2 refused (no file parsed, or the grammar's rule cannot be read).

What it is not: a census of the corpus, and not a proof that a line is malformed for the right reason (the bank's REJECT cases
hold the same lines at top level, where they must be refused).
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "..", ".."))
FAMILY = "systemverilog_preprocessor"

def directive_words(grammar_text):
    """The keyword each alternative of `group_directive_word` reads, and the one `group_define_line` opens with, from the
    grammar: `kw_x := ... /`word\\b/`. Since svpp 1.0.26 (SV-CORPUS-GRAD.13c.2v.68) a define in a group that the define's
    production does not derive is `group_define_line`, read to the end of its logical line, and `define` left
    `group_directive_word`; it is still a word a malformed directive holds, so it is still counted."""
    rule = re.search(r"(?m)^group_directive_word\s*:=((?:.*\n)(?:[ \t]+\|.*\n)*)", grammar_text)
    if not rule:
        return []
    names = re.findall(r"\bkw_[a-z_0-9]+", rule.group(1))
    define_line = re.search(r"(?m)^group_define_line\s*:=\s*(kw_[a-z_0-9]+)", grammar_text)
    if define_line and define_line.group(1) not in names:
        names = [define_line.group(1)] + names
    words = []
    for name in names:
        keyword = re.search(rf"(?m)^{name}\s*:=.*/`([A-Za-z_0-9]+)\\b/", grammar_text)
        if not keyword:
            return []
        words.append(keyword.group(1))
    return words

def text_of(node):
    if isinstance(node, str):
        return node
    if isinstance(node, list):
        return "".join(text_of(n) for n in node)
    if isinstance(node, dict):
        return "".join(text_of(v) for k, v in node.items() if k != "kind")
    return ""

def items_of(tree):
    found = []
    def walk(node):
        if isinstance(node, dict):
            if node.get("kind") == "malformed_directive":
                found.append(node)
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)
    walk(tree)
    return found

def count(trees, words):
    """(files holding an item, items, {word: items holding it}) over the parsed trees."""
    holders, items, held = 0, 0, {}
    for tree in trees:
        found = items_of(tree)
        holders += bool(found)
        items += len(found)
        for node in found:
            for word in set(re.findall(r"`([A-Za-z_0-9]+)", text_of(node.get("body")))):
                if word in words:
                    held[word] = held.get(word, 0) + 1
    return holders, items, held

def self_test() -> int:
    good = bad = 0
    def arm(title, ok):
        nonlocal good, bad
        good, bad = good + bool(ok), bad + (not ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {title}")
    grammar = ("group_directive_word := kw_define | kw_undef\n                      | kw_line_word\nnext_rule := kw_other\n"
               "[>! /\\w/]\nkw_define := inline_trivia /`define\\b/\nkw_undef := inline_trivia /`undef\\b/\n"
               "kw_line_word := inline_trivia /`line\\b/\nkw_other := inline_trivia /`other\\b/\n")
    arm("the words are the grammar's: every alternative of the rule, its continuation lines, and no rule after it",
        directive_words(grammar) == ["define", "undef", "line"])
    arm("the word a group's define line opens with is counted, first, beside the rule's (svpp 1.0.26)",
        directive_words(grammar.replace("group_directive_word := kw_define | kw_undef", "group_directive_word := kw_undef")
                        + "group_define_line := kw_define group_define_piece* group_define_end\n") == ["define", "undef", "line"])
    arm("a keyword rule that cannot be read gives no list, not a short one",
        directive_words(grammar.replace("kw_undef := inline_trivia /`undef\\b/\n", "")) == [])
    item = lambda *body: {"kind": "malformed_directive", "body": list(body)}
    words = ["define", "undef", "line"]
    arm("a word is counted anywhere in an item's text, once per item",
        count([{"items": [item("`define", " ", "`line `line")]}], words) == (1, 1, {"define": 1, "line": 1}))
    arm("a directive word outside a malformed item is not counted",
        count([{"items": [{"kind": "define", "keyword": "`undef"}, item("`define")]}], words) == (1, 1, {"define": 1}))
    arm("a longer word that starts like a directive word is not that word",
        count([{"items": [item("`definex `lines")]}], words) == (1, 1, {}))
    arm("items nest in groups, and files add up",
        count([{"groups": [{"items": [item("`undef")]}]}, {"items": [item("`undef"), item("`line")]}, {"items": []}], words)
        == (2, 3, {"undef": 2, "line": 1}))
    arm("an item's own `kind` label is not read as its text",
        count([{"items": [{"kind": "malformed_directive", "body": {"kind": "`define", "text": " x"}}]}], words) == (1, 1, {}))
    # The whole command with a stand-in probe that writes a tree per file, or refuses.
    base = tempfile.mkdtemp(prefix="malformed_census_selftest_", dir=os.path.join(ROOT, "rust", "target"))
    try:
        probe = os.path.join(base, "probe.py")
        with open(probe, "w") as handle:
            handle.write("#!/usr/bin/env python3\nimport json, sys\n_, _, _, src, out, _, _ = sys.argv\ntext = open(src).read()\n"
                         "if text.startswith('REFUSE'): sys.exit(1)\n"
                         "json.dump({'items': [{'kind': 'malformed_directive', 'body': l} for l in text.split('\\n') if l.startswith('`')]}, open(out, 'w'))\n")
        os.chmod(probe, 0o755)
        gpath = os.path.join(base, "g.ebnf")
        open(gpath, "w").write(grammar)
        def run(name, files, extra=()):
            paths = []
            for i, body in enumerate(files):
                paths.append(os.path.join(base, f"{name}_{i}.sv"))
                open(paths[-1], "w").write(body)
            listing = os.path.join(base, name + ".txt")
            open(listing, "w").write("\n".join(paths) + "\n")
            r = subprocess.run([sys.executable, os.path.abspath(__file__), "--probe", probe, "--profile", "p", "--list", listing,
                                "--grammar", gpath, *extra], capture_output=True, text=True)
            return r.returncode, r.stdout
        rc, out = run("all", ["`define\n`undef x\n", "REFUSE\n", "`line 1\ntext\n"], ("--require-words", "3"))
        arm("every word held: clean, a refused file counted and skipped",
            rc == 0 and " profile=p files=3 parsed=2 files_holding_one=2 items=3 directive_words_held=3 of 3 not_held=- " in out)
        rc, out = run("short", ["`define\n`undef x\n"], ("--require-words", "3"))
        arm("a word under the floor is a finding, and it is named", rc == 1 and "directive_words_held=2 of 3 not_held=line " in out)
        rc, out = run("unasked", ["`define\n"])
        arm("without a floor the count is reported and the run is clean", rc == 0 and "directive_words_held=1 of 3 " in out)
        rc, out = run("none", ["REFUSE\n"], ("--require-words", "0"))
        arm("no file parsed is a refusal, not a count of zero", rc == 2 and "SVPP-MALFORMED-DIRECTIVE-CENSUS:" not in out)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print(f"SVPP-MALFORMED-DIRECTIVE-CENSUS-SELF-TEST: pass={good} fail={bad}")
    return 1 if bad else 0

def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    ap = argparse.ArgumentParser()
    ap.add_argument("--probe", required=True)
    ap.add_argument("--profile", required=True)
    ap.add_argument("--list", required=True)
    ap.add_argument("--grammar", default="grammars/systemverilog_preprocessor.ebnf")
    ap.add_argument("--require-words", type=int)
    a = ap.parse_args()
    os.chdir(ROOT)
    words = directive_words(open(a.grammar, encoding="utf-8").read())
    if not words:
        print(f"malformed_directive_census: REFUSED - no `group_directive_word` rule with readable keywords in {a.grammar}", file=sys.stderr)
        return 2
    files = [line.strip() for line in open(a.list, encoding="utf-8") if line.strip()]
    trees = []
    work = tempfile.mkdtemp(prefix="malformed_census_", dir="rust/target")
    try:
        for index, path in enumerate(files):
            out = os.path.join(work, f"{index}.json")
            r = subprocess.run([a.probe, "--parse-dump-ast", FAMILY, path, out, "--profile", a.profile], capture_output=True, text=True)
            if r.returncode == 0 and os.path.isfile(out):
                trees.append(json.load(open(out, encoding="utf-8")))
    finally:
        shutil.rmtree(work, ignore_errors=True)
    if not trees:
        print(f"malformed_directive_census: REFUSED - none of the {len(files)} files parsed under {a.profile}", file=sys.stderr)
        return 2
    holders, items, held = count(trees, words)
    missing = [w for w in words if w not in held]
    print(f"SVPP-MALFORMED-DIRECTIVE-CENSUS: profile={a.profile} files={len(files)} parsed={len(trees)} files_holding_one={holders} "
          f"items={items} directive_words_held={len(words) - len(missing)} of {len(words)} not_held={','.join(missing) or '-'} ")
    return 1 if a.require_words is not None and len(words) - len(missing) < a.require_words else 0

if __name__ == "__main__":
    sys.exit(main())
