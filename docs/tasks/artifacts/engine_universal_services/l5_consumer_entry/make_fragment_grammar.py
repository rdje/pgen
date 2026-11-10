#!/usr/bin/env python3
"""SV-CORPUS-GRAD.13c.2v.30 finding 2 — write the second trial grammar: make_guard_grammar.py's change (finding 1) plus
the layout before a macro body's fragment read ONCE, ahead of the fragment alternatives, instead of by each of them.

Every fragment rule of the tracked grammar is `macro_trivia <one element>`, so its body is the two-element list
[layout, text]. The trial reads `macro_trivia`, then one of the same elements, and builds the same list.
Output: rust/target/svpp93/l5/frag/systemverilog_preprocessor.ebnf (scratch; never a tracked grammar)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
guard = ROOT / "rust/target/svpp93/l5/guard/systemverilog_preprocessor.ebnf"
assert guard.exists(), "run make_guard_grammar.py first"
src = guard.read_text(encoding="utf-8")


def regex_of(rule):
    """The regex literal of a tracked rule `<rule> := macro_trivia /…/`, copied byte for byte."""
    match = re.search(r"^" + re.escape(rule) + r" := macro_trivia (/.*/)$", src, re.M)
    assert match, rule
    return match.group(1)


head = 'macro_body_fragment := macro_line_continuation -> {kind: "line_continuation", body: $1}\n'
tail = '                     | macro_colon       -> {kind: "colon", body: $1}\n'
assert src.count(head) == 1 and src.count(tail) == 1
start = src.index(head)
end = src.index(tail) + len(tail)
old = src[start:end]
kinds = re.findall(r'kind: "([a-z_]+)"', old)
assert kinds == ["line_continuation", "token_paste", "stringize", "escaped_quote", "directive", "macro_reference", "text",
                 "lparen", "rparen", "comma", "question", "colon"], kinds

new = [
    "# FINDING 2 PRICING SCRATCH — the layout before a fragment is read once; the alternatives are the fragments' own text,",
    "# in the tracked order. Each alternative's object carries the text; the fragment's body is the list [layout, text].",
    "macro_body_fragment := macro_trivia macro_fragment_core -> {kind: $2.kind, body: [$1, $2.core]}",
    "macro_fragment_core := " + regex_of("macro_line_continuation") + ' -> {kind: "line_continuation", core: $1}',
    '                     | macro_core_token_paste -> {kind: "token_paste", core: $1}',
    '                     | macro_core_stringize -> {kind: "stringize", core: $1}',
    '                     | macro_core_escaped_quote -> {kind: "escaped_quote", core: $1}',
    '                     | macro_directive_word_text -> {kind: "directive", core: $1}',
    "                     | " + regex_of("macro_reference_simple") + ' -> {kind: "macro_reference", core: $1}',
    "                     | " + regex_of("macro_reference_escaped") + ' -> {kind: "macro_reference", core: $1}',
    '                     | macro_text_run_line -> {kind: "text", core: $1}',
    '                     | macro_text_run_2023 -> {kind: "text", core: $1}',
    "                     | " + regex_of("macro_lparen") + ' -> {kind: "lparen", core: $1}',
    "                     | " + regex_of("macro_rparen") + ' -> {kind: "rparen", core: $1}',
    "                     | " + regex_of("macro_comma") + ' -> {kind: "comma", core: $1}',
    "                     | " + regex_of("macro_question") + ' -> {kind: "question", core: $1}',
    "                     | " + regex_of("macro_colon") + ' -> {kind: "colon", core: $1}',
    '@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]',
    "macro_core_token_paste := " + regex_of("macro_token_paste") + " -> $text",
    '@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]',
    "macro_core_stringize := " + regex_of("macro_stringize") + " -> $text",
    '@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]',
    "macro_core_escaped_quote := " + regex_of("macro_escaped_quote") + " -> $text",
]
out = src[:start] + "\n".join(new) + "\n" + src[end:]
target = ROOT / "rust/target/svpp93/l5/frag/systemverilog_preprocessor.ebnf"
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(out, encoding="utf-8")
print("trial grammar written:", target.relative_to(ROOT))
