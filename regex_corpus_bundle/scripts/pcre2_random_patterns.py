#!/usr/bin/env python3
"""pcre2_random_patterns.py — the regex parser and PCRE2 compared on patterns that nobody wrote.

REGEX-PCRE2-FIDELITY `ROUTED-IN-6`. PCRE2's own patterns are read case by case (normalize_pcre2_compile_oracle.py,
pcre2_thirty_inputs.py). They show what its authors thought of. Before release 1.1.121 this comparison found seven faults that none
of them shows (ledger REGEX-0175 to REGEX-0181), one of them a regression of 1.1.117.

THE TEXTS, deterministic for a seed:
  --kind edited   a pattern of PCRE2's thirty test inputs after one to three random edits: a token deleted, doubled, replaced,
                  swapped, a piece wrapped in a group or a class, the head of one pattern joined to the tail of another;
  --kind short    one to seven pieces of an alphabet that holds every construct of the syntax;
  --kind narrow   one to eight pieces of one construct (NARROW: sixteen alphabets in turn). A wide alphabet puts few pieces of one construct side by
                  side: 800,000 texts of the two kinds above passed over three faults that 20,000 of a narrow one showed (REGEX-0184 to 0186);
  --kind paired   the pieces of two such alphabets together, in the frame of the first: where the rules of two constructs meet (REGEX-0187).

THE VERDICTS. Each text alone, with no option from outside, is asked of PCRE2 without UTF and with UTF, and read by the parser under
both profiles. The rule is that of pcre2_thirty_inputs.py: the parser has to accept what one mode of one library compiles, has to
refuse what every one refuses, and `relaxed` refuses nothing that the default profile accepts. A text on which the 8-bit library and
the parser differ is asked again of a second pcre2test that has the three widths (`--wide`, 10.50 here). What is left falls in five
kinds that are decided and counted apart:
  bytes   refused, and only the 8-bit library without UTF compiles it: it reads the bytes of a character above U+007F one by one, and
          the parser reads characters;
  wide    accepted, and another width or the newer release compiles it;
  size    accepted, and every library answers that its compiled code is too large (120): a limit of how the library was built, no rule of the syntax;
  no_digit  refused, and PCRE2 compiles it in UTF mode: `\\N{U+ }`, a code point with no digit, which it refuses as `\\N{U+}` and `\\x{ }`. The text
          counts here only if the parser accepts it with a digit put in;
  code    accepted: an embedded code block `(?{...})`, a feature of this grammar.
Everything else is a FAULT, and one fault is the answer FAIL.

No gate runs this: it needs two installed PCRE2 tools. It is an instrument for before a release, and after a change of the grammar.
It writes under rust/target/ only, and pcre2test runs there, because a pattern can make that tool write a file.

  pcre2_random_patterns.py compare --probe regex_corpus_probe --pcre2test 10.47 --wide 10.50 --kind short --seed 1 --count 100000
  pcre2_random_patterns.py self-test
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import random
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parents[1] / "rust" / "target" / "pcre2_random_patterns"
MODES = ("no_utf", "utf")
WIDE = ("", "utf", "-16", "-16 utf", "-32", "-32 utf")
TOKEN = re.compile(
    r"\\(?:[xo]\{[^}]*\}|[pPgkN]\{[^}]*\}|[kg]<[^>]*>|[kg]'[^']*'|c.|\d+|.)|\(\*[A-Za-z_0-9:=,]*\)?"
    r"|\(\?(?:<[=!]|P[<=>]|[:=!>|<#&R*'(\[^-]|[a-zA-Z]+)?|\[\[?:?\^?|:\]|\{\d*,?\d*\}|[*+?]\+|[*+?]\?|[\s\S]", re.S)
WRAPS = [("(", ")"), ("(?:", ")"), ("(?=", ")"), ("(?<=", ")"), ("(?>", ")"), ("(?|", ")"), ("[", "]"), ("(?x:", ")"), ("(?i)", ""),
         ("(?<n>", ")"), ("\\Q", "\\E"), ("(?(1)", ")"), ("(?[", "])")]
PIECES = (r"""a b c 1 0 9 , - ^ $ . | ( ( ) ) [ [ ] ] { } * + ? ?? *+ {2} {1,2} {,3} {2,1} {,} \ \\ \d \D \w \b \B \K \R \X \N \h \v \s \A \z \Z
 \G \E \Q \Q.\E \x41 \x{41} \x \o{101} \o \0 \1 \2 \01 \12 \123 \8 \cA \c \e \n \t \p{Lu} \pL \P{^L} \p{Greek} \p{bc:AL} \p \N{U+41} \g1 \g{-1}
 \g{+1} \g<1> \g<n> \k<n> \k{n} (?<n> (?<m> (?P<n> (?P=n) (?P>n) (?&n) (?1) (?R) (?-1) (?+1) (?0) (?: (?= (?! (?<= (?<! (?> (?| (?* (?<* (?i)
 (?x) (?xx) (?-x) (?^) (?J) (?n) (?i: (?x: (?^: (?i-x: (?# c) (?C1) (?C) (?(1) (?(<n>) (?(n) (?(R) (?(R1) (?(DEFINE) (?(?= (?(VERSION>=10)
 (*ACCEPT) (*F) (*SKIP) (*MARK:x) (*:x) (*COMMIT) (*UTF) (*CR) (*pla: (*napla: (*plb: (*atomic: (*sr: (*scs:(1) (*scs:(<n>) (?[ & + - ! ( [: :]
 [:alpha:] [:^digit:] [[:<:]] [[:>:]] [. .] [= =] # : = < > ' " / ~ é ß""".split()
          + [" ", "\t", "\n", "\x01", "(?[[a]", " ]", "&&", "||", "--", "~~", "^-", "a-z", "z-a", "\\d-z", "a-\\d", "[a-", "[^", "[]", "[^]", "a{",
             "}", "{ 1 }", "{1 ,2 }"])

# One construct each: its pieces, what stands before them, what stands behind them, and whether the missing `)` are added.
NARROW = {
    "classes": (r"""a b z A 0 9 - - - ^ ] [ \] \- \\ \d \W \s \w \b \n \t \a \e \f \r \0 \12 \101 \x41 \x{5a} \x \o{60} \N{U+41} \cA \pL \p{Lu} \P{^Nd} \h \V \R \X \B \E
 \Q \Q]\E \Q-\E \Qa\E \Qab\E \Q\\E [:alpha:] [:^digit:] [:word:] [:foo:] [: :] [. .] [= =] [:a && || -- ~~ & | ~ ! # ( ) { } . * + ? $ é ß \_ \8 \g \k
 \G \K \1 [a] [a-z]""".split() + [" ", "\t", "\n", "\x01"],
        ('[', '[', '[^'), (']', ']', ']+'), False),
    "extended": (r"""a b z 0 [ [ ] ] [a] [a-z] [^a] [^] [] []a] ( ) ( ) & + - | ^ ! ! & + - | ^ \d \w \D \p{Lu} \PL \n \t \x41 \x{5a} \o{101} \N{U+41} \cA \b \R \X \E \Q
 \Qa\E [:alpha:] [[:alpha:]] [:^digit:] [[:foo:]] \] \[ \- \\ \& \( # é [a&&b] [\d-z] [z-a] [a\]] [\Qab\E-z]""".split() + [" ", " ", " ", "  ", "\t", "\n"],
        ('(?[',), ('])', '])', '])+'), False),
    "extended_nested": (r"""a b z A 0 9 - - - ^ ] [ \] \- \\ \d \W \s \w \b \n \t \a \e \f \r \0 \12 \101 \x41 \x{5a} \x \o{60} \N{U+41} \cA \pL \p{Lu} \P{^Nd} \h \V \R \X \B \E
 \Q \Q]\E \Q-\E \Qa\E \Qab\E \Q\\E [:alpha:] [:^digit:] [:word:] [:foo:] [: :] [. .] [= =] [:a && || -- ~~ & | ~ ! # ( ) { } . * + ? $ \_ \8 \g \k \G
 \K \1 [a] [a-z]""".split() + [" ", "\t", "\n", "\x01", " ", "  "],
        ('(?[[', '(?[[', '(?[[^'), (']])', '] & [a-z]])', ']+\\d])', '][b]])', '] ! ])'), False),
    "quotes": (r"""a b . ^ $ | \ \\ \Q \Q \E \E \Q.\E \Qa.b\E \Qa\E \Q\E \Q\\E \Q # #c \# (?#c) (?#) (?# ) * + ? ?? *+ {2} {1,} {,2} {1,2}+ {2}? { } {1 { 1,2 } (?x) (?x)
 (?xx) (?-x) (?^) (?x: (?-x: (?^x: ( ) (?: ) [a [#] [ ]] ] [a#b] \n \t \N \d a+ b* é""".split() + [" ", " ", " ", "\n", "\n", "\t", "\x0b", "\x0c", "\r", "\x85", "\u2028", " # c\n", "# )\n", "[ a ]"],
        ('', '(?x)', '(?x)', '(?xx)'), ('',), False),
    "groups": (r"""a b ( ( ) ) ) (?: (?<n> (?<m> (?<n> (?'n' (?P<m> (?| (?| | | (?> (?= (?! (?<= (?<! (?<* (?* (*pla: (*nla: (*plb: (*nlb: (*napla: (*naplb: (*atomic:
 (*sr: (*asr: (*scs:(1) (*scs:(n) (*scs:(<n>) (*scs:(1,<m>) (*scs:(-1) (*scs:('n') \1 \2 \3 \10 \g1 \g2 \g{1} \g{-1} \g{+1} \g<1> \g<n> \g'm' \g<-1>
 \g<+1> \k<n> \k'm' \k{n} \g{n} (?P=n) (?P>n) (?&n) (?&m) (?1) (?2) (?-1) (?+1) (?R) (?0) (?1(1)) (?1(2,<n>)) (?R(1)) (?&n(1)) (?(1) (?(2) (?(+1)
 (?(-1) (?(<n>) (?('m') (?(n) (?(R) (?(R1) (?(R&n) (?(DEFINE) (?(?= (?(?! (?(?<= (?(*pla: (?(?C1)(?= (?(VERSION>=10) (?(VERSION>=10.4) (?J) (?n) (?-J)
 (?-n) (?J: (?n: (?^) (?^: (?i) (?) (?i-s) + * ? {2} \K \C \R \X \b ^ $ . é (?<né>""".split() + [],
        ('',), ('', '', '(a)', '(?<n>b)', '(?<m>c)(d)'), True),
    "lookbehinds": (r"""a b . \d \X \R \C \N [a-z] a* a+ a? a{2} a{1,3} a{,} a{3,} (a) (a+) (?:a|bc) (?:a|b*) (?<n>a) (?<n>a+) \1 \2 \g{-1} \k<n> (?1) (?2) (?R) (?0) (?-1)
 (?+1) (?&n) (?1(1)) \g<1> \g<n> (*ACCEPT) (*FAIL) (*F) (*SKIP) (*MARK:x) (?=b*) (?!b+) (?<=b) (?<!b+) (?*b*) (?i) (?#c) (?C1) (?(1)a|b) (?(1)a|b*)
 (?(DEFINE)a*) (?(?=a*)b) (?(?=a)b*|c) (?(?<=a*)b) (?> (?: (?| ( (?= (?<= ) ) ) | | ^ $ \b \K \A [[:<:]] [[:>:]] (*sr:a) (*scs:(1)a*) (*atomic:a*)
 (*atomic:a) \Qab\E \Qab\E+ \Q\E \E {2} ? ?? ?+ {0} {1}""".split() + [],
        ('(?<=', '(?<=', '(?<!', '(?<*', '(*plb:', '(a)(?<=', '(a)(?<=', '(a)(?<!', '(a)(?<*', '(a)(*plb:', '(?<n>b)(?<=', '(?<n>b)(?<=', '(?<n>b)(?<!', '(?<n>b)(?<*', '(?<n>b)(*plb:'), ('', '(a)', '(?<n>b)', '(a+)', '(b)(c*)'), True),
    "verbs": (r"""a b | ( ) (?: (?= (?<= (?> ) (*ACCEPT) (*FAIL) (*F) (*COMMIT) (*PRUNE) (*SKIP) (*THEN) (*MARK:x) (*:x) (*:) (*MARK) (*MARK:) (*PRUNE:x) (*SKIP:x)
 (*THEN:x) (*COMMIT:x) (*ACCEPT:x) (*F:x) (*FAIL:) (*accept) (*ACCEPT (*FOO) (* (?C) (?C0) (?C1) (?C255) (?C256) (?C"x") (?C'y''z') (?C{a}}b}) (?C`x`)
 (?C^x^) (?C%x%) (?C#x#) (?C$x$) (?C"x) (?C1 (?Cx) (*UTF) (*UCP) (*UTF8) (*UTF16) (*UTF32) (*CR) (*LF) (*CRLF) (*ANY) (*ANYCRLF) (*NUL) (*BSR_ANYCRLF)
 (*BSR_UNICODE) (*NO_JIT) (*NO_START_OPT) (*NO_AUTO_POSSESS) (*NO_DOTSTAR_ANCHOR) (*NOTEMPTY) (*NOTEMPTY_ATSTART) (*LIMIT_MATCH=10) (*LIMIT_DEPTH=1)
 (*LIMIT_HEAP=0) (*LIMIT_MATCH=) (*LIMIT_MATCH=99999999999) (*LIMIT_RECURSION=5) (*CASELESS_RESTRICT) (*TURKISH_CASING) * + ? {2} {1,} ?? *+ \Q \E \K
 \C ^ é (?i) (?x) (?#c) (*:\))""".split() + [" ", "(*MARK:a b)", '(?C"a\nb")'],
        ('',), ('',), True),
    "verb_names": (r"""(* (* (* ) ) ) : : ACCEPT COMMIT FAIL F MARK PRUNE SKIP THEN UTF UTF8 UCP CR LF CRLF ANY NUL ANYCRLF BSR_ANYCRLF BSR_UNICODE LIMIT_MATCH= LIMIT_HEAP=
 LIMIT_DEPTH= LIMIT_RECURSION= NO_JIT NO_AUTO_POSSESS NOTEMPTY NO_START_OPT CASELESS_RESTRICT TURKISH_CASING 1 0 42 4294967295 4294967296 x a + * {2}
 pla nla plb sr atomic positive_lookahead script_run napla \) \ ( (?: é""".split() + [" ", "\n"],
        ('', '(*'), ('', ')'), False),
    "quantifiers": (r"""a ( ) (?:b) \d [ab] \Q \E (?#c) { { { } } } , , 0 1 2 3 00 02 65535 65536 999999999999 + ? * -1 \{ | (?=b) \K ^ $ \b .""".split() + [" ", " ", "\t", "\n"],
        ('', 'a', 'a{', 'a{'), ('',), False),
    "code_points": (r"""a \x \x \x { { } } 0 1 41 7f 80 ff 100 d800 dfff e000 10ffff 110000 7fffffff 80000000 ffffffff 100000000 g G \o \o 7 8 9 12 101 377 400 777 4177777777
 \N{U+ \N{U+ \N \u \U \c \c A ? [ ] _ @ \0 \00 \1 \12 \89 \e \a - + [a (?i) (*UTF) (*UCP)""".split() + [" ", "\t"],
        ('',), ('',), False),
    "properties": (r"""\p \p \P \p{ \p{ \P{ \p{^ } } ^ = : _ - L Lu Ll L& LC Lm N Nd Xan Xwd Xps Xsp Xuc Any any Greek greek Grek Latin Latn script sc scx Script_Extensions
 scriptextensions bidi_class bidiclass bc AL L R NSM arabicletter Alphabetic Alpha alpha ASCII ahex Cased Uppercase Math Common Zyyy Han Hira Foo [ ]
 [^ a * {2}""".split() + [" ", " ", "\t"],
        ('', '\\p{', '\\p{'), ('', '}'), False),
    "options": (r"""(? (? (? (?^ ^ - - : : ) ) ) i m s x xx n J U a aD aS aW aP aT r D S W P T A b ( | (?#c) (?i) # . \d""".split() + [" ", "\n"],
        ('', '(?', '(?'), ('', '', ')'), False),
    "callouts": (r"""(?C (?C (?C ) ) 0 1 9 25 255 256 00 " " ' ' ` ` ^ ^ % % # # $ $ { } } }} a b ( \ \Q \E (?( ?=a + é""".split() + [" ", "\n"],
        ('', '(?C'), ('', ')'), False),
    "names": (r"""(?< (?< (?' (?P< (?P= (?P> (?& \k< \k' \k{ \g{ \g< \g' \g \k > > > ' ' } } ) ) ) ) n n n m 1 2 0 _ N é ß a1 n-1 +1 -1 - + (a) a ( (?| | (?J)
 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""".split() + [" "],
        ('', '(?<n>'), ('',), False),
    "conditions": (r"""(?( (?( (?( ) ) ) ) 1 2 0 +1 -1 +0 -0 01 < > <n> 'n' ' n R R1 R& R&n R0 R2 DEFINE DEFIN VERSION VERSION>= VERSION= >= = 10 10.4 . 4 999 10.451 ?= ?!
 ?<= ?<! ?* ?<* *pla: *nla: *plb: *napla: *sr: ?C1 ?C ?> ?: a b | | (a) (?<n>b) (?<R>b) (?<DEFINE>c) + {2} (""".split() + [" "],
        ('', '(?('), ('', '(a)', '(?<n>b)'), True),
    "captures_listed": (r"""(*scs: (*scs: (*scan_substring: (*scs (* ( ( ( ) ) ) ) 1 2 3 0 +1 -1 -2 +0 , , <n> 'n' <m> n a b | (a) (b) (?<n>b) (?| (?J) + * {2} ?? \K : (?=""".split() + [" "],
        ('(*scs:(', '', '(a)(*scs:(', '(a)(?<n>b)(*scs:('), ('',), True),
}


def module(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


# --- the texts --------------------------------------------------------------------------------------------------------------------

def edited(seeds, count, rng, longest=90):
    """`count` distinct texts, each a seed after one to three edits."""
    seeds = sorted({s for s in seeds if 0 < len(s) <= longest})
    pool = sorted({t for s in seeds for t in TOKEN.findall(s)})

    def one(text):
        t = TOKEN.findall(text)
        for _ in range(rng.choice((1, 1, 1, 2, 2, 3))):
            kind, i = rng.randrange(8), rng.randrange(len(t) + 1) if t else 0
            if kind == 1:
                t.insert(i, rng.choice(pool))
            elif kind == 4:
                other = TOKEN.findall(rng.choice(seeds))
                t = t[:i] + other[rng.randrange(len(other) + 1):]
            elif kind == 6:
                j = min(len(t), i + rng.randrange(1, 6))
                opened, closed = rng.choice(WRAPS)
                t[i:j] = [opened] + t[i:j] + [closed]
            elif kind == 5 and len(t) > 1:
                i = rng.randrange(len(t) - 1)
                t[i], t[i + 1] = t[i + 1], t[i]
            elif t and kind == 0:
                del t[min(i, len(t) - 1)]
            elif t and kind == 2:
                t[min(i, len(t) - 1)] = rng.choice(pool)
            elif t and kind == 3:
                t[i:i] = t[i:i + rng.randrange(1, 5)]
            elif t and kind == 7:
                del t[i:i + rng.randrange(1, 6)]
        return "".join(t)

    found, seen = [], set(seeds)
    while len(found) < count:
        text = one(rng.choice(seeds))
        if text and text not in seen and len(text) <= 2 * longest and "\r" not in text and "\0" not in text:
            seen.add(text)
            found.append(text)
    return found


def short(count, rng):
    """`count` distinct texts of one to seven pieces; half of them get the closing parentheses they lack."""
    found, seen = [], set()
    while len(found) < count:
        text = "".join(rng.choice(PIECES) for _ in range(rng.choice((1, 2, 3, 3, 4, 4, 5, 5, 6, 7))))
        if rng.random() < .5:
            text += ")" * max(0, text.count("(") - text.count(")") - text.count("\\("))
        if text not in seen:
            seen.add(text)
            found.append(text)
    return found


def narrow(count, rng, paired=False):
    """`count` distinct texts, from each alphabet of NARROW in turn; `paired`, each with the pieces of a second one."""
    found, seen, names = [], set(), list(NARROW)
    while len(found) < count:
        pieces, heads, tails, shut = NARROW[names[len(found) % len(names)]]
        if paired:
            pieces = pieces + NARROW[rng.choice(names)][0]
        text = rng.choice(heads) + "".join(rng.choice(pieces) for _ in range(rng.choice((1, 2, 2, 3, 3, 4, 4, 5, 6, 8))))
        text += ")" * (max(0, text.count("(") - text.count(")")) if shut else 0) + rng.choice(tails)
        if text not in seen:
            seen.add(text)
            found.append(text)
    return found


def made(kind, count, rng):
    """The kinds that need no pattern of PCRE2's."""
    return short(count, rng) if kind == "short" else narrow(count, rng, paired=kind == "paired")


# --- the two sides ----------------------------------------------------------------------------------------------------------------

def ask_pcre2(reader, tool, texts, mode, folder):
    """`ok` or the error code for each text. `mode`: a width option of pcre2test, `utf`, both, or nothing. A text is given in
    hexadecimal where the library reads bytes or UTF-8, so no character of it can end the pattern or begin a modifier. If
    pcre2test abandons a run, the rest is asked again behind the text that stopped it."""
    words = mode.split()
    width = [w for w in words if w.startswith("-")]
    modifier = b",utf" if "utf" in words else b""
    verdicts, rest = [], list(texts)
    while rest:
        lines = []
        for text in rest:
            lines += [b"/" + " ".join("%02x" % b for b in text.encode()).encode() + b"/hex" + modifier, b""]
        (folder / "in").write_bytes(b"\n".join(lines))
        (folder / "out").write_bytes(b"")
        subprocess.run([tool, "-q", *width, "in", "out"], cwd=folder, capture_output=True, timeout=3600)
        printed = (folder / "out").read_bytes()
        part = reader.read_verdicts(lines, printed.split(b"\n"))
        if len(part) != len(rest):
            raise SystemExit(f"error: {tool} {mode}: {len(rest)} texts written, {len(part)} read back")
        if b"run abandoned" in printed:
            part = part[:max(1, next((k for k, v in enumerate(part) if v["no_verdict_reason"] == "not_echoed"), len(part)))]
        verdicts += [str(v["code"] or v["verdict"]) for v in part]
        rest = rest[len(part):]
    return verdicts


def ask_parser(probe, texts, expected, folder, profile=None):
    """`ok` or `fail` for each text: regex_corpus_probe writes a row for a refusal and for a mismatch and none for the rest."""
    with (folder / "cases").open("w", encoding="utf-8") as out:
        for k, (text, want) in enumerate(zip(texts, expected)):
            out.write(json.dumps({"id": str(k), "pattern": text, "source": {"file": "random", "case_ref": None, "line_start": k, "line_end": k},
                                  "expected": {"parse": want}, "tags": []}) + "\n")
    run = subprocess.run([probe, "cases", "summary", "rows", *(["--profile", profile] if profile else [])], cwd=folder, capture_output=True, text=True)
    if run.returncode:
        raise SystemExit(f"error: the parser's probe ended with {run.returncode}: {run.stderr[-400:]}")
    executed = json.loads((folder / "summary").read_text())["cases_executed"]
    if executed != len(texts):
        raise SystemExit(f"error: {len(texts)} texts given to the parser, {executed} read")
    verdicts = list(expected)
    for line in (folder / "rows").read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        verdicts[int(row["id"])] = row["actual_parse"]
    return verdicts


# --- the judgement ----------------------------------------------------------------------------------------------------------------

NO_DIGIT = re.compile(r"(\\N\{U\+)[ \t]+\}")


def judge(text, no_utf, utf, default, relaxed, wide, digit=lambda: None):
    """(kind, is it a fault). `wide()` gives the second tool's verdicts and `digit()` the parser's on the text with a digit in every
    `\\N{U+ }`; each is asked only for a text that needs it."""
    if default == "ok" and relaxed != "ok":
        return "relaxed_narrower", True
    if (default == "ok") == ("ok" in (no_utf, utf)):
        return "agrees", False
    if default != "ok":
        if utf != "ok" and not text.isascii():
            return "bytes", False
        if utf == "ok" and NO_DIGIT.search(text) and digit() == "ok":
            return "no_digit", False
        return "refused", True
    others = wide()
    if "ok" in others:
        return "wide", False
    if {no_utf, utf, *others} == {"120"}:
        return "size", False
    if "(?{" in text:
        return "code", False
    return "accepted", True


def verb_compare(given):
    reader = module("normalize_pcre2_compile_oracle")
    thirty = module("pcre2_thirty_inputs")
    rng = random.Random(given.seed)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    tools = [str(Path(shutil.which(t) or t).resolve()) for t in (given.pcre2test, given.wide, given.probe)]
    with tempfile.TemporaryDirectory(dir=SCRATCH) as name:
        folder = Path(name)
        if given.kind == "edited":
            seeds = {p.decode("utf-8") for _, _, p, _ in thirty.cells(thirty.testdata()[1]) if _readable(p)}
            texts = edited(seeds, given.count, rng)
        else:
            texts = made(given.kind, given.count, rng)
        no_utf, utf = (ask_pcre2(reader, tools[0], texts, mode, folder) for mode in ("", "utf"))
        silent = sum(v == "none" for v in no_utf + utf)
        expected = ["ok" if "ok" in pair else "fail" for pair in zip(no_utf, utf)]
        default = ask_parser(tools[2], texts, expected, folder)
        relaxed = ask_parser(tools[2], texts, expected, folder, "relaxed")
        again = [k for k, want in enumerate(expected) if default[k] == "ok" and want != "ok"]
        second = dict(zip(again, zip(*(ask_pcre2(reader, tools[1], [texts[k] for k in again], mode, folder) for mode in WIDE)))) if again else {}
        blank = [k for k, want in enumerate(expected) if default[k] != "ok" and utf[k] == "ok" and NO_DIGIT.search(texts[k])]
        filled = dict(zip(blank, ask_parser(tools[2], [NO_DIGIT.sub(r"\g<1>0}", texts[k]) for k in blank], ["ok"] * len(blank), folder))) if blank else {}
    counts, faults = Counter(), []
    for k, text in enumerate(texts):
        kind, fault = judge(text, no_utf[k], utf[k], default[k], relaxed[k], lambda: second[k], lambda: filled.get(k))
        counts[kind] += 1
        if fault:
            faults.append((kind, no_utf[k], utf[k], text))
    for kind, a, b, text in sorted(faults, key=lambda f: (f[0], len(f[3])))[:given.show]:
        print(f"  {kind:17} {a:>4} {b:>4}  {ascii(text)[:160]}")
    if given.save:
        Path(given.save).write_text(json.dumps(faults, ensure_ascii=False, indent=0), encoding="utf-8")
    verdict = "FAIL" if faults or silent else "OK"
    print(f"REGEX-RANDOM-PATTERNS: {verdict} kind={given.kind} seed={given.seed} texts={len(texts)} compiles={expected.count('ok')} agrees={counts['agrees']} "
          f"bytes={counts['bytes']} wide={counts['wide']} code={counts['code']} size={counts['size']} no_digit={counts['no_digit']} no_verdict={silent} faults={len(faults)}")
    return 1 if verdict == "FAIL" else 0


def _readable(pattern):
    try:
        return bool(pattern.decode("utf-8"))
    except UnicodeDecodeError:
        return False


def self_test():
    bad = []

    def arm(name, got, want):
        if got != want:
            bad.append(f"{name}: {got!r}, wanted {want!r}")

    never = lambda: 1 / 0
    arm("both compile, accepted", judge("a", "ok", "ok", "ok", "ok", never), ("agrees", False))
    arm("one mode compiles, accepted", judge("a", "134", "ok", "ok", "ok", never), ("agrees", False))
    arm("both refuse, refused", judge("(", "114", "114", "fail", "fail", never), ("agrees", False))
    arm("refused and compiled", judge("(?-)", "ok", "ok", "fail", "fail", never), ("refused", True))
    arm("refused, UTF alone compiles", judge("\u00e9", "134", "ok", "fail", "ok", never), ("refused", True))
    arm("refused, the bytes alone compile", judge("[\u00e9-\u00e7]", "ok", "108", "fail", "fail", never), ("bytes", False))
    arm("refused, an ASCII text that only one mode compiles", judge("\\C", "ok", "136", "fail", "ok", never), ("refused", True))
    arm("refused, a code point with no digit and nothing else wrong", judge("a\\N{U+ }", "193", "ok", "fail", "fail", never, lambda: "ok"), ("no_digit", False))
    arm("refused, a code point with no digit and something else wrong", judge("a\\N{U+ }", "193", "ok", "fail", "fail", never, lambda: "fail"), ("refused", True))
    arm("refused, a code point that has its digit", judge("a\\N{U+ 1}", "193", "ok", "fail", "fail", never, lambda: "ok"), ("refused", True))
    arm("accepted, its compiled code is too large for every library", judge("((a{9}){9999}){9999}", "120", "120", "ok", "ok", lambda: ("120", "120")), ("size", False))
    arm("accepted, too large for one reading and wrong for another", judge("x", "120", "134", "ok", "ok", lambda: ("120",)), ("accepted", True))
    arm("accepted, another width compiles", judge("\\x{ffff}", "134", "173", "ok", "ok", lambda: ("134", "ok")), ("wide", False))
    arm("accepted, nothing compiles", judge("[A-[:foo:]]", "150", "150", "ok", "ok", lambda: ("150", "150")), ("accepted", True))
    arm("accepted, a code block", judge("a(?{1})", "111", "111", "ok", "ok", lambda: ("111",)), ("code", False))
    arm("relaxed refuses what the default accepts", judge("a", "ok", "ok", "ok", "fail", never), ("relaxed_narrower", True))
    one, two = (short(400, random.Random(7)) for _ in range(2))
    arm("the same seed, the same short texts", one == two and len(set(one)) == 400, True)
    arm("another seed, other texts", one == short(400, random.Random(8)), False)
    seeds = ["(a|b)+c", "[a-z]{2,3}", "(?<n>x)\\k<n>"]
    three, four = (edited(seeds, 400, random.Random(7)) for _ in range(2))
    arm("the same seed, the same edited texts", three == four and len(set(three)) == 400 and not set(three) & set(seeds), True)
    five, six = (narrow(400, random.Random(7)) for _ in range(2))
    arm("the same seed, the same narrow texts", five == six and len(set(five)) == 400, True)
    arm("a pair has other texts than its first alphabet", narrow(400, random.Random(7), paired=True) == five, False)
    framed = [NARROW[name] for name in NARROW] * 25
    arm("each construct writes its own", all(t.startswith(f[1]) and t.endswith(f[2]) for t, f in zip(five, framed)), True)
    arm("every token of a text is kept", all("".join(TOKEN.findall(t)) == t for t in one + three), True)
    for line in bad:
        print(f"  {line}")
    print(f"REGEX-RANDOM-PATTERNS-SELF-TEST: {'FAIL' if bad else 'OK'} arms=23 failed={len(bad)}")
    return 1 if bad else 0


def main():
    sys.dont_write_bytecode = True
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    verbs = ap.add_subparsers(dest="verb", required=True)
    c = verbs.add_parser("compare")
    c.add_argument("--probe", required=True, help="a regex_corpus_probe built from the parser to judge")
    c.add_argument("--pcre2test", required=True, help="the reference, an 8-bit pcre2test of the pinned release")
    c.add_argument("--wide", required=True, help="a pcre2test with the 8, 16 and 32-bit libraries, of that release or a newer one")
    c.add_argument("--kind", choices=("edited", "short", "narrow", "paired"), required=True)
    c.add_argument("--seed", type=int, default=1)
    c.add_argument("--count", type=int, default=20000)
    c.add_argument("--show", type=int, default=40, help="the faults to print, shortest first")
    c.add_argument("--save", help="write every fault to this file as JSON")
    verbs.add_parser("self-test")
    given = ap.parse_args()
    return self_test() if given.verb == "self-test" else verb_compare(given)


if __name__ == "__main__":
    sys.exit(main())
