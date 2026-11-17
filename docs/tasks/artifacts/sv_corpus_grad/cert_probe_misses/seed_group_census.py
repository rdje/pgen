import re, sys, glob, pathlib
# Textual census: a rule alternative that writes an inline choice group and, right after it, a starred or optional group.
# That is the shape `P := (a | b) ( … T … )*`: the group is the seed the witness planner's third tier does not steer.
shape = re.compile(r"\((?P<head>[^()]*\|[^()]*)\)\s*\((?P<tail>[^()]*)\)\s*[*?]")
total = 0
for path in sorted(glob.glob("grammars/*.ebnf")):
    text = pathlib.Path(path).read_text(encoding="utf-8", errors="replace")
    rules = 0; hits = []
    name = None
    for line in text.splitlines():
        if line.lstrip().startswith("#"): continue
        m = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)\s*:=", line)
        if m: name = m.group(1); rules += 1
        # strip regex and string terminals so a parenthesis inside one is not read as a group
        bare = re.sub(r'/(?:[^/\\\n]|\\.)+/|"(?:[^"\\]|\\.)*"', "T", line)
        for s in shape.finditer(bare):
            hits.append((name, s.group(0)[:90]))
    total += len(hits)
    print(f"{path}: rules={rules} sites={len(hits)}")
    for n, s in hits[:6]: print(f"    {n}: {s}")
print(f"SEED-GROUP-CENSUS: grammars={len(glob.glob('grammars/*.ebnf'))} sites={total}")
