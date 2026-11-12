#!/usr/bin/env python3
"""emission_delta.py <before_dir> <after_dir> — what a generator change did to every generated artifact.

ENGINE-UNIVERSAL-SERVICES.121 L5 (the speculative entry) and .126 (one parser, one whole parse), one emission.

The claim about the emission is checked per artifact by RECONSTRUCTION, not by reading a diff:

    BEFORE  ==  AFTER  minus the declared additions,  with the declared rewording put back

compared byte for byte. If that holds, the declared additions and the rewording are everything the generator change
did to the artifact: no rule body, no helper and no line of the fused twin moved. Each addition must sit in the
artifact exactly as often as declared, and each added block must be the same text in every artifact (one hash).

(The first form of this check hashed the lines `diff` marks as added. `diff` is free to attribute either of two
identical `}` lines to an insertion, and it chose differently in five artifacts: two hashes over one text.)

The declarations below name this change. For another generator change, copy the script and change them.

Prints one line per artifact and a closing EMISSION-DELTA line; exits 0 only when every artifact holds.
"""
import hashlib
import pathlib
import sys

# A block: its first line starts with `first`, a line equal to `signature` follows, and it ends at the first line
# after the signature that closes the item at the signature's own indentation.
BLOCKS = [
    {
        "name": "position+speculate",
        "first": "/// `ENGINE-UNIVERSAL-SERVICES.121` L5 — the byte the next rule method reads from.",
        "signature": "pub fn speculate<F, T>(&mut self, f: F) -> ParseResult<T>",
    },
    {
        "name": "enter_whole_parse",
        "first": "/// `ENGINE-UNIVERSAL-SERVICES.126` — ONE PARSER, ONE WHOLE PARSE.",
        "signature": "fn enter_whole_parse(&mut self) -> ParseResult<()> {",
    },
]
# Single added lines, by their text without indentation, and how often each must occur.
LINES = {
    "whole_parse_entered: bool,": 1,
    "whole_parse_entered: false,": 1,
    "self.enter_whole_parse()?;": 2,
}
# One rewording: (new text, old text). Every line holding the new text is put back to the old.
NEW_WORDING = "with error: {:?} - cursor left at {}"
OLD_WORDING = "with error: {:?} - backtracked to {}"


def take_block(lines, block):
    """Remove one block from `lines`; return (remaining lines, the block's lines) or (None, reason)."""
    starts = [i for i, line in enumerate(lines) if line.strip().startswith(block["first"])]
    signatures = [i for i, line in enumerate(lines) if line.strip() == block["signature"]]
    if len(starts) != 1 or len(signatures) != 1 or signatures[0] < starts[0]:
        return None, f"block {block['name']}: first line x{len(starts)}, signature x{len(signatures)}"
    signature_line = lines[signatures[0]]
    indent = signature_line[: len(signature_line) - len(signature_line.lstrip())]
    if block["signature"].endswith("{"):
        end = next(i for i in range(signatures[0] + 1, len(lines)) if lines[i] == indent + "}")
    else:
        end = next(i for i in range(signatures[0], len(lines)) if lines[i] == indent + "}")
    return lines[: starts[0]] + lines[end + 1 :], lines[starts[0] : end + 1]


def main() -> int:
    before_dir, after_dir = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    artifacts = sorted(after_dir.glob("*.rs"))
    bad = False
    hashes = {block["name"]: set() for block in BLOCKS}
    for after_path in artifacts:
        name = after_path.name
        before_path = before_dir / name
        if not before_path.is_file():
            print(f"{name}: no BEFORE copy")
            bad = True
            continue
        before = before_path.read_text(encoding="utf-8")
        rest = after_path.read_text(encoding="utf-8").split("\n")
        notes = []
        refused = None
        for block in BLOCKS:
            remaining, taken = take_block(rest, block)
            if remaining is None:
                refused = taken
                break
            rest = remaining
            digest = hashlib.sha256("\n".join(line.strip() for line in taken).encode()).hexdigest()[:12]
            hashes[block["name"]].add(digest)
            notes.append(f"{block['name']}={len(taken)} lines {digest}")
        if refused:
            print(f"{name}: {refused}")
            bad = True
            continue
        line_counts = []
        for text, expected in LINES.items():
            found = sum(1 for line in rest if line.strip() == text)
            line_counts.append(f"{found}")
            if found != expected:
                print(f"{name}: the line `{text}` occurs {found} time(s), declared {expected}")
                bad = True
            rest = [line for line in rest if line.strip() != text]
        reworded = sum(1 for line in rest if NEW_WORDING in line)
        rebuilt = "\n".join(line.replace(NEW_WORDING, OLD_WORDING) for line in rest)
        old_wording_before = before.count(OLD_WORDING)
        same = rebuilt == before
        print(
            f"{name} {' '.join(notes)} single_lines={'+'.join(line_counts)} reworded_lines={reworded} "
            f"(the old wording in BEFORE: {old_wording_before}) rebuilt_equals_before={'yes' if same else 'NO'}"
        )
        if not same or reworded != old_wording_before:
            bad = True
    for block in BLOCKS:
        distinct = len(hashes[block["name"]])
        print(f"block {block['name']}: {distinct} distinct hash(es) over {len(artifacts)} artifacts")
        if distinct != 1:
            bad = True
    if bad:
        print("EMISSION-DELTA: RED")
        return 1
    print(
        "EMISSION-DELTA: OK — every artifact is its BEFORE text plus the declared blocks and lines, "
        "with one trace wording changed; nothing else moved"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
