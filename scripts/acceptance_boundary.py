#!/usr/bin/env python3
"""acceptance_boundary.py - the boundary that a parser's contract publishes is the one its parser has (DONE-BAR.5d).

A consumer asks two things of a parser: what does it accept, and where is that wrong. The contract answers under `## Acceptance Boundary`, with a table of
texts and verdicts, and this script puts every text of the table to the built parser:

    | Text | `profile_a` | `profile_b` | Why |
    | --- | --- | --- | --- |
    | `[1]`, `{}` | accepted | accepted | |
    | `42` | accepted | refused | clause 2 |

  - the columns between `Text` and `Why` are the profiles that the grammar declares, all of them; a grammar without profiles has one column, `Verdict`;
  - a Text cell holds one text or more, each in a code span; `\\|` writes a vertical bar;
  - every column has an accepted text and a refused one, so a parser that always gives one answer cannot pass;
  - a paragraph that begins `**Known deviations**` names every open entry of the bug ledger whose class is ACCEPTS-INVALID or REFUSES-VALID, or says `none`.

  acceptance_boundary.py check FAMILY --contract FILE --grammar FILE.ebnf --ledger FILE --probe PARSEABILITY_PROBE
  acceptance_boundary.py --self-test

It names no grammar. The last line reads `ACCEPTANCE-BOUNDARY: OK|WRONG family=... texts=... verdicts=... wrong=...`.
Exit 0: held. Exit 1: not. Exit 2: something could not be read, a missing section among it.
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEADING = "## Acceptance Boundary"
SPAN = re.compile(r"(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)")
VERDICTS = {"accepted": True, "refused": False}
CLASSES = re.compile(r"\b(?:ACCEPTS-INVALID|REFUSES-VALID|REJECTS-VALID)\b")
CLOSED = {"Released", "Rejected"}


class Refusal(Exception):
    """Something this script has to read is not there, or not in the form it needs: exit 2."""


def cells(line):
    return [cell.strip() for cell in re.split(r"(?<!\\)\|", line.strip())[1:-1]]


def spans(cell):
    """The texts of a cell: its code spans, the table's `\\|` read back, CommonMark's one blank on either side taken off."""
    out = []
    for _, text in SPAN.findall(cell):
        text = text.replace("\\|", "|")
        out.append(text[1:-1] if text[:1] == text[-1:] == " " and text.strip() else text)
    return out


def section(document):
    if document.count("\n" + HEADING + "\n") != 1:
        raise Refusal(f"the contract has {document.count(chr(10) + HEADING + chr(10))} sections `{HEADING}`, one is needed")
    return document.split("\n" + HEADING + "\n", 1)[1].split("\n## ", 1)[0]


def rows(body):
    """(text, {column: accepted}) for each text of each table whose header begins with `Text` and ends with `Why`; and the columns."""
    found, columns, header = [], None, None
    for number, line in enumerate(body.split("\n"), 1):
        if not line.startswith("|"):
            header = None
            continue
        row = cells(line)
        if header is None:
            header = row if len(row) >= 3 and row[0] == "Text" and row[-1] == "Why" else []
            if header:
                named = [spans(cell)[0] if spans(cell) else cell for cell in header[1:-1]]
                if columns not in (None, named):
                    raise Refusal(f"two tables with different columns: {columns} and {named}")
                columns = named
            continue
        if not header or re.fullmatch(r"[|:\- ]+", line):
            continue
        texts = spans(row[0])
        if len(row) != len(header) or not texts or any(cell not in VERDICTS for cell in row[1:-1]):
            raise Refusal(f"line {number} of the section is no row of the table: {line[:120]}")
        found += [(text, {column: VERDICTS[cell] for column, cell in zip(columns, row[1:-1])}) for text in texts]
    if not found:
        raise Refusal("the section has no table `| Text | ... | Why |` with a row")
    return found, columns


def declared_profiles(grammar):
    """The default profile and those that any rule of the grammar names; none when it has no dialects."""
    names = {name for name in re.findall(r"^\s*@default_profile:\s*\W?(\w+)", grammar, re.M)}
    for listed in re.findall(r"^\s*@profiles:\s*\[([^\]]*)\]", grammar, re.M):
        names |= {name.strip().strip("\"'") for name in listed.split(",") if name.strip()}
    return sorted(names)


def open_deviations(ledger, family):
    """The ids of the family's open ledger entries about a verdict. The states are the ledger's own list."""
    states = re.findall(r"^- `([^`]+)`", ledger.split("## State Meanings", 1)[-1].split("\n## ", 1)[0], re.M) if "## State Meanings" in ledger else []
    if not states:
        raise Refusal("the ledger has no `## State Meanings` to read a row's state by")
    out = []
    for line in ledger.split("\n"):
        if not line.startswith("| `"):
            continue
        row = cells(line)
        if len(row) < 8 or (spans(row[1]) or [row[1].split("/")[0].strip()])[0] != family:
            continue
        state = next((cell.strip("`") for cell in row if cell.strip("`") in states), None)
        if state is None:
            raise Refusal(f"the ledger row {row[0]} has no state this script knows")
        if state not in CLOSED and CLASSES.search(line):
            out.append(row[0].strip("`"))
    return out


def judge(body, grammar, ledger, family, ask):
    """(the sentences of what is wrong, texts, verdicts). `ask(text, profile)` is the parser's answer."""
    table, columns = rows(body)
    profiles = declared_profiles(grammar) or ["Verdict"]
    wrong = []
    if sorted(columns) != profiles:
        wrong.append(f"the table's columns are {columns}, the grammar's profiles {profiles}")
        return wrong, len(table), 0
    asked = 0
    for text, expected in table:
        for column, accepted in expected.items():
            asked += 1
            if ask(text, None if column == "Verdict" else column) != accepted:
                wrong.append(f"{text!r} under {column}: the contract says {'accepted' if accepted else 'refused'}, the parser says the opposite")
    for column in columns:
        if len({expected[column] for _, expected in table}) != 2:
            wrong.append(f"the column {column} has one verdict alone, which any parser of one answer gives")
    paragraph = re.search(r"^\*\*Known deviations\*\*(.*?)(?:\n\n|\Z)", body, re.M | re.S)
    if not paragraph:
        wrong.append("no paragraph that begins `**Known deviations**`")
    else:
        missing = [entry for entry in open_deviations(ledger, family) if entry not in paragraph.group(1)]
        wrong += [f"the open ledger entry {entry} is not named under **Known deviations**" for entry in missing]
        if not missing and not re.search(r"\bnone\b", paragraph.group(1)) and not re.search(r"[A-Z]+-\d{4}", paragraph.group(1)):
            wrong.append("**Known deviations** names no entry and does not say `none`")
    return wrong, len(table), asked


def parser(probe, family, folder):
    def ask(text, profile):
        path = os.path.join(folder, "text")
        with open(path, "wb") as handle:
            handle.write(text.encode("utf-8"))
        done = subprocess.run([probe, "--parse", family, path] + (["--profile", profile] if profile else []), capture_output=True, timeout=120)
        if done.returncode not in (0, 1):
            raise Refusal(f"the probe ended with {done.returncode} on {text!r}: {done.stderr[-200:]!r}")
        return done.returncode == 0
    return ask


def read(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return handle.read()
    except OSError as error:
        raise Refusal(f"{path}: {error.strerror}")


def check(options):
    body = section(read(options.contract))
    with tempfile.TemporaryDirectory(dir=os.path.join(ROOT, "rust", "target")) as folder:
        wrong, texts, asked = judge(body, read(options.grammar), read(options.ledger), options.family, parser(options.probe, options.family, folder))
    for sentence in wrong:
        print(f"  {sentence}")
    print(f"ACCEPTANCE-BOUNDARY: {'WRONG' if wrong else 'OK'} family={options.family} texts={texts} verdicts={asked} wrong={len(wrong)}")
    return 1 if wrong else 0


def self_test():
    """A parser that accepts what begins with `a`, and under `wide` what begins with `b` too."""
    def ask(text, profile):
        return text[:1] == "a" or (profile == "wide" and text[:1] == "b")
    grammar = '@profiles: ["strict", "wide"]\n@profiles: ["wide"]\n'
    head = "| Text | `strict` | `wide` | Why |\n| --- | --- | --- | --- |\n"
    good = head + "| `a1`, `a\\|b` | accepted | accepted | |\n| `b` | refused | accepted | clause 2 |\n| `c` | refused | refused | |\n\n**Known deviations**: none.\n"
    meanings = "## State Meanings\n- `Confirmed`\n- `Released`\n## Rows\n"
    row = "| `F-0001` | `fam` / every profile | 1.0 | none | X | `2026` | `{}` | none | text | {} | fix | test |\n"
    def points(body=good, ledger="", grammar=grammar):
        return judge(body, grammar, meanings + ledger, "fam", ask)[0]
    def refuses(call):
        try:
            call()
        except Refusal:
            return True
        return False
    deviating = row.format("Confirmed", "ACCEPTS-INVALID")
    arms = [
        ("a true table holds", points() == []),
        ("a bar in a text is read back", rows(good)[0][1][0] == "a|b"),
        ("a wrong verdict is named", len(points(good.replace("| `c` | refused | refused |", "| `c` | refused | accepted |"))) == 2),
        ("a profile without a column", len(points(grammar=grammar + '@profiles: ["third"]\n')) == 1),
        ("a column with one verdict", len(points(head + "| `a` | accepted | accepted | |\n\n**Known deviations**: none.\n")) == 2),
        ("no word on deviations", len(points(good.replace("**Known deviations**: none.", ""))) == 1),
        ("an open deviation that is not named", len(points(ledger=deviating)) == 1),
        ("an open deviation that is named", points(good.replace("none.", "`F-0001`."), deviating) == []),
        ("a closed deviation asks for nothing", points(ledger=row.format("Released", "ACCEPTS-INVALID")) == []),
        ("an open entry about something else asks for nothing", points(ledger=row.format("Confirmed", "SLOW")) == []),
        ("another family's entry asks for nothing", points(ledger=deviating.replace("`fam`", "`other`")) == []),
        ("a section that says neither none nor an entry", len(points(good.replace("none.", "see the book."))) == 1),
        ("a section without a table is refused", refuses(lambda: rows("text\n"))),
        ("a row with another word is refused", refuses(lambda: rows(good.replace("clause 2", "x").replace("| `c` | refused", "| `c` | maybe")))),
        ("a ledger without its states is refused", refuses(lambda: open_deviations(deviating, "fam"))),
        ("the default profile is a profile", declared_profiles('@default_profile: "strict"\n@profiles: ["wide"]\n') == ["strict", "wide"]),
        ("a contract without the section is refused", refuses(lambda: section("\n## Other\n"))),
        ("the section ends at the next one", section("\n" + HEADING + "\nbody\n## Next\nmore") == "body"),
    ]
    failed = [label for label, held in arms if not held]
    for label in failed:
        print(f"self-test: FAILED: {label}")
    print(f"ACCEPTANCE-BOUNDARY-SELF-TEST: {'PASSED' if not failed else 'FAILED'} arms={len(arms)} failed={len(failed)}")
    return 1 if failed else 0


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    parse = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parse.add_argument("verb", choices=["check"])
    parse.add_argument("family")
    for name in ("--contract", "--grammar", "--ledger", "--probe"):
        parse.add_argument(name, required=True)
    try:
        return check(parse.parse_args())
    except Refusal as refusal:
        sys.stderr.write(f"ACCEPTANCE-BOUNDARY: REFUSED {refusal}\n")
        return 2


if __name__ == "__main__":
    sys.exit(main())
