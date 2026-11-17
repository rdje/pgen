#!/usr/bin/env python3
"""Corpus census for the macro-text token findings of svpp 1.0.21 (repo root as cwd): over every `define of the SV raw
lane's corpus, joined over its backslash-newlines. One MACRO-TEXT-TOKEN-CENSUS line."""
import csv
import re
import sys

csv.field_size_limit(1 << 30)
paths = [row[2] for row in csv.reader(open("stimuli/sv/characterization/results.tsv", encoding="utf-8", errors="replace"), delimiter="\t", quoting=csv.QUOTE_NONE) if len(row) >= 3]
files = defines = 0
found = {"paste_then_quote": [], "paste_then_quote_then_line_comment": [], "formal_named_in_a_block_comment": [],
         "string_that_ends_in_a_backtick": [], "string_that_ends_in_a_backtick_then_a_formal": [],
         "macro_string_nothing_closes": [], "macro_string_nothing_closes_then_a_line_comment": [], "backslash_before_a_token_character": []}
DEFINE = re.compile(r"^\s*`define\s+(\\\S+|[A-Za-z_][A-Za-z0-9_$]*)(\(([^)]*)\))?(.*)$", re.S)
for path in paths:
    try:
        text = open(path, encoding="utf-8", errors="replace").read()
    except OSError:
        continue
    files += 1
    logical, number, start = "", 0, 1
    for raw in text.split("\n"):
        number += 1
        if not logical:
            start = number
        if raw.rstrip("\r").endswith("\\"):
            logical += raw.rstrip("\r")[:-1] + "\n"
            continue
        logical += raw
        line, logical = logical, ""
        m = DEFINE.match(line)
        if not m:
            continue
        defines += 1
        body = m.group(4)
        formals = [f.split("=")[0].strip() for f in (m.group(3) or "").split(",") if f.strip()]
        where = f"{path}:{start}: {line[:150]!r}"
        if '``"' in body:
            found["paste_then_quote"].append(where)
            if "//" in body.split('``"', 1)[1]:
                found["paste_then_quote_then_line_comment"].append(where)
        for comment in re.findall(r"/\*.*?\*/", body, re.S):
            if any(re.search(rf"(?<![A-Za-z0-9_$`]){re.escape(f)}(?![A-Za-z0-9_$])", comment) for f in formals if f):
                found["formal_named_in_a_block_comment"].append(where)
                break
        # a string literal whose last character is a backtick, by a scan of the text's tokens
        i, after = 0, None
        while i < len(body):
            if body.startswith('`\\`"', i):
                i += 4
            elif body.startswith("``", i) or body.startswith('`"', i):
                i += 2
            elif body.startswith("//", i):
                break
            elif body.startswith("/*", i):
                j = body.find("*/", i + 2)
                i = len(body) if j < 0 else j + 2
            elif body[i] == '"':
                k = i + 1
                while k < len(body) and body[k] != '"':
                    k += 2 if body[k] == "\\" else 1
                if k < len(body) and k - 1 > i and body[k - 1] == "`":
                    after = k + 1
                    break
                i = k + 1
            else:
                i += 1
        if after is not None:
            found["string_that_ends_in_a_backtick"].append(where)
            if any(re.search(rf"(?<![A-Za-z0-9_$`]){re.escape(f)}(?![A-Za-z0-9_$])", body[after:]) for f in formals if f):
                found["string_that_ends_in_a_backtick_then_a_formal"].append(where)
        tokens = len(re.findall(r'(?<!\\)`"', body.replace('`\\`"', "")))
        if tokens % 2 and '``"' not in body and not re.search(r'"(?:[^"\\\n]|\\.)*`"', body):
            found["macro_string_nothing_closes"].append(where)
            if "//" in body.rsplit('`"', 1)[1]:
                found["macro_string_nothing_closes_then_a_line_comment"].append(where)
        if re.search(r'\\[^\s][^\s]*[`"(),]|\\[^\s]*/[/*]', re.sub(r'"(?:[^"\\\n]|\\.)*"', '""', body).replace('`\\`"', "")):
            found["backslash_before_a_token_character"].append(where)
# two shapes on which the service's two readers part (ledger SVPP-0050), read on the physical lines of each define
found["define_line_that_ends_with_two_backslashes"] = []
found["comment_opener_right_after_a_backslash"] = []
for path in paths:
    try:
        text = open(path, encoding="utf-8", errors="replace").read()
    except OSError:
        continue
    in_define = False
    for number, raw in enumerate(text.split("\n"), 1):
        line = raw.rstrip("\r")
        starts = bool(re.match(r"\s*`define\b", line))
        if starts or in_define:
            if line.endswith("\\\\") and not line.endswith("\\\\\\"):
                found["define_line_that_ends_with_two_backslashes"].append(f"{path}:{number}: {line[-60:]!r}")
            if re.search(r"\\/[/*]", re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)):
                found["comment_opener_right_after_a_backslash"].append(f"{path}:{number}: {line[:100]!r}")
        in_define = (starts or in_define) and line.endswith("\\")
print(f"MACRO-TEXT-TOKEN-CENSUS: corpus files={files} defines={defines} " + " ".join(f"{k}={len(v)}" for k, v in found.items()))
show = int(sys.argv[1]) if len(sys.argv) > 1 else 4
for k, v in found.items():
    for row in v[:show]:
        print(f"  {k}: {row}")
