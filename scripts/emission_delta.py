#!/usr/bin/env python3
"""scripts/emission_delta.py - what a generator change did to every generated artifact, read by rebuilding the old text.

ENGINE-UNIVERSAL-SERVICES.127 (2026-11-12). THE FINDING: the first form of this instrument
(docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/emission_delta.py, PGEN-ENGINE-UNIVERSAL-SERVICES-0213)
held the change it checked as constants in its own text and said "for another generator change, copy the script". A copied
instrument carries the last change's constants; the release ceremony's driver names that as the defect it replaced. Its RED
control was a separate act by hand, and the one first recorded had been run with an earlier form of the script.

THE RULE: the change is a parameter (a declarations file), the two emissions are parameters (a directory each), which
emission each directory holds is checked against the canonical reproducibility baseline, and the control is a verb of the
instrument, run by the same script on the same pair.

THE CLAIM IT CHECKS, per artifact, byte for byte:

    BEFORE  ==  AFTER  minus the declared blocks and lines,  with each declared rewording put back

If that holds, the declared additions and rewordings are everything the generator change did to the artifact. Each block
must sit in the artifact exactly once and be the same text in every artifact (and equal its declared hash, when one is
declared); each single line as often as declared; each rewording on as many lines as BEFORE held the old wording.
A diff is not used: `diff` may attribute either of two identical lines to an insertion (it did, in five artifacts).

USAGE
  emission_delta.py --declarations FILE --before-dir DIR [--after-dir DIR] [--artifacts GLOB]
                    [--before-baseline-rev REV] [--after-baseline] [--red-control] [--repo DIR] [--baseline-path PATH]
      One line per artifact, one per block, and the closing `EMISSION-DELTA:` line. AFTER defaults to generated/ in the
      working tree. generated/ is not tracked, so BEFORE is a copy taken before the generator change:
          mkdir -p rust/target/<dir>/before && cp generated/*.rs rust/target/<dir>/before/
      --before-baseline-rev REV: every parser digest the reproducibility baseline held at REV
      (rust/test_data/grammar_quality/generated_reproducibility_v0.json) must be the sha256 of an artifact of BEFORE.
      Without it a reading that holds says only that AFTER is BEFORE plus the declared material, whatever BEFORE is.
      --after-baseline: the same for AFTER against the baseline in the working tree (after its --rebaseline).
      --red-control, after a reading that holds: in a copy of each artifact, one byte is changed at three places outside
      every declared block, line and rewording, and each copy must read rebuilt_equals_before=NO.
  emission_delta.py --self-test
      Each refusal and each RED shape on throwaway files, the control, and the identity checks on a throwaway repository.

DECLARATIONS (JSON)
  {"change": "what this is",
   "blocks": [{"name": "...", "first": "the block's first line starts with this", "signature": "a line equal to this",
               "hash": "optional: sha256 of the block's stripped lines, 12 hex"}],
   "lines": {"a single added line, without indentation": 2},
   "rewordings": [{"new": "text in AFTER", "old": "the text it replaced"}]}
  A block ends at the first line that closes the item at its signature's indentation. All three lists may be empty:
  the claim is then that no artifact moved.

EXIT 0 the claim holds (and each identity asked for, and with --red-control every changed copy read NO); 1 RED;
2 refused, nothing compared.
"""
import argparse
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASELINE = "rust/test_data/grammar_quality/generated_reproducibility_v0.json"
CONTROL_FRACTIONS = (0.25, 0.5, 0.75)


class Refused(Exception):
    pass


def load_declarations(path):
    try:
        data = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Refused(f"the declarations cannot be read: {path}: {error}")
    if not isinstance(data, dict):
        raise Refused(f"the declarations are not an object: {path}")
    unknown = sorted(set(data) - {"change", "blocks", "lines", "rewordings"})
    if unknown:
        raise Refused(f"the declarations hold a key this instrument does not read: {', '.join(unknown)}")
    blocks = data.get("blocks", [])
    lines = data.get("lines", {})
    rewordings = data.get("rewordings", [])
    if not isinstance(blocks, list) or not isinstance(lines, dict) or not isinstance(rewordings, list):
        raise Refused("the declarations need `blocks` as a list, `lines` as an object and `rewordings` as a list")
    names = set()
    for block in blocks:
        if not isinstance(block, dict) or not all(isinstance(block.get(key), str) and block.get(key) for key in ("name", "first", "signature")):
            raise Refused("a block needs a `name`, a `first` line and a `signature` line, each a non-empty string")
        if set(block) - {"name", "first", "signature", "hash"}:
            raise Refused(f"block {block['name']}: a key this instrument does not read")
        if block["name"] in names:
            raise Refused(f"block {block['name']} is declared twice")
        names.add(block["name"])
    for text, count in lines.items():
        if not text.strip() or text != text.strip() or not isinstance(count, int) or isinstance(count, bool) or count < 1:
            raise Refused(f"a declared line is its text without indentation and a count of 1 or more: {text!r}: {count!r}")
    for rewording in rewordings:
        if not isinstance(rewording, dict) or not all(isinstance(rewording.get(key), str) and rewording.get(key) for key in ("new", "old")):
            raise Refused("a rewording needs a `new` and an `old` text, each a non-empty string")
        if rewording["new"] == rewording["old"]:
            raise Refused(f"a rewording's two texts are equal: {rewording['new']!r}")
    return {"change": data.get("change", ""), "blocks": blocks, "lines": lines, "rewordings": rewordings}


class DirSource:
    def __init__(self, directory, label=None):
        self.directory = pathlib.Path(directory)
        if not self.directory.is_dir():
            raise Refused(f"no such directory: {directory}")
        self.label = label if label else str(directory)

    def names(self, pattern):
        return sorted(path.name for path in self.directory.glob(pattern) if path.is_file())

    def read(self, name):
        return (self.directory / name).read_text(encoding="utf-8")


def baseline_digests(text, label):
    """{family: parser digest} of a reproducibility baseline's text."""
    try:
        artifacts = json.loads(text)["artifacts"]
        digests = {family: entry["parser_sha"] for family, entry in artifacts.items()}
    except (ValueError, KeyError, TypeError, AttributeError) as error:
        raise Refused(f"the reproducibility baseline {label} cannot be read: {error!r}")
    if not digests:
        raise Refused(f"the reproducibility baseline {label} names no artifact")
    return digests


def baseline_at_rev(repo, rev, baseline_path):
    done = subprocess.run(["git", "-C", str(repo), "rev-parse", "--verify", "--quiet", f"{rev}^{{commit}}"], capture_output=True, text=True)
    if done.returncode != 0:
        raise Refused(f"no such revision in {repo}: {rev}")
    commit = done.stdout.strip()[:12]
    shown = subprocess.run(["git", "-C", str(repo), "show", f"{rev}:{baseline_path}"], capture_output=True)
    if shown.returncode != 0:
        raise Refused(f"revision {rev} holds no {baseline_path}")
    return baseline_digests(shown.stdout.decode("utf-8"), f"at {commit}"), f"at {commit}"


def baseline_in_tree(repo, baseline_path):
    path = pathlib.Path(repo) / baseline_path
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        raise Refused(f"the reproducibility baseline cannot be read: {path}: {error}")
    return baseline_digests(text, "in the working tree"), "in the working tree"


def identity(side, source, pattern, digests, label, write):
    """Every digest the baseline names must be the sha256 of one artifact of `source`."""
    held = {hashlib.sha256(source.read(name).encode("utf-8")).hexdigest() for name in source.names(pattern)}
    missing = sorted(family for family, digest in digests.items() if digest not in held)
    line = f"identity {side}: {len(digests) - len(missing)} of {len(digests)} parser digests of the baseline {label} are artifacts of {source.label}"
    if missing:
        line += "; not among them: " + ", ".join(f"{family}={digests[family][:12]}" for family in missing)
    write(line)
    return not missing


def block_span(lines, block):
    """(start, end) of one block in `lines`, end inclusive; or a string saying why it cannot be taken."""
    starts = [i for i, line in enumerate(lines) if line.strip().startswith(block["first"])]
    signatures = [i for i, line in enumerate(lines) if line.strip() == block["signature"]]
    if len(starts) != 1 or len(signatures) != 1 or signatures[0] < starts[0]:
        return f"block {block['name']}: first line x{len(starts)}, signature x{len(signatures)}"
    signature_line = lines[signatures[0]]
    closing = signature_line[: len(signature_line) - len(signature_line.lstrip())] + "}"
    search_from = signatures[0] + 1 if block["signature"].endswith("{") else signatures[0]
    end = next((i for i in range(search_from, len(lines)) if lines[i] == closing), None)
    if end is None:
        return f"block {block['name']}: no line closes it at its signature's indentation"
    return starts[0], end


def evaluate(name, before, after_lines, declarations):
    """One artifact. Returns (the printed lines, holds, {block name: hash})."""
    out, hashes, notes, holds = [], {}, [], True
    rest = after_lines
    for block in declarations["blocks"]:
        span = block_span(rest, block)
        if isinstance(span, str):
            return [f"{name}: {span}"], False, hashes
        taken = rest[span[0] : span[1] + 1]
        rest = rest[: span[0]] + rest[span[1] + 1 :]
        digest = hashlib.sha256("\n".join(line.strip() for line in taken).encode()).hexdigest()[:12]
        hashes[block["name"]] = digest
        notes.append(f"{block['name']}={len(taken)} lines {digest}")
        if block.get("hash") and block["hash"] != digest:
            out.append(f"{name}: block {block['name']} reads {digest}, declared {block['hash']}")
            holds = False
    counts = []
    for text, expected in declarations["lines"].items():
        found = sum(1 for line in rest if line.strip() == text)
        counts.append(str(found))
        if found != expected:
            out.append(f"{name}: the line `{text}` occurs {found} time(s), declared {expected}")
            holds = False
        rest = [line for line in rest if line.strip() != text]
    reworded, old_before = [], []
    for rewording in declarations["rewordings"]:
        reworded.append(sum(1 for line in rest if rewording["new"] in line))
        old_before.append(before.count(rewording["old"]))
        rest = [line.replace(rewording["new"], rewording["old"]) for line in rest]
    same = "\n".join(rest) == before
    parts = [name] + notes + ["single_lines=" + ("+".join(counts) if counts else "none")]
    if reworded:
        parts.append(f"reworded_lines={'+'.join(map(str, reworded))} (the old wording in BEFORE: {'+'.join(map(str, old_before))})")
    else:
        parts.append("reworded_lines=none")
    parts.append(f"rebuilt_equals_before={'yes' if same else 'NO'}")
    out.append(" ".join(parts))
    if not same or reworded != old_before:
        holds = False
    return out, holds, hashes


def control_sites(after_lines, declarations):
    """Up to three line numbers (0-based) outside every declared block, line and rewording, spread over the artifact."""
    excluded = set()
    rest_index = list(range(len(after_lines)))
    rest = after_lines
    for block in declarations["blocks"]:
        span = block_span(rest, block)
        if isinstance(span, str):
            return []
        excluded.update(rest_index[span[0] : span[1] + 1])
        rest = rest[: span[0]] + rest[span[1] + 1 :]
        rest_index = rest_index[: span[0]] + rest_index[span[1] + 1 :]
    single = set(declarations["lines"])
    news = [rewording["new"] for rewording in declarations["rewordings"]]

    def usable(i):
        line = after_lines[i]
        return i not in excluded and line.strip() not in single and not any(new in line for new in news) and any(c.isascii() and c.isalnum() for c in line)

    sites = []
    for fraction in CONTROL_FRACTIONS:
        start = int(len(after_lines) * fraction)
        site = next((i for i in range(start, len(after_lines)) if usable(i) and i not in sites), None)
        if site is None:
            site = next((i for i in range(start - 1, -1, -1) if usable(i) and i not in sites), None)
        if site is not None:
            sites.append(site)
    return sites


def change_one_byte(line):
    at = next(i for i, c in enumerate(line) if c.isascii() and c.isalnum())
    return line[:at] + ("x" if line[at] != "x" else "y") + line[at + 1 :]


def enclosing_fn(after_lines, site):
    for i in range(site, -1, -1):
        stripped = after_lines[i].strip()
        for lead in ("pub fn ", "fn ", "pub(crate) fn ", "pub(super) fn "):
            if stripped.startswith(lead):
                return stripped[len(lead) :].split("(")[0].split("<")[0]
    return "no fn above"


def run(declarations, before, after, pattern, red_control, write=print, before_baseline=None, after_baseline=None):
    names_after = after.names(pattern)
    names_before = before.names(pattern)
    if not names_after and not names_before:
        raise Refused(f"no artifact matches {pattern} in {after.label} or {before.label}")
    write(f"emission delta: BEFORE {before.label}  AFTER {after.label}  artifacts={len(names_after)}" + (f"  change: {declarations['change']}" if declarations["change"] else ""))
    holds = True
    if before_baseline:
        holds = identity("BEFORE", before, pattern, before_baseline[0], before_baseline[1], write) and holds
    else:
        write("identity BEFORE: not asked for (--before-baseline-rev): the reading says what AFTER adds to this BEFORE, whatever emission it is")
    if after_baseline:
        holds = identity("AFTER", after, pattern, after_baseline[0], after_baseline[1], write) and holds
    block_hashes = {block["name"]: set() for block in declarations["blocks"]}
    controls = []
    for name in names_after:
        if name not in names_before:
            write(f"{name}: no BEFORE copy")
            holds = False
            continue
        before_text = before.read(name)
        after_lines = after.read(name).split("\n")
        lines, artifact_holds, hashes = evaluate(name, before_text, after_lines, declarations)
        for line in lines:
            write(line)
        for block_name, digest in hashes.items():
            block_hashes[block_name].add(digest)
        holds = holds and artifact_holds
        if red_control and artifact_holds:
            sites = control_sites(after_lines, declarations)
            blind = []
            for site in sites:
                changed = list(after_lines)
                changed[site] = change_one_byte(changed[site])
                control_lines, control_holds, _ = evaluate(name, before_text, changed, declarations)
                if control_holds or not control_lines[-1].endswith("rebuilt_equals_before=NO"):
                    blind.append(site + 1)
            where = ", ".join(f"line {site + 1} in {enclosing_fn(after_lines, site)}" for site in sites)
            controls.append((name, len(sites), blind))
            write(f"control {name}: {len(sites) - len(blind)} of {len(sites)} one-byte changes read rebuilt_equals_before=NO ({where})")
    for name in names_before:
        if name not in names_after:
            write(f"{name}: in BEFORE only")
            holds = False
    for block in declarations["blocks"]:
        distinct = len(block_hashes[block["name"]])
        write(f"block {block['name']}: {distinct} distinct hash(es) over {len(names_after)} artifacts")
        if distinct != 1:
            holds = False
    if not holds:
        write("EMISSION-DELTA: RED")
        if red_control:
            write("EMISSION-DELTA-CONTROL: NOT READ, the control needs a reading that holds")
        return 1
    write(
        f"EMISSION-DELTA: OK, every artifact is its BEFORE text plus the declared material "
        f"(blocks={len(declarations['blocks'])} single_lines={len(declarations['lines'])} rewordings={len(declarations['rewordings'])}); nothing else moved"
    )
    if red_control:
        changes = sum(count for _, count, _ in controls)
        blind = [(name, sites) for name, _, sites in controls if sites]
        short = [name for name, count, _ in controls if count < len(CONTROL_FRACTIONS)]
        if blind or short or len(controls) != len(names_after):
            for name, sites in blind:
                write(f"control {name}: BLIND at line(s) {', '.join(map(str, sites))}")
            for name in short:
                write(f"control {name}: fewer than {len(CONTROL_FRACTIONS)} places to change")
            write("EMISSION-DELTA-CONTROL: BLIND")
            return 1
        write(f"EMISSION-DELTA-CONTROL: RED on every changed copy (changes={changes} artifacts={len(controls)})")
    return 0


# ---------------------------------------------------------------------------------------------------------------- self-test
BEFORE_A = """struct A {
    position: usize,
}
impl A {
    pub fn parse_a(&mut self) -> R {
        trace("with error: {:?} - backtracked to {}");
        body_a();
        more_a();
    }
    pub fn parse_b(&mut self) -> R {
        trace("with error: {:?} - backtracked to {}");
        body_b();
    }
}
"""
AFTER_A = """struct A {
    position: usize,
    flag: bool,
}
impl A {
    /// BLOCK ONE: the added method.
    pub fn extra(&self) -> usize {
        self.position
    }
    pub fn parse_a(&mut self) -> R {
        trace("with error: {:?} - cursor left at {}");
        body_a();
        more_a();
    }
    pub fn parse_b(&mut self) -> R {
        trace("with error: {:?} - cursor left at {}");
        body_b();
    }
}
"""
DECLARED = {
    "change": "the self-test's change",
    "blocks": [{"name": "extra", "first": "/// BLOCK ONE", "signature": "pub fn extra(&self) -> usize {"}],
    "lines": {"flag: bool,": 1},
    "rewordings": [{"new": "- cursor left at {}", "old": "- backtracked to {}"}],
}


def self_test():
    base = ROOT / f"rust/target/emission_delta_selftest.{os.getpid()}"
    shutil.rmtree(base, ignore_errors=True)
    passed = failed = 0

    def check(title, ok, detail=""):
        nonlocal passed, failed
        if ok:
            passed += 1
            print(f"  PASS  {title}")
        else:
            failed += 1
            print(f"  FAIL  {title}: {detail}")

    def pair(tag, before_files, after_files):
        for side, files in (("before", before_files), ("after", after_files)):
            directory = base / tag / side
            directory.mkdir(parents=True, exist_ok=True)
            for name, text in files.items():
                (directory / name).write_text(text, encoding="utf-8")
        return base / tag / "before", base / tag / "after"

    def read(tag, before_files, after_files, declared=DECLARED, red_control=False):
        before_dir, after_dir = pair(tag, before_files, after_files)
        printed = []
        code = run(load_checked(declared, tag), DirSource(before_dir), DirSource(after_dir), "*.rs", red_control, printed.append)
        return code, "\n".join(printed)

    def load_checked(declared, tag):
        path = base / f"{tag}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(declared), encoding="utf-8")
        return load_declarations(path)

    before_b = BEFORE_A.replace("struct A", "struct B").replace("impl A", "impl B").replace("more_a();", "other_b();")
    after_b = AFTER_A.replace("struct A", "struct B").replace("impl A", "impl B").replace("more_a();", "other_b();")
    good_before, good_after = {"a.rs": BEFORE_A, "b.rs": before_b}, {"a.rs": AFTER_A, "b.rs": after_b}
    try:
        code, out = read("good", good_before, good_after)
        check("the declared change holds on two artifacts", code == 0 and "EMISSION-DELTA: OK" in out and out.count("rebuilt_equals_before=yes") == 2, out)
        check("one rewording per line of the old wording is counted", "reworded_lines=2 (the old wording in BEFORE: 2)" in out, out)

        code, out = read("body", good_before, {"a.rs": AFTER_A.replace("body_a();", "body_A();"), "b.rs": after_b})
        check("one byte changed in a rule body is RED", code == 1 and "a.rs" in out and "rebuilt_equals_before=NO" in out and out.count("rebuilt_equals_before=yes") == 1, out)

        code, out = read("noblock", good_before, {"a.rs": AFTER_A.replace("    /// BLOCK ONE: the added method.\n    pub fn extra(&self) -> usize {\n        self.position\n    }\n", ""), "b.rs": after_b})
        check("a declared block missing from one artifact is RED", code == 1 and "block extra: first line x0, signature x0" in out, out)

        code, out = read("twice", good_before, {"a.rs": AFTER_A.replace("    pub fn parse_a", "    /// BLOCK ONE: the added method.\n    pub fn extra(&self) -> usize {\n        self.position\n    }\n    pub fn parse_a"), "b.rs": after_b})
        check("a declared block present twice is RED", code == 1 and "first line x2, signature x2" in out, out)

        code, out = read("differs", good_before, {"a.rs": AFTER_A.replace("        self.position\n    }\n    pub fn parse_a", "        self.position + 0\n    }\n    pub fn parse_a"), "b.rs": after_b})
        check("a block that differs between artifacts is RED, each artifact rebuilding alone", code == 1 and "block extra: 2 distinct hash(es)" in out and out.count("rebuilt_equals_before=yes") == 2, out)

        pinned = json.loads(json.dumps(DECLARED))
        pinned["blocks"][0]["hash"] = hashlib.sha256("\n".join(["/// BLOCK ONE: the added method.", "pub fn extra(&self) -> usize {", "self.position", "}"]).encode()).hexdigest()[:12]
        code, out = read("pinned", good_before, good_after, pinned)
        check("a block equal to its declared hash holds", code == 0, out)
        both = {name: text.replace("        self.position\n    }\n    pub fn parse_a", "        self.position + 0\n    }\n    pub fn parse_a") for name, text in good_after.items()}
        code, out = read("pinned_moved", good_before, both, pinned)
        check("a block changed alike in every artifact is RED against its declared hash", code == 1 and "declared " + pinned["blocks"][0]["hash"] in out and "block extra: 1 distinct hash(es)" in out, out)

        code, out = read("linecount", good_before, {"a.rs": AFTER_A.replace("    flag: bool,\n", "    flag: bool,\n    flag: bool,\n"), "b.rs": after_b})
        check("a single line more often than declared is RED", code == 1 and "the line `flag: bool,` occurs 2 time(s), declared 1" in out, out)

        code, out = read("halfworded", good_before, {"a.rs": AFTER_A.replace("- cursor left at {}", "- backtracked to {}", 1), "b.rs": after_b})
        check("an old wording left on one line is RED though the text rebuilds", code == 1 and "a.rs" in out and "reworded_lines=1 (the old wording in BEFORE: 2) rebuilt_equals_before=yes" in out, out)

        code, out = read("nobefore", {"a.rs": BEFORE_A}, good_after)
        check("an artifact with no BEFORE copy is RED", code == 1 and "b.rs: no BEFORE copy" in out, out)
        code, out = read("gone", good_before, {"a.rs": AFTER_A})
        check("an artifact in BEFORE only is RED", code == 1 and "b.rs: in BEFORE only" in out, out)

        empty = {"change": "nothing moved", "blocks": [], "lines": {}, "rewordings": []}
        code, out = read("identity", good_before, good_before, empty)
        check("empty declarations hold on two equal emissions", code == 0 and "single_lines=none reworded_lines=none rebuilt_equals_before=yes" in out, out)
        code, out = read("identity_moved", good_before, good_after, empty)
        check("empty declarations are RED on a moved emission", code == 1 and out.count("rebuilt_equals_before=NO") == 2, out)

        code, out = read("control", good_before, good_after, red_control=True)
        check("the control changes three places in each artifact and each reads NO", code == 0 and "EMISSION-DELTA-CONTROL: RED on every changed copy (changes=6 artifacts=2)" in out and out.count("3 of 3 one-byte changes") == 2, out)
        check("the control names the fn each change is in", "in parse_a" in out or "in parse_b" in out, out)
        code, out = read("control_red", good_before, {"a.rs": AFTER_A.replace("body_a();", "body_A();"), "b.rs": after_b}, red_control=True)
        check("the control is not read on a RED reading", code == 1 and "EMISSION-DELTA-CONTROL: NOT READ" in out, out)
        sites = control_sites(AFTER_A.split("\n"), load_checked(DECLARED, "sites"))
        block_lines = {5, 6, 7, 8}
        check("no control site is in a block, a declared line or a reworded line", len(sites) == 3 and not (set(sites) & (block_lines | {2, 10, 15})), str(sites))

        for title, declared, needle in (
            ("a block without a signature is refused", {"blocks": [{"name": "x", "first": "y"}]}, "a block needs"),
            ("an unknown key is refused", {"block": []}, "does not read"),
            ("a declared line with a count of 0 is refused", {"lines": {"x": 0}}, "a count of 1 or more"),
            ("a rewording to the same text is refused", {"rewordings": [{"new": "a", "old": "a"}]}, "are equal"),
        ):
            try:
                load_checked(declared, "refused")
                check(title, False, "accepted")
            except Refused as error:
                check(title, needle in str(error), str(error))
        try:
            load_declarations(base / "absent.json")
            check("a declarations file that is not there is refused", False, "accepted")
        except Refused as error:
            check("a declarations file that is not there is refused", "cannot be read" in str(error), str(error))
        try:
            DirSource(base / "absent")
            check("a directory that is not there is refused", False, "accepted")
        except Refused as error:
            check("a directory that is not there is refused", "no such directory" in str(error), str(error))

        repo = base / "repo"
        baseline_file = repo / BASELINE
        baseline_file.parent.mkdir(parents=True)
        sha = lambda text: hashlib.sha256(text.encode("utf-8")).hexdigest()
        baseline_of = lambda files: json.dumps({"artifacts": {name[:-3]: {"parser_sha": sha(text), "input_sha": "0"} for name, text in files.items()}})
        git = ["git", "-C", str(repo), "-c", "user.name=self-test", "-c", "user.email=self-test@example.invalid", "-c", "commit.gpgsign=false"]
        quiet = {"capture_output": True, "text": True}
        ok = subprocess.run(["git", "init", "-q", str(repo)], **quiet).returncode == 0
        baseline_file.write_text(baseline_of(good_before), encoding="utf-8")
        ok = ok and subprocess.run(git + ["add", "-A"], **quiet).returncode == 0
        ok = ok and subprocess.run(git + ["commit", "-q", "--no-verify", "-m", "before"], **quiet).returncode == 0
        baseline_file.write_text(baseline_of(good_after), encoding="utf-8")
        check("the throwaway repository holds the BEFORE baseline in a commit and the AFTER one in its tree", ok)
        declared = load_checked(DECLARED, "identity_declared")
        before_dir, after_dir = pair("idgood", good_before, good_after)

        def identified(before_dir, after_dir, rev="HEAD", after=True):
            printed = []
            code = run(declared, DirSource(before_dir), DirSource(after_dir), "*.rs", False, printed.append,
                       before_baseline=baseline_at_rev(repo, rev, BASELINE), after_baseline=baseline_in_tree(repo, BASELINE) if after else None)
            return code, "\n".join(printed)

        code, out = identified(before_dir, after_dir)
        check("both emissions are the ones the baselines name", code == 0 and "identity BEFORE: 2 of 2" in out and "identity AFTER: 2 of 2" in out, out)
        code, out = read("unidentified", good_before, good_after)
        check("a reading without the identity says so", code == 0 and "identity BEFORE: not asked for" in out, out)
        shifted_before = {name: "// another emission\n" + text for name, text in good_before.items()}
        shifted_after = {name: "// another emission\n" + text for name, text in good_after.items()}
        other_before, other_after = pair("idother", shifted_before, shifted_after)
        code, out = identified(other_before, other_after, after=False)
        check("a BEFORE that is not the committed emission is RED though the delta holds", code == 1 and "identity BEFORE: 0 of 2" in out and "not among them: a=" in out and out.count("rebuilt_equals_before=yes") == 2, out)
        code, out = identified(before_dir, other_after)
        check("an AFTER the working tree's baseline does not name is RED", code == 1 and "identity AFTER: 0 of 2" in out, out)
        for title, call, needle in (
            ("a revision that is not there is refused", lambda: baseline_at_rev(repo, "no-such-rev", BASELINE), "no such revision"),
            ("a revision that holds no baseline is refused", lambda: baseline_at_rev(repo, "HEAD", "absent.json"), "holds no absent.json"),
            ("a baseline that is not there is refused", lambda: baseline_in_tree(repo, "absent.json"), "cannot be read"),
            ("a baseline with no artifacts is refused", lambda: baseline_digests('{"artifacts": {}}', "x"), "names no artifact"),
            ("a baseline of another shape is refused", lambda: baseline_digests('{"artifacts": {"a": {}}}', "x"), "cannot be read"),
        ):
            try:
                call()
                check(title, False, "accepted")
            except Refused as error:
                check(title, needle in str(error), str(error))
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print(f"EMISSION-DELTA-SELF-TEST: pass={passed} fail={failed}")
    return 0 if failed == 0 else 1


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    parser = argparse.ArgumentParser(description="what a generator change did to every generated artifact", add_help=True)
    parser.add_argument("--declarations", required=True)
    parser.add_argument("--before-dir", required=True)
    parser.add_argument("--after-dir")
    parser.add_argument("--artifacts", default="*.rs")
    parser.add_argument("--before-baseline-rev")
    parser.add_argument("--after-baseline", action="store_true")
    parser.add_argument("--red-control", action="store_true")
    parser.add_argument("--repo", default=str(ROOT))
    parser.add_argument("--baseline-path", default=BASELINE)
    args = parser.parse_args(argv)
    try:
        declarations = load_declarations(args.declarations)
        before = DirSource(args.before_dir)
        after = DirSource(args.after_dir) if args.after_dir else DirSource(pathlib.Path(args.repo) / "generated", "generated")
        before_baseline = baseline_at_rev(args.repo, args.before_baseline_rev, args.baseline_path) if args.before_baseline_rev else None
        after_baseline = baseline_in_tree(args.repo, args.baseline_path) if args.after_baseline else None
        return run(declarations, before, after, args.artifacts, args.red_control, before_baseline=before_baseline, after_baseline=after_baseline)
    except Refused as error:
        print(f"EMISSION-DELTA-REFUSED: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
