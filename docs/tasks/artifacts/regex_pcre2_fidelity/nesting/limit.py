#!/usr/bin/env python3
"""limit.py PROBE [PROFILE]: the limit on open groups, a built regex parser beside PCRE2 (ledger REGEX-0170).

PCRE2 compiles a pattern while at most 250 groups are open (PARENS_NEST_LIMIT, error 119 above it). Each construct that
opens a group is written 249, 250 and 251 times inside itself, and 100 times; each inner text stands inside 248 to 251
plain groups. `pcre2test` is asked with `parens_nest_limit=250`: its own default is 220, the library's is 250.
PROBE is a `parseability_probe` (target debug or release), PROFILE `regex_default` (default) or `relaxed`.
Prints the rows that differ, then one line of totals; exit 0 when none differs. Scratch under `rust/target/`."""
import collections
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../.."))
ORACLE = os.environ.get("PCRE2TEST", ROOT + "/rust/target/routed_in_5/pcre2_1047_build/pcre2test")
LIMIT = 250
FORMS = [
    ('(',')'), ('(?:',')'), ('(?>',')'), ('(*atomic:',')'), ('(?<a%d>',')'), ('(?P<a%d>',')'), ("(?'a%d'",')'),
    ('(?=',')'), ('(?!',')'), ('(?<=',')'), ('(?<!',')'), ('(?*',')'), ('(?<*',')'), ('(*pla:',')'), ('(*nla:',')'),
    ('(*plb:',')'), ('(*nlb:',')'), ('(*napla:',')'), ('(*naplb:',')'), ('(*scs:(1)',')'), ('(*sr:',')'),
    ('(*asr:',')'), ('(?|',')'), ('(?i:',')'), ('(?x:',')'), ('(?^:',')'), ('(?^x:',')'), ('(?(1)',')'),
    ('(?(DEFINE)',')'), ('(?(R)',')'), ('(?(VERSION>=10)',')'), ('(?(?=a)',')'), ('(?(?!a)',')'), ('(?(?<=a)',')'),
    ('(?(?<!a)',')'), ('(?(*pla:a)',')'), ('(?(*plb:a)',')'), ('(?(?C1)(?=a)',')'), ('(\\Q)\\E',')'), ('((?#\\)',')'),
    ('([)]',')'), ('(\\)',')'), ('((?i)',')'), ('((?x)#)\n',')'), ('(a|',')'), ('(|',')'), ('(a',')*'),
    ('((?:b)',')'), ('(?=(?=b)',')'),
]
INNER = [
    'a', '()', '(?:)', '(?i)a', '(?#c)a', '(?(?=a)b)', '(?(1)b)', '(?=)', '(?<=a)', '[(]', '\\(', '(?|a)', '(*sr:a)',
    '(*scs:(1)a)', '(*ACCEPT)', '(*:n)', '(?C1)', '(?R)', '(?1)', '(?P=z)', '(?P>z)', '\\g{1}', '(?(DEFINE)a)',
    '(?[[a]])', '(?(*plb:a)b)', '(?(?=(a))b)', '(?(?=())b)', '(?i:a)', '(?^)a', '(?:a)(?:b)', '(?#(((()a',
    '\\Q(((\\Ea', '(?x)#((\n', '(?(?C1)(?=a)b)',
]


def texts():
    for opening, closing in FORMS:
        for n in (100, LIMIT - 1, LIMIT, LIMIT + 1):
            opened = "".join(opening % k if "%d" in opening else opening for k in range(n))
            yield "%s x%d" % (opening, n), "(?<z>a)" + opened + "a" + closing * n
    for inner in INNER:
        for n in range(LIMIT - 2, LIMIT + 2):
            yield "( x%d %s" % (n, inner), "(?<z>a)" + "(" * n + inner + ")" * n


def main():
    probe = os.path.abspath(sys.argv[1])
    profile = sys.argv[2] if len(sys.argv) > 2 else "regex_default"
    work = ROOT + "/rust/target/regex_nesting_limit/%d/" % os.getpid()
    os.makedirs(work)

    def one(item):
        i, (name, text) = item
        path = work + str(i)
        with open(path + ".pc", "wb") as f:
            f.write(b"/" + text.encode().hex().encode() + b"/hex,parens_nest_limit=%d\n" % LIMIT)
        out = subprocess.run([ORACLE, "-q", path + ".pc"], capture_output=True).stdout.decode("latin-1")
        want = out.split("error ")[1].split(" ")[0] if "Failed: error" in out else "ok"
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        run = subprocess.run([probe, "--parse", "regex", path, "--profile", profile], capture_output=True, text=True)
        said = run.stdout + run.stderr
        got = "ok" if "parse_full passed" in said else "refused" if "parse_full rejected" in said else "??"
        return name, want, got

    differ = total = 0
    codes = collections.Counter()
    with ThreadPoolExecutor(4) as pool:
        for name, want, got in pool.map(one, enumerate(texts())):
            total += 1
            codes[want] += 1
            if got == "??" or (want == "ok") != (got == "ok"):
                differ += 1
                print("DIFFERS  %-34r pcre2=%-4s pgen=%s" % (name, want, got))
    print("REGEX-NESTING-LIMIT: profile=%s texts=%d differ=%d pcre2=%s" % (profile, total, differ, dict(codes)))
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main())
