#!/usr/bin/env python3
"""enumerate.py - every short string of delimiters as a macro usage's list and as a macro default, read by a model of the
preprocessing service's scanner and by a grammar. SV-CORPUS-GRAD.13c.2v.46.

The question: where do the preprocessor grammar and the service's scanner (`scan_macro_invocation_arg_list`,
rust/src/families/systemverilog/preprocessor.rs) close a list differently? Both implement 1800 §22.5.1's sentence on
matched pairs. No build: the release probe on disk, and the grammar interpreter on a grammar file.

WHAT IS COMPARED
  the model     the scanner's rule, written again here in twelve lines (`scan`). `model` holds it to the REAL service on
                fourteen shapes and N random strings, one probe run each; a difference there is this file's defect.
  the tree      the release probe's tree of `` `timescale `M(<string> `` (a list) and `` `define T(a = <string> `` (a default).
  a candidate   the same texts on the interpreter, on the grammar svpp 1.0.18 shipped with a patch applied.
The strings are every string up to a length over `( ) [ ] { } , a`. Under the 1800-2023 profiles a parameter usage's list
is one line, so one file holds every case. Under the older editions a list may cross lines, and a define that does not
close refuses its whole file, so those readings take one file per case.

  enumerate.py model [N]                        MODEL-CHECK: the model against the real service
  enumerate.py released                         the release probe's tree against the model (lists: four profiles; defaults: two)
  enumerate.py candidate PATCH                  the patched grammar on the interpreter against the model, the same readings
  enumerate.py all PATCH                        the three, in that order (about ten minutes, one core)

This is the measurement before any grammar byte. The standing check is owed as a test of the family, in process, against
the scanner itself.
EXIT 0 every reading ran (the lines say what they found); 2 a tool or a file is missing.
"""
import itertools
import json
import pathlib
import random
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[5]
W = ROOT / "rust/target/param_usage_one_line_fallback/enumerate"
PROBE = "rust/target/release/parseability_probe"
INTERPRETER = "rust/target/debug/ast_pipeline"
RELEASED_REV = "5a17149d5"
GRAMMAR = "grammars/systemverilog_preprocessor.ebnf"
ALPHABET = "()[]{},a"


def scan(text):
    """The scanner's rule on the text after a list's own `(`: (bytes the list takes, pieces a comma outside every pair
    splits it into), or None when the list never closes."""
    stack, pieces = [], 1
    for i, c in enumerate(text):
        if c in "([{":
            stack.append(c)
        elif c == ")":
            if not stack:
                return i + 1, pieces
            if stack[-1] == "(":
                stack.pop()
        elif c == "]" and stack and stack[-1] == "[":
            stack.pop()
        elif c == "}" and stack and stack[-1] == "{":
            stack.pop()
        elif c == "," and not stack:
            pieces += 1
    return None


def strings(maxlen):
    for n in range(1, maxlen + 1):
        for t in itertools.product(ALPHABET, repeat=n):
            yield "".join(t)


def run(command):
    return subprocess.run(command, capture_output=True, text=True, cwd=ROOT)


def service(w):
    """The real service on one list in a line of text: bytes of w the list takes, None, or a string naming another outcome."""
    f, out = W / "service.sv", W / "service.pp"
    f.write_text("`define M(a=,b=,c=,d=,e=,f=,g=,h=) <<a|b|c|d|e|f|g|h>>\nmodule m; wire q `M(" + w + " @@ ; endmodule\n")
    out.unlink(missing_ok=True)
    done = run([PROBE, "--parse", "systemverilog", str(f), "--preprocess", "--profile", "sv_2017", "--emit-preprocessed", str(out)])
    text = done.stdout + done.stderr
    if "without a complete argument list" in text:
        return None
    m = re.search(r"wire q <<.*?>>(.*) @@ ; endmodule", out.read_text(), re.S) if out.is_file() else None
    if "preprocess_failed" in text or not m:
        return "other"
    return len(w) - len(m.group(1))


def model_check(n):
    shapes = ["[)", "{)", "])", "})", "[)])", "[}])", "a[a,(])", "[(])", "{(})", "[{])", "{[}])", "(])", "({)})", "[(]))"]
    rng = random.Random(46)
    sample = shapes + ["".join(rng.choice(ALPHABET) for _ in range(rng.randint(1, 7))) + ")" * rng.randint(0, 2) for _ in range(n)]
    differ = other = 0
    for w in sample:
        real, model = service(w), scan(w)
        if real == "other":
            other += 1
        elif real != (None if model is None else model[0]):
            differ += 1
            print(f"   M({w}: the service takes {real}, the model {model}")
    print(f"MODEL-CHECK: strings={len(sample)} model_equals_service={len(sample) - differ - other} differ={differ} other={other}")


def flatten(value):
    if isinstance(value, str):
        return value
    if isinstance(value, list):
        return "".join(flatten(v) for v in value)
    if isinstance(value, dict):
        return "".join(flatten(v) for k, v in value.items() if k != "kind")
    return ""


def list_readings(reader, profile, maxlen):
    """For each string: the list's text as the tree holds it, [] when the usage has no list."""
    ws = list(strings(maxlen))
    f, out = W / "lists.sv", W / "lists.json"
    if profile.startswith("sv_2023"):
        f.write_text("".join("`timescale `M(" + w + "\n" for w in ws))
        out.unlink(missing_ok=True)
        run(reader(str(f), str(out), profile))
        items = json.loads(out.read_text())["content"]["Json"]["items"]
        got = [i["body"]["macro"]["arguments"] for i in items if i.get("kind") == "timescale" and "macro" in i.get("body", {})]
        assert len(got) == len(ws), f"{len(got)} usages read for {len(ws)} lines"
        return ws, got
    got = []
    for w in ws:
        f.write_text("`timescale `M(" + w + "\n")
        out.unlink(missing_ok=True)
        run(reader(str(f), str(out), profile))
        got.append(json.loads(out.read_text())["content"]["Json"]["items"][0]["body"]["macro"]["arguments"] if out.is_file() else "refused")
    return ws, got


def lists(label, reader, profile, maxlen):
    ws, got = list_readings(reader, profile, maxlen)
    grammar_only = scanner_only = elsewhere = 0
    first = []
    for w, arguments in zip(ws, got):
        model = scan(w)
        want = [] if model is None else "(" + w[: model[0]]
        if arguments == want:
            continue
        if want == []:
            grammar_only += 1
        elif arguments == []:
            scanner_only += 1
        else:
            elsewhere += 1
        if len(first) < 4:
            first.append(f"M({w}")
    differ = grammar_only + scanner_only + elsewhere
    print(f"ENUMERATED: {label} lists profile={profile} strings_up_to={maxlen} strings={len(ws)} agree={len(ws) - differ} differ={differ} "
          f"grammar_closes_scanner_does_not={grammar_only} scanner_closes_grammar_does_not={scanner_only} both_close_elsewhere={elsewhere}"
          + (f" first: {' '.join(first)}" if first else ""))


def defaults(label, reader, profile, maxlen):
    f, out = W / "default.sv", W / "default.json"
    n = skipped = grammar_only = scanner_only = elsewhere = 0
    first = []
    for w in strings(maxlen):
        model = scan(w)
        if model is not None and model[1] != 1:
            skipped += 1   # a comma outside every pair starts a second formal; its name is another question
            continue
        n += 1
        f.write_text("`define T(a = " + w + "\n")
        out.unlink(missing_ok=True)
        run(reader(str(f), str(out), profile))
        got = None
        if out.is_file():
            body = json.loads(out.read_text())["content"]["Json"]["items"][0]["body"]
            rest = flatten(body.get("body", "")) + flatten(body.get("end", ""))
            assert (w + "\n").endswith(rest), (w, rest)
            got = len(w) + 1 - len(rest)
        want = None if model is None else model[0]
        if got == want:
            continue
        if want is None:
            grammar_only += 1
        elif got is None:
            scanner_only += 1
        else:
            elsewhere += 1
        if len(first) < 4:
            first.append(f"T(a = {w}")
    differ = grammar_only + scanner_only + elsewhere
    print(f"ENUMERATED: {label} defaults profile={profile} strings_up_to={maxlen} strings={n} second_formal_skipped={skipped} agree={n - differ} differ={differ} "
          f"grammar_closes_scanner_does_not={grammar_only} scanner_closes_grammar_does_not={scanner_only} both_close_elsewhere={elsewhere}"
          + (f" first: {' | '.join(first)}" if first else ""))


def probe_reader(f, out, profile):
    return [PROBE, "--parse-dump-ast-pretty", "systemverilog_preprocessor", f, out, "--profile", profile, "--max-bytes", "2000000000"]


def released():
    for profile, maxlen in (("sv_2023", 5), ("sv_2023_tolerant", 5), ("sv_2017", 4), ("verilog_2005", 4)):
        lists("released", probe_reader, profile, maxlen)
    for profile in ("sv_2017", "sv_2023"):
        defaults("released", probe_reader, profile, 4)


def candidate(patch):
    grammar, patched = W / "released.ebnf", W / "candidate.ebnf"
    grammar.write_text(run(["git", "show", f"{RELEASED_REV}:{GRAMMAR}"]).stdout)
    done = run(["patch", "-s", "-o", str(patched), str(grammar), patch])
    if done.returncode != 0:
        print(f"ENUMERATE-REFUSED: {patch} does not apply to {RELEASED_REV}:{GRAMMAR}: {(done.stdout + done.stderr).strip()[:200]}", file=sys.stderr)
        sys.exit(2)
    reader = lambda f, out, profile: [INTERPRETER, str(patched), "--grammar-profile", profile, "--interpret-parse", f, "--interpret-parse-ast-json", out]
    label = f"candidate({pathlib.Path(patch).name})"
    for profile, maxlen in (("sv_2023", 5), ("sv_2023_tolerant", 4), ("sv_2017", 3), ("verilog_2005", 3)):
        lists(label, reader, profile, maxlen)
    for profile in ("sv_2017", "sv_2023"):
        defaults(label, reader, profile, 3)


def main(argv):
    if not argv or argv[0] not in ("model", "released", "candidate", "all"):
        print(__doc__)
        return 2
    if not (ROOT / PROBE).is_file() or not (ROOT / INTERPRETER).is_file():
        print(f"ENUMERATE-REFUSED: {PROBE} or {INTERPRETER} is missing", file=sys.stderr)
        return 2
    W.mkdir(parents=True, exist_ok=True)
    digest = run(["shasum", "-a", "256", PROBE]).stdout[:12]
    print(f"ENUMERATE: probe={PROBE} sha256={digest} grammar={RELEASED_REV}:{GRAMMAR} alphabet=`{ALPHABET}`")
    if argv[0] in ("model", "all"):
        model_check(int(argv[1]) if argv[0] == "model" and len(argv) > 1 else 120)
    if argv[0] in ("released", "all"):
        released()
    if argv[0] in ("candidate", "all"):
        candidate(argv[1])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
