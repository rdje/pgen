#!/usr/bin/env python3
"""The shape changes a `systemverilog_preprocessor` release DECLARES, removed from a tree so a census can read what is left (SV-CORPUS-GRAD.13c.2v.22).

Release 1.0.11 (schema 8) moves EVERY tree on purpose: a text run carries its terminator, so a byte comparison reads 100 % movers and says nothing.
`census.py --declared-deltas` and `default_rows.py` compare trees after `declared()`, which removes exactly the additive fields of schema 8 from both sides:
  - `end` on a text run; `body` on `blank_line`, `celldefine`, `endcelldefine` and every fragment or default atom that had none; `text` on `blank`;
    `open` / `close` on a `paren_group` (finding 4, SVPP-0019);
  - an array of strings is joined into one string, so `[" ", "/* c */", " "]` equals `[" /* c */ "]` (finding 6: the trivia list's join is what the tree promises).
What remains is attributed by `classify()`:
  same | end_layout (only a final `blank_line` added: finding 3, SVPP-0018) | default_group (a `square_group` / `curly_group` appears: finding 5, SVPP-0020) | moved."""

BODILESS = {"line_continuation", "token_paste", "stringize", "escaped_quote", "lparen", "rparen", "comma", "question", "colon",
            "blank_line", "celldefine", "endcelldefine"}


def declared(value):
    if isinstance(value, list):
        items = [declared(item) for item in value]
        if items and all(isinstance(item, str) for item in items):
            return ["".join(items)]
        return items
    if isinstance(value, dict):
        kind = value.get("kind")
        out = {}
        for key, item in value.items():
            if key == "end":
                continue
            if key == "body" and kind in BODILESS:
                continue
            if kind == "blank" and key == "text":
                continue
            if kind == "paren_group" and key in ("open", "close"):
                continue
            out[key] = declared(item)
        return out
    return value


def has_default_group(value) -> bool:
    if isinstance(value, dict):
        return value.get("kind") in ("square_group", "curly_group") or any(has_default_group(v) for v in value.values())
    if isinstance(value, list):
        return any(has_default_group(v) for v in value)
    return False


def tree_of(dump):
    """The parse dump's typed tree (`--parse-dump-ast` wraps it: `{content: {Json: …}, rule_name, span}`)."""
    return dump["content"]["Json"]


def classify(old_dump, new_dump) -> str:
    old, new = tree_of(old_dump), tree_of(new_dump)
    if has_default_group(new):
        return "default_group"
    a, b = declared(old), declared(new)
    if a == b:
        return "same"
    ia, ib = a.get("items"), b.get("items")
    if isinstance(ia, list) and isinstance(ib, list) and len(ib) == len(ia) + 1 and ib[:-1] == ia and ib[-1].get("kind") == "blank_line":
        return "end_layout"
    return "moved"
