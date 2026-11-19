#!/usr/bin/env python3
"""scripts/svpp_tree_switch_movers.py - the rows the reader switch may move, named before it runs.

SVPP-EXPANSION.9.3(d) part 3 (2026-11-07). The switch makes `Engine::Tree` the default reader of the SystemVerilog
pipeline. Its acceptance says the re-key moves "the adjudicated rows only, each pre-adjudicated with its clause". This is
that list, derived from the three tree readings and the tracked stage readings, and held to it by the same command.

Each mover joins to a recorded ruling by what the tree's refusal says, and to what the answer key expects of the row. A
mover no rule names is refused: the class is the ruling, so an unnamed row has none. The verdict columns are what is
compared. A refusal's citation may move between releases (1.0.14 moves them), so a rule reads the message's lead phrase.

A row both readers refuse moves no verdict, and can still move a table: the re-adjudication classes a refusal by its message
(`context`, a definition the derived context does not supply; `engine`, the file's own text). Where the stage stopped on a
name it could not expand and the tree stops on a directive line its grammar does not derive, that landing moves. Such a row
is named here with the two statuses equal (found by the switch's ceremony, which stopped on three of them, undeclared).

VERBS
  derive --tree-dir DIR [--stage-dir DIR]   write the table from DIR/lane_tree_<profile>.tsv; refuse a mover no rule names
  check  --tree-dir DIR [--stage-dir DIR]   re-derive, compare with the canonical table; a row or a class that moved is RED
                             --stage-dir: where the stage readings are (default: the characterization directory, which
                             holds them only until the switch's own ceremony re-derives the lanes under the tree)
  summary                    the canonical table by profile, by move and by class
  --self-test                each verb on throwaway files

EXIT 0 ok; 1 a check failed; 2 refused (no reading, or a mover no rule names).
"""
import collections
import os
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/tasks/artifacts/svpp_expansion/tree_switch_movers.tsv"
CHAR = "stimuli/sv/characterization"
PROFILES = {
    "sv_2017": ("pipeline_results.tsv", "adjudication_manifest.tsv"),
    "sv_2023": ("pipeline_results_sv2023.tsv", "adjudication_manifest_sv2023.tsv"),
    "sv_2023_tolerant": ("pipeline_results_sv2023_tolerant.tsv", "adjudication_manifest_sv2023.tsv"),
}
COLUMNS = ["profile", "suite", "relpath", "stage", "tree", "class", "key_expected", "key_adjudication", "ruling"]

# A row is named by its file first (the rulings about one file) and then by the tree's message, first match wins.
BY_FILE = {
    "ieee-1364-2005/test_19_03_01_2.v": ("ignored_group_lexed",
        "SVPP-EXPANSION.5(x): IEEE 1800 §22.6, IEEE 1364-2005 §19.4: an ignored group follows the lexical conventions; the standard's own illegal example"),
}
BY_MESSAGE = [
    (r"an unterminated block comment", "open_block_comment",
     "IEEE 1800 §5.4, IEEE 1364-2005 §3.3: left open to the end of the file. PGEN-SVPP-EXPANSION-0059"),
    (r"an unterminated triple-quoted", "open_triple_quoted",
     "IEEE 1800-2023 §5.9 Syntax 5-3: left open. PGEN-SVPP-EXPANSION-0063"),
    (r"an unterminated string literal", "open_string",
     "IEEE 1800 §5.9, IEEE 1364-2005 §3.6: a string stays on its line. PGEN-SVPP-EXPANSION-0059"),
    (r"expander=tree: the systemverilog_preprocessor grammar", "open_string_no_clause",
     "IEEE 1800-2017 §5.9: under sv_2017 a triple-quoted string is an open plain string. The refusal is right; its clause is SV-CORPUS-GRAD.13c.2v.27"),
    (r"invalid `begin_keywords.*not one this edition", "keywords_edition",
     "SVPP-EXPANSION.5(y): 1800-2017 Syntax 22-10 does not list 1800-2023. PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `begin_keywords", "keywords_unknown_specifier",
     "§22.14: a specifier no edition lists (VAMS-2.3, 1800+VAMS). PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `line.*carries none", "line_one_line_2023",
     "1800-2023 §22.2, §22.12: the arguments are not on the directive's line. PGEN-SVPP-EXPANSION-0063"),
    (r"invalid `line", "line_malformed", "§22.12 Syntax 22-9. PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `pragma.*carries none", "pragma_one_line_2023",
     "1800-2023 §22.2, §22.11: no pragma_name on the line. PGEN-SVPP-EXPANSION-0063"),
    (r"invalid `pragma", "pragma_no_name", "§22.11 Syntax 22-8: no pragma_name. PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `unconnected_drive.*carries none", "unconnected_one_line_2023",
     "1800-2023 §22.2, §22.9: no argument on the line. PGEN-SVPP-EXPANSION-0063"),
    (r"invalid `unconnected_drive", "unconnected_argument", "§22.9: an argument that is not pull0 or pull1. PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `default_nettype.*carries none", "default_nettype_one_line_2023",
     "1800-2023 §22.2, §22.8: no argument on the line; not admitted, PGEN-SV-CORPUS-GRAD-0474. PGEN-SVPP-EXPANSION-0067"),
    (r"invalid `default_nettype", "default_nettype_invalid", "§22.8: not a net type. PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `timescale.*carries none", "timescale_one_line_2023",
     "1800-2023 §22.2, §22.7: no argument on the line; not admitted, PGEN-SV-CORPUS-GRAD-0474. PGEN-SVPP-EXPANSION-0067"),
    (r"invalid `timescale", "timescale_invalid", "§22.7: not a time literal. PGEN-SVPP-EXPANSION-0059"),
    (r"invalid `define.*formal argument list continues", "define_formal_list_one_line_2023",
     "1800-2023 §22.2: the sixth tolerated spelling, admitted under sv_2023_tolerant alone since 1.0.10. PGEN-SV-CORPUS-GRAD-0474"),
    (r"invalid `define", "define_formal_list_one_line_2023",
     "1800-2023 §22.2: the sixth tolerated spelling, admitted under sv_2023_tolerant alone since 1.0.10. PGEN-SV-CORPUS-GRAD-0474"),
]


BOTH_REFUSE = "both_refuse"
BOTH_RULING = ("Refused under both readers, so no verdict moves. The stage stopped on a name it could not expand; the tree stops on a "
               "directive line its grammar does not derive, so the re-adjudication's landing of the refusal moves. SVPP-EXPANSION.9.3(d)")


class Refused(Exception):
    pass


def landing_of(path, message):
    """The re-adjudication's own reading of a refusal's message, imported so that this table and that one cannot disagree."""
    tools = str(ROOT / "stimuli" / "sv")
    if tools not in sys.path:
        sys.path.insert(0, tools)
    import pipeline_readjudication
    return pipeline_readjudication.landing_of("pp_fail", path, message)


def read_lane(path):
    if not Path(path).is_file():
        raise Refused(f"{path} does not exist")
    rows = {}
    for line in open(path, encoding="utf-8", errors="replace"):
        cells = line.rstrip("\n").split("\t")
        if len(cells) >= 3 and not cells[0].startswith("#"):
            rows[(cells[0], cells[2])] = cells
    return rows


def read_key(path):
    rows = {}
    for line in open(path, encoding="utf-8", errors="replace"):
        cells = line.rstrip("\n").split("\t")
        if len(cells) >= 5:
            rows[(cells[0], cells[1])] = cells
    return rows


def name_row(relpath, message):
    if relpath in BY_FILE:
        return BY_FILE[relpath]
    for pattern, name, ruling in BY_MESSAGE:
        if re.search(pattern, message):
            return name, ruling
    return None


def derive(root, tree_dir, stage_dir=None):
    table, unnamed = [], []
    for profile, (stage_name, key_name) in PROFILES.items():
        stage = read_lane((Path(stage_dir) if stage_dir else Path(root) / CHAR) / stage_name)
        tree = read_lane(Path(tree_dir) / f"lane_tree_{profile}.tsv")
        if set(stage) != set(tree):
            raise Refused(f"{profile}: the two readings hold different rows ({len(stage)} / {len(tree)})")
        key = read_key(Path(root) / CHAR / key_name)
        for row in sorted(stage):
            suite, path = row
            relpath = path.split(f"stimuli/sv/subs/{suite}/", 1)[-1]
            message = tree[row][6] if len(tree[row]) > 6 else ""
            if stage[row][1] == tree[row][1]:
                if stage[row][1] == "pp_fail":
                    before = landing_of(path, stage[row][6] if len(stage[row]) > 6 else "")
                    after = landing_of(path, message)
                    if before != after:
                        expected, adjudication = (key[(suite, relpath)][3:5] if (suite, relpath) in key else ("?", "?"))
                        table.append([profile, suite, relpath, "pp_fail", "pp_fail", f"{BOTH_REFUSE}_{before}_to_{after}",
                                      expected, adjudication, BOTH_RULING])
                continue
            named = name_row(relpath, message)
            if named is None:
                unnamed.append(f"{profile} {path} {stage[row][1]}->{tree[row][1]} {message[:100]}")
                continue
            expected, adjudication = (key[(suite, relpath)][3:5] if (suite, relpath) in key else ("?", "?"))
            table.append([profile, suite, relpath, stage[row][1], tree[row][1], named[0], expected, adjudication, named[1]])
    if unnamed:
        raise Refused("a mover no ruling names:\n  " + "\n  ".join(unnamed))
    return table


def write_table(root, table, tree_dir):
    path = Path(root) / TABLE
    path.parent.mkdir(parents=True, exist_ok=True)
    digests = []
    for profile in PROFILES:
        side = Path(tree_dir) / f"lane_tree_{profile}.tsv.provenance"
        if side.is_file():
            cells = dict(l.split("\t", 1) for l in side.read_text().splitlines() if "\t" in l)
            digests.append(f"{profile} probe {cells.get('probe_sha256', '?')[:12]} dump {cells.get('dump_sha256', '?')[:12]}")
    with open(path, "w") as handle:
        handle.write("# Derived by scripts/svpp_tree_switch_movers.py. Tree readings: " + "; ".join(digests) + "\n")
        handle.write("\t".join(COLUMNS) + "\n")
        for row in table:
            handle.write("\t".join(row) + "\n")


def read_table(root):
    path = Path(root) / TABLE
    if not path.is_file():
        raise Refused(f"{path} does not exist (a local output: `derive --tree-dir DIR` writes it)")
    return [l.split("\t") for l in path.read_text().splitlines() if l and not l.startswith(("#", "profile\t"))]


def line_of(table):
    by_profile = collections.Counter(r[0] for r in table)
    return " ".join(f"{p}={by_profile[p]}" for p in PROFILES)


def cmd_derive(root, tree_dir, stage_dir=None):
    table = derive(root, tree_dir, stage_dir)
    write_table(root, table, tree_dir)
    print(f"TREE-SWITCH-MOVERS: DERIVED rows={len(table)} {line_of(table)}")
    return 0


def cmd_check(root, tree_dir, stage_dir=None):
    fresh = {tuple(r[:6]) for r in derive(root, tree_dir, stage_dir)}
    held = {tuple(r[:6]) for r in read_table(root)}
    if fresh != held:
        for row in sorted(fresh - held)[:20]:
            print("  not in the table:", " ".join(row))
        for row in sorted(held - fresh)[:20]:
            print("  in the table, not in the readings:", " ".join(row))
        print(f"TREE-SWITCH-MOVERS: MOVED new={len(fresh - held)} gone={len(held - fresh)}")
        return 1
    print(f"TREE-SWITCH-MOVERS: IDENTICAL rows={len(held)}")
    return 0


def cmd_summary(root):
    table = read_table(root)
    moves = collections.Counter((r[0], f"{r[3]}->{r[4]}") for r in table)
    classes = collections.defaultdict(lambda: collections.Counter())
    for row in table:
        classes[row[5]][row[0]] += 1
    print(f"TREE-SWITCH-MOVERS: rows={len(table)} {line_of(table)}")
    for (profile, move), count in sorted(moves.items()):
        print(f"  {profile:17s} {move:15s} {count}")
    for name in sorted(classes):
        print(f"  {name:34s} " + " ".join(f"{classes[name][p]:3d}" for p in PROFILES))
    owed = [r for r in table if r[6] in ("must_accept", "chained_must_accept")]
    print(f"  the key expects an accept on {len(owed)} rows (owed a re-reading at the switch):")
    for row in owed:
        print(f"    {row[0]:17s} {row[1]}/{row[2]} {row[3]}->{row[4]} {row[5]} ({row[6]})")
    return 0


def self_test(root):
    base = Path(root) / f"rust/target/svpp_switch_movers_selftest.{os.getpid()}"
    shutil.rmtree(base, ignore_errors=True)
    (base / CHAR).mkdir(parents=True)
    lanes = base / "tree"
    lanes.mkdir()
    passed = failed = 0

    def check(title, condition):
        nonlocal passed, failed
        passed, failed = (passed + 1, failed) if condition else (passed, failed + 1)
        print(f"  {'PASS' if condition else 'FAIL'}  {title}")

    def refused(call):
        try:
            call()
        except Refused as refusal:
            return str(refusal)
        return ""

    path_a, path_b = "stimuli/sv/subs/s/a.sv", "stimuli/sv/subs/s/ieee-1364-2005/test_19_03_01_2.v"

    def row(path, verdict, message=""):
        return f"s\t{verdict}\t{path}\t0.1\t0\t\t{message}\n"

    path_c = "stimuli/sv/subs/s/c.sv"

    def fill(tree_a="invalid `line directive at a.sv:1", verdict_a="pp_fail", both=None, stage_at=None):
        for profile, (stage_name, key_name) in PROFILES.items():
            extra_stage = row(path_c, "pp_fail", both[0]) if both else ""
            extra_tree = row(path_c, "pp_fail", both[1]) if both else ""
            ((stage_at or base / CHAR) / stage_name).write_text(row(path_a, "fail") + row(path_b, "pass") + extra_stage)
            (base / CHAR / key_name).write_text("s\ta.sv\tfail\tmust_reject\tmatch\tb\n")
            (lanes / f"lane_tree_{profile}.tsv").write_text(row(path_a, verdict_a, tree_a) + row(path_b, "pp_fail", "an unterminated string literal") + extra_tree)

    check("no reading REFUSES", "does not exist" in refused(lambda: derive(base, lanes)))
    fill()
    table = derive(base, lanes)
    check("each move is named, three profiles", len(table) == 6)
    check("a message names its class", table[0][5] == "line_malformed")
    check("a file's own ruling comes first", table[1][5] == "ignored_group_lexed")
    check("the key's expectation is carried", table[0][6] == "must_reject" and table[1][6] == "?")
    fill(tree_a="a refusal nobody has ruled on")
    check("a mover no ruling names REFUSES", "no ruling names" in refused(lambda: derive(base, lanes)))
    undefined, directive = "`X is neither a defined macro nor a compiler directive at c.sv:2", "invalid `pragma directive at c.sv:9"
    fill(both=(undefined, directive))
    table = derive(base, lanes)
    check("a row both readers refuse whose landing moved is named, with equal statuses",
          len(table) == 9 and [r[3:6] for r in table if r[2] == "c.sv"] == [["pp_fail", "pp_fail", "both_refuse_context_to_engine"]] * 3)
    fill(both=(undefined, "`Y is neither a defined macro nor a compiler directive at c.sv:5"))
    check("a row both readers refuse with the same landing is no mover", len(derive(base, lanes)) == 6)
    elsewhere = base / "before"
    elsewhere.mkdir()
    fill(both=(undefined, directive), stage_at=elsewhere)
    for stage_name, _key in PROFILES.values():
        (base / CHAR / stage_name).write_text(row(path_a, "pp_fail", "invalid `line directive at a.sv:1"))
    check("the stage readings are read where --stage-dir says, once the lanes hold the tree's", len(derive(base, lanes, elsewhere)) == 9)
    fill()
    check("the citation may move, the lead phrase holds",
          name_row("x", "invalid `line directive at a:1: IEEE 1364-2005 §19.7")[0] == "line_malformed")
    check("a line carrying no argument reads apart from a malformed one",
          name_row("x", "invalid `line directive at a:1: the directive's line carries none of its arguments")[0] == "line_one_line_2023")
    cmd_derive(base, lanes)
    check("check holds on the same readings", cmd_check(base, lanes) == 0)
    fill(verdict_a="fail")
    check("a row that stopped moving is RED", cmd_check(base, lanes) == 1)
    fill(tree_a="an unterminated string literal at a.sv:1")
    check("a row whose class moved is RED", cmd_check(base, lanes) == 1)
    for name in [PROFILES["sv_2017"][0]]:
        (base / CHAR / name).write_text(row(path_a, "fail"))
    check("two readings of different rows REFUSE", "different rows" in refused(lambda: derive(base, lanes)))
    shutil.rmtree(base, ignore_errors=True)
    print(f"TREE-SWITCH-MOVERS-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    try:
        if argv[:1] == ["--self-test"]:
            return self_test(ROOT)
        if argv[:1] == ["summary"]:
            return cmd_summary(ROOT)
        if len(argv) in (3, 5) and argv[1] == "--tree-dir" and argv[0] in ("derive", "check") and (len(argv) == 3 or argv[3] == "--stage-dir"):
            stage_dir = ROOT / argv[4] if len(argv) == 5 else None
            return (cmd_derive if argv[0] == "derive" else cmd_check)(ROOT, ROOT / argv[2], stage_dir)
    except Refused as refusal:
        print(f"TREE-SWITCH-MOVERS-REFUSED: {refusal}", file=sys.stderr)
        return 2
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
