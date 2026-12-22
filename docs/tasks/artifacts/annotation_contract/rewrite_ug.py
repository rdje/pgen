#!/usr/bin/env python3
"""Rewrite the user guide's section 8.8-8.17 ebnf examples into the notation the loader reads.
usage: rewrite_ug.py GUIDE [--verify] [--write]
  A ONE-WAY converter from the old form (directives after or under their rule, `regex("…")`, a closing ` ;`).
  Without a flag it prints what it would change in an old-form guide. --write applies that, and refuses a guide
  with no old-form line. --verify loads EVERY rule-bearing block AS WRITTEN through the debug ast_pipeline and
  checks that each directive lands on the rule below it, the loader's rule.
  On the live guide: "verify: 27 blocks, 0 BAD" (ANNOTATION-CONTRACT.14, -0008). On the guide of 56b7ec52f,
  --verify reports "27 blocks, 27 BAD", and the plain run prints the 27 blocks -0008 rewrote.
  Writes only under rust/target/annotation_contract/ug_verify/ (ignored).
- a directive is written on its own line BEFORE the rule it is meant for (trailing and inline ones are moved up);
- `regex("X")` becomes `/X/`, with a leading ^ and a trailing $ removed (a terminal keeps anchors literally);
- the closing ` ;` is removed.
"""
import re, sys
path = sys.argv[1]; write = "--write" in sys.argv
lines = open(path, encoding="utf-8").read().split("\n")
START = next(i for i, l in enumerate(lines) if l.startswith("### 8.8 Practical Examples"))
END = next(i for i, l in enumerate(lines) if l.startswith("#### 8.17.6 "))
RULE = re.compile(r"^([a-z_][a-z0-9_]*)\s*=\s*(.*)$")
INLINE = re.compile(r"\s+(@[a-z_]+:.*)$")

def regex_term(m):
    body = m.group(1)
    if body.startswith("^"): body = body[1:]
    if body.endswith("$"): body = body[:-1]
    return "/" + body + "/"

def rewrite(block):
    # group: each rule line + its inline directives + the directive lines that follow it (until the next rule)
    out, pending_rule, pending_dirs, loose = [], None, [], []
    items = []  # (rule_text, [directives])
    for raw in block:
        l = raw.rstrip()
        s = l.strip()
        if not s:
            if pending_rule is None:
                continue
            items.append((pending_rule, pending_dirs)); pending_rule, pending_dirs = None, []
            continue
        m = RULE.match(s)
        if m:
            if pending_rule is not None:
                items.append((pending_rule, pending_dirs))
            name, body = m.group(1), m.group(2)
            dirs = []
            # split inline directives: everything from the first ` @name:` on, each `@name:` a directive
            im = re.search(r"\s(@[a-z_]+:)", body)
            if im:
                tail = body[im.start():].strip(); body = body[:im.start()]
                parts = re.split(r"\s(?=@[a-z_]+:)", " " + tail)
                dirs += [p.strip().rstrip(";").strip() for p in parts if p.strip()]
            body = body.strip().rstrip(";").strip()
            body = re.sub(r'regex\("((?:[^"\\]|\\.)*)"\)', regex_term, body)
            pending_rule, pending_dirs = f"{name} = {body}", dirs
            continue
        if s.startswith("@"):
            d = s.rstrip(";").strip()
            if pending_rule is None:
                loose.append(d)
            else:
                pending_dirs.append(d)
            continue
        raise SystemExit(f"unexpected line: {raw!r}")
    if pending_rule is not None:
        items.append((pending_rule, pending_dirs))
    if loose and items:
        # directives after the block's last rule and a blank line name the FIRST rule's children (8.13.4): put them there
        items[0] = (items[0][0], loose + items[0][1]); loose = []
    for rule, dirs in items:
        out += dirs + [rule]
    return out, loose

def items_of(after):
    res, dirs = [], []
    for l in after:
        if l.startswith("@"): dirs.append(l.split(":", 1)[0][1:])
        else:
            m = RULE.match(l); res.append((m.group(1), dirs)); dirs = []
    return res

def verify(changed):
    import json, os, subprocess, tempfile
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))
    B = os.path.join(repo, "rust", "target", "debug", "ast_pipeline")
    root = os.path.join(repo, "rust", "target", "annotation_contract", "ug_verify")
    os.makedirs(root, exist_ok=True)
    bad = 0
    for (ln, b, _rewritten, loose) in changed:
        a = [x.strip() for x in b if x.strip()]
        d = os.path.join(root, f"l{ln}"); os.makedirs(d, exist_ok=True)
        g = os.path.join(d, "g.ebnf")
        defined = {RULE.match(x).group(1) for x in a if RULE.match(x)}
        stubs = []
        for _ in range(6):
            open(g, "w").write("@entry: true\n" + "\n".join(a + stubs) + "\n")
            lint = subprocess.run([B, g, "--lint-grammar"], capture_output=True, text=True)
            und = sorted(set(re.findall(r"references UNDEFINED rule '([a-z_0-9]+)'", lint.stdout + lint.stderr)))
            if not und: break
            stubs += [f'{u} = "{u}"' for u in und if u not in defined]; defined |= set(und)
        gen = os.path.join(d, "gen.json")
        if os.path.exists(gen):
            os.remove(gen)
        r = subprocess.run([B, g, "--generate-stimuli", "--dump-gen-ast", gen], capture_output=True, text=True)
        sem = {}
        if os.path.exists(gen):
            ann = json.load(open(gen)).get("annotations", {})
            sem = {k: [x.get("name") for x in v] for k, v in ann.get("semantic_annotations", {}).items()}
        misplaced = []
        for rule, dirs in items_of(a):
            for dn in dirs:
                if dn not in sem.get(rule, []): misplaced.append(f"{dn}->{rule}")
        loaded = r.returncode == 0 and os.path.exists(gen)
        status = "OK" if loaded and lint.returncode == 0 and not misplaced else "BAD"
        bad += status == "BAD"
        print(f"line {ln}: {status} lint_rc={lint.returncode} stubs={[s.split()[0] for s in stubs]} dump={'yes' if loaded else 'no rc='+str(r.returncode)} misplaced={misplaced}")
        if not loaded: print("   ", (r.stderr or r.stdout).strip().splitlines()[-1:][0][:240] if (r.stderr or r.stdout).strip() else "")
    print(f"verify: {len(changed)} blocks, {bad} BAD")

i = START; changed = []; blocks = []
new = lines[:]
while i < END:
    if lines[i].strip() == "```ebnf":
        j = i + 1
        while lines[j].strip() != "```": j += 1
        before = lines[i+1:j]
        has_rule = any(RULE.match(b.strip()) for b in before)
        after, loose = rewrite(before) if has_rule else ([b.rstrip() for b in before], [])
        if has_rule:
            blocks.append((i+1, before, after, loose))
        if has_rule and (after != [b.rstrip() for b in before] or loose):
            changed.append((i+1, before, after, loose))
        i = j + 1
    else:
        i += 1
for (ln, b, a, loose) in changed:
    print(f"--- line {ln}"); print("\n".join("  - " + x for x in b)); print("\n".join("  + " + x for x in a))
    if loose: print("  LOOSE (no rule follows; placed by hand):", loose)
print(f"{len(changed)} blocks would change")
if "--verify" in sys.argv:
    verify(blocks)
if write:
    old_form = any(re.search(r"\s;\s*$", x) or 'regex("' in x for (_, b, _, _) in blocks for x in b)
    if not old_form:
        raise SystemExit("refused: no old-form line in the guide; this converter is one-way")
    for (ln, b, a, loose) in reversed(changed):
        k = ln
        new[k:k+len(b)] = a
    open(path, "w", encoding="utf-8").write("\n".join(new))
    print("written")
