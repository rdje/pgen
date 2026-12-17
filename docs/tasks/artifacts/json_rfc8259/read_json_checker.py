#!/usr/bin/env python3
"""read_json_checker.py PROBE [--no-profiles]: what a built parser says of the texts of json.org's JSON_checker.

The texts are not kept in this repository. CPython carries them in its own test suite (Lib/test/test_json: pass1 to pass3, fail1 to fail33,
and one text of simplejson's issue 3), and this script takes them from the Python that runs it, so it needs a Python installed with its tests.
Two of the checker's names do not say what the standards say, and CPython skips both for the same reason:
  fail1   a string alone: a text of RFC 8259 and ECMA-404, none of RFC 4627
  fail18  20 nested arrays: a text of every standard; 19 was the checker's own limit
PROBE is a parseability_probe. --no-profiles reads a parser that knows no JSON profile against RFC 8259 alone.
Exit 0: every text got its verdict. Exit 1: some did not. Exit 2: the reading itself failed."""
import ast, importlib.util, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(HERE))))


def fail(why):
    sys.stderr.write(f"JSON-CHECKER: {why}\n")
    sys.exit(2)


def literal(folder, name, wanted):
    """The constant of a test file, read as text: nothing of the test suite is imported or run."""
    path = os.path.join(folder, name)
    if not os.path.isfile(path):
        fail(f"this Python has no {name}: install one with its test suite")
    for node in ast.parse(open(path, encoding="utf-8").read()).body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", None) == wanted:
            return ast.literal_eval(node.value)
    fail(f"{name} has no {wanted}")


def texts():
    spec = importlib.util.find_spec("test")
    if spec is None or not spec.submodule_search_locations:
        fail("this Python has no test package")
    folder = os.path.join(list(spec.submodule_search_locations)[0], "test_json")
    out = [(f"pass{i}", literal(folder, f"test_pass{i}.py", "JSON"), "accept", "accept") for i in (1, 2, 3)]
    documents = literal(folder, "test_fail.py", "JSONDOCS")
    if len(documents) != 34:
        fail(f"test_fail.py holds {len(documents)} documents, 34 expected: read the new ones before counting them")
    for i, document in enumerate(documents, 1):
        name = f"fail{i}" if i <= 33 else "simplejson_issue_3"
        out.append((name, document, "accept" if i in (1, 18) else "refuse", "accept" if i == 18 else "refuse"))
    return out


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = {a for a in sys.argv[1:] if a.startswith("--")}
    if len(arguments) != 1 or not options <= {"--no-profiles"}:
        sys.stderr.write(__doc__ + "\n")
        return 2
    bank = texts()
    readings = [(None, 2, "rfc_8259")] if options else [("rfc_8259", 2, "rfc_8259"), ("rfc_4627", 3, "rfc_4627")]
    wrong_in_all = 0
    scratch = os.path.join(ROOT, "rust/target/json_conformance")
    os.makedirs(scratch, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        path = os.path.join(folder, "text.json")
        for profile, column, standard in readings:
            wrong = []
            for text in bank:
                with open(path, "wb") as handle:
                    handle.write(text[1].encode("utf-8"))
                command = [arguments[0], "--parse", "json", path] + (["--profile", profile] if profile else [])
                code = subprocess.run(command, capture_output=True, timeout=120).returncode
                if code not in (0, 1):
                    fail(f"{command} ended with {code}")
                if ("accept" if code == 0 else "refuse") != text[column]:
                    wrong.append(text[0])
            print(f"JSON-CHECKER: standard={standard} profile={profile or 'none'} texts={len(bank)} right={len(bank) - len(wrong)} wrong={' '.join(wrong) or 'none'}")
            wrong_in_all += len(wrong)
    return 1 if wrong_in_all else 0


if __name__ == "__main__":
    sys.exit(main())
