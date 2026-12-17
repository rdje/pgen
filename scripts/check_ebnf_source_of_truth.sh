#!/usr/bin/env bash
# scripts/check_ebnf_source_of_truth.sh
#
# EBNF-SOURCE-OF-TRUTH.5: what a PGEN parser accepts is written in its EBNF, annotations included, and nowhere else.
#
# WHY. The sample generator, the interpreter and the certificate read the grammar and nothing else. A check written by hand in
# Rust that refuses a text after the parser accepted it is seen by none of them: the generator writes samples the parser then
# refuses, and a reader of the grammar is told the wrong language.
#
# WHAT IT REFUSES
#   (1) a module named `*_validation` under `rust/src` (a file, a `mod` line, or a `crate::…_validation::` path);
#   (2) a family hook that can judge a text: a field of `FamilyHooks` (`rust/src/families/mod.rs`) whose function takes the
#       text (`&str`, not a profile's `Option<&str>`) and can answer no (`Result`, `Option`, `bool`);
#   (3) a hook whose name is not in KNOWN_HOOKS below. A new hook is a new way for a family to act beside its grammar, so it is
#       named here by somebody who has read it.
#
# Until release 1.1.121 of the regex parser (2026-12-16) one such check existed and this gate allowed it by name: the PCRE2
# compile contract, 1,900 lines over the bytes of a pattern, called by a hook `post_parse`. Its rules are in
# `grammars/regex.ebnf` now; the module, the hook and the allowance are gone (EBNF-SOURCE-OF-TRUTH.3).
#
# HONEST LIMIT. It reads declarations. Code inside the parse template of `rust/src/parser_registry.rs` that turned an accepted
# parse into a refusal under another name would pass; `ENGINE-NEUTRALITY` reads that file for a family's name.
#
# Usage: check_ebnf_source_of_truth.sh [--self-test]. The controls run on every call (they take no time).
# Decision: docs/decisions/project_ebnf_is_single_source_of_truth.md; tree: docs/tasks/EBNF-SOURCE-OF-TRUTH.md.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
exec python3 - "$@" <<'PY'
import os, re, sys

KNOWN_HOOKS = {
    "stack_need": "how much stack a text may need; answers a size, so it cannot refuse",
    "pre_parse": "sets the parser up for a profile; never sees the text",
    "contract": "the version numbers a family publishes",
    "preprocessing": "the stage before the parser, with a grammar of its own",
}


def uncommented(text):
    return re.sub(r"//[^\n]*", "", text)


def module_findings(files):
    """files: path under rust/src -> text"""
    found = []
    for path, text in sorted(files.items()):
        if re.search(r"_validation(\.rs|/mod\.rs)$", path):
            found.append("%s: a module that judges a text outside its grammar" % path)
        for name in sorted(set(re.findall(r"(?:\bmod\s+|\bcrate::(?:\w+::)*)(\w+_validation)\b(?=\s*(?:;|\{|::))", uncommented(text)))):
            found.append("%s: names the module `%s`" % (path, name))
    return found


def hook_findings(text):
    body = re.search(r"pub struct FamilyHooks \{(.*?)\n\}", uncommented(text), re.S)
    if not body:
        return ["rust/src/families/mod.rs: `pub struct FamilyHooks` was not found, so nothing was checked"]
    found, seen = [], []
    for name, kind in re.findall(r"^\s*pub (\w+):\s*(.+?),\s*$", body[1], re.M):
        seen.append(name)
        if name not in KNOWN_HOOKS:
            found.append("FamilyHooks.%s: a hook this gate does not know; read it and name it in KNOWN_HOOKS" % name)
        call = re.match(r"fn\((.*)\)\s*(?:->\s*(.+))?$", kind)
        if not call:
            continue
        takes_text = "&str" in re.sub(r"Option<&str>", "", call[1])
        if takes_text and re.match(r"(Result|Option|bool)\b", call[2] or ""):
            found.append("FamilyHooks.%s: takes the text and can refuse it (`%s`)" % (name, kind))
    if not seen:
        found.append("rust/src/families/mod.rs: no field of `FamilyHooks` was read, so nothing was checked")
    return found


def self_test():
    good = "pub struct FamilyHooks {\n    pub stack_need: fn(&str) -> StackNeed,\n    pub pre_parse: fn(&mut dyn ParseTarget, Option<&str>) -> Result<(), String>,\n}\n"
    arms = [
        ("today's shape passes", hook_findings(good), 0),
        ("the hook that release 1.1.121 removed", hook_findings(good.replace("StackNeed,\n", "StackNeed,\n    pub post_parse: fn(&str, Option<&str>) -> Result<(), String>,\n")), 2),
        ("a known name that starts to judge", hook_findings(good.replace("-> StackNeed", "-> bool")), 1),
        ("no struct to read", hook_findings("pub struct Other {\n}\n"), 1),
        ("a struct without fields", hook_findings("pub struct FamilyHooks {\n}\n"), 1),
        ("the module that release 1.1.121 removed", module_findings({"regex_compile_validation.rs": ""}), 1),
        ("a call into such a module", module_findings({"parser_registry.rs": "crate::regex_compile_validation::validate(x)"}), 1),
        ("a declaration of one", module_findings({"lib.rs": "pub mod vhdl_validation;"}), 1),
        ("a comment, a field and a function are no module", module_findings({"a.rs": "// crate::x_validation::f\nlet target_validation = from_validation(y);"}), 0),
    ]
    bad = [(name, found) for name, found, wanted in arms if len(found) != wanted]
    for name, found in bad:
        print("ebnf-source-of-truth: SELF-TEST FAILED — %s: %s" % (name, found), file=sys.stderr)
    return len(arms), bad


arms, bad = self_test()
if bad:
    sys.exit(1)
if sys.argv[1:] == ["--self-test"]:
    print("ebnf-source-of-truth: self-test OK (%d arms)" % arms)
    sys.exit(0)
files = {}
for base, _, names in os.walk("rust/src"):
    for name in names:
        if name.endswith(".rs"):
            path = os.path.join(base, name)
            files[os.path.relpath(path, "rust/src")] = open(path, encoding="utf-8").read()
hooks = files.get(os.path.join("families", "mod.rs"))
found = module_findings(files) + (hook_findings(hooks) if hooks else ["rust/src/families/mod.rs is missing"])
if found:
    print("ebnf-source-of-truth: FAIL — a text can be refused outside its grammar:", file=sys.stderr)
    for line in found:
        print("    " + line, file=sys.stderr)
    print("  Write the rule in the EBNF, as an annotation if the notation alone cannot say it, so that the sample generator", file=sys.stderr)
    print("  and the interpreter read it too. See docs/tasks/EBNF-SOURCE-OF-TRUTH.md.", file=sys.stderr)
    sys.exit(1)
print("ebnf-source-of-truth: OK (%d source files, %d self-test arms)" % (len(files), arms))
PY
