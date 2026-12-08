#!/usr/bin/env python3
"""gen_kept_reading.py N SEED [--wide]: N generated extended classes that are no PCRE2 expression.

A class followed by a letter, two classes with no operator between them, a letter before a class. PCRE2 refuses
nearly every one of them (error 216 and others), and so does the default profile. The profile `relaxed` keeps such a
text as the free run of release 1.1.108, and only the order of the ranges in its classes decides its verdict. The list
is the population on which a release is asked: does `relaxed` refuse anything the release before it accepted?

One text per line on standard output; two symbols stand for characters a line cannot hold: ⏎ a newline, ␉ a tab.
The same N and SEED give the same list. `--wide` adds escapes that are malformed or that mean nothing in a class
(`\\o`, `\\x{zz}`, `\\u`, `\\g`, `\\R`, `\\x{}`, ...).

Read on 2026-12-08 (PGEN-REGEX-PCRE2-0082): `400 31`, and `600 32 --wide`. The README beside this file has the counts.
Nothing is stored: a reader generates the list again.
"""
import random, sys
n, seed = int(sys.argv[1]), int(sys.argv[2])
rnd = random.Random(seed)
PLAIN = ["a", "b", "m", "y", "z", "A", "Z", "0", "9", "!", "~", "#", ",", "+", "é", "ё", " ", " ", "\t"]
HYP = ["-"] * 14
ZW = ["\\E", "\\Q\\E"]
RUN = ["\\Qab\\E", "\\Qyz\\E", "\\Qk\\E", "\\Qza\\E", "\\Qaz\\E", "\\Q-\\E", "\\Q \\E", "\\Qa]\\E", "\\Qё\\E", "\\Qéa\\E"]
ESC = ["\\d", "\\w", "\\S", "\\h", "\\v", "\\pL", "\\p{Lu}", "\\PL", "\\x61", "\\x7a", "\\x{61}", "\\x{7A}", "\\o{141}", "\\o{172}",
       "\\141", "\\172", "\\0", "\\cA", "\\cz", "\\c?", "\\c[", "\\a", "\\e", "\\f", "\\n", "\\r", "\\t", "\\b", "\\-", "\\]", "\\[", "\\\\",
       "\\ ", "\\z", "\\N{U+61}", "\\N{U+7A}", "\\.", "\\^", "\\x", "\\8"]
if "--wide" in sys.argv:
    ESC += ["\\o", "\\x{zz}", "\\o{9}", "\\x{110000}", "\\u", "\\g", "\\k", "\\x{ 61 }", "\\xg", "\\c ", "\\c1", "\\p", "\\P{L}",
            "\\1", "\\12", "\\777", "\\N", "\\R", "\\X", "\\B", "\\A", "\\Z", "\\G", "\\K", "\\C", "\\i", "\\l", "\\U", "\\y",
            "\\x{}", "\\o{}", "\\x{7a", "\\p{", "\\cé", "\\é", "\\x0", "\\x7", "\\07", "\\377", "\\x{00007a}", "\\o{000172}"] * 2
TOK = ["[:alpha:]", "[:^digit:]", "[:foo:]", "[.a.]", "[=a=]", "["]
POOL = PLAIN * 3 + HYP + ZW + RUN + ESC + TOK
def body(): return "".join(rnd.choice(POOL) for _ in range(rnd.randint(1, 6)))
def cls(): return "[" + rnd.choice(["", "", "", "", "^", "]", "^]", " ", "\\E"]) + body() + "]"
def text():
    k = rnd.randrange(6)
    if k == 0: return "(?[" + cls() + "x])"
    if k == 1: return "(?[" + cls() + " " + cls() + "])"
    if k == 2: return "(?[x" + cls() + "])"
    if k == 3: return "(?[ " + cls() + " y ])"
    if k == 4: return "(?[" + cls() + cls() + "])"
    return "(?[" + cls() + " + " + cls() + " x])"
seen = set()
while len(seen) < n:
    p = text()
    if "\r" in p or p in seen: continue
    seen.add(p); print(p.replace("\n", "⏎").replace("\t", "␉"))
