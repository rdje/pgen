#!/usr/bin/env python3
"""ENGINE-UNIVERSAL-SERVICES.121 L5 — write the trial grammar: the sixteen directive alternatives of pp_item behind
ONE lookahead, the item's object built at pp_item. Output: rust/target/svpp93/l5/guard/systemverilog_preprocessor.ebnf"""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
src = (ROOT / "grammars/systemverilog_preprocessor.ebnf").read_text(encoding="utf-8")
head = 'pp_item := pp_define              -> {kind: "define",              body: $1}\n'
tail = '         | pp_blank_line          -> {kind: "blank_line",          body: $1}\n'
assert src.count(head) == 1 and src.count(tail) == 1
start = src.index(head)
end = src.index(tail) + len(tail)
lines = src[start:end].split("\n")
directives = [l for l in lines if l.strip() and "pp_non_directive_line" not in l and "pp_blank_line" not in l]
assert len(directives) == 16, len(directives)
new = [
    "# L5 PRICING SCRATCH — the sixteen directive alternatives behind ONE lookahead: a line whose first lexeme after its",
    "# white space and block comments is not a backtick enters none of them. The item's object is built here, so the",
    "# rule's value is the same object under either graph.",
    "pp_item := &directive_ahead pp_directive -> {kind: $2.kind, body: $2.body}",
    '         | pp_non_directive_line  -> {kind: "non_directive_line",  body: $1}',
    '         | pp_blank_line          -> {kind: "blank_line",          body: $1}',
]
first = True
for line in directives:
    body = (line.split(":=", 1)[1] if ":=" in line else line.split("|", 1)[1]).strip()
    new.append(("pp_directive := " if first else "              | ") + body)
    first = False
new.append(r"directive_ahead := /(?:[ \t]+|\/\*([^*]|\*+[^*\/])*\*+\/)*`/")
out = src[:start] + "\n".join(new) + "\n" + src[end:]
target = ROOT / "rust/target/svpp93/l5/guard/systemverilog_preprocessor.ebnf"
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(out, encoding="utf-8")
print("trial grammar written:", target.relative_to(ROOT))
