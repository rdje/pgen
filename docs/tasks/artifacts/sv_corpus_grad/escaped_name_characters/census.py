#!/usr/bin/env python3
"""census.py [DIR ...]: which characters outside `!` to `~` the corpus holds in an escaped name (ledger SVPP-0074).

1800-2017 5.6.1 and 1364-2005 3.7.1: an escaped identifier starts with a backslash and holds "any of the printable ASCII
characters ... (the decimal values 33 through 126)"; white space ends it. This reads the bytes of every source file under
`stimuli/sv` (or the given directories), outside strings and comments, and prints each name that holds another byte, with
its file and line, then the totals. A backslash before a line end is a continued line and begins no name.
It reads and writes nothing else. Exit 0."""
import collections
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../.."))
DIRS = sys.argv[1:] or [os.path.join(ROOT, "stimuli/sv")]
# order matters: what comes first at a place is what is there
TOKEN = re.compile(rb'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|\\(?=[ \t\r\n\f]|$)|\\([^ \t\r\n\f]+)', re.S)

files = names = 0
found = []
codes = collections.Counter()
for base in DIRS:
    for folder, _, entries in os.walk(base):
        for entry in sorted(entries):
            if not entry.endswith((".sv", ".svh", ".v", ".vh")):
                continue
            path = os.path.join(folder, entry)
            if not os.path.isfile(path):
                continue
            with open(path, "rb") as handle:
                data = handle.read()
            files += 1
            for token in TOKEN.finditer(data):
                if token.group(1) is None:
                    continue
                names += 1
                other = [byte for byte in token.group(1) if not 33 <= byte <= 126]
                if other:
                    codes.update(set(other))
                    line = data.count(b"\n", 0, token.start()) + 1
                    found.append((os.path.relpath(path, ROOT), line, token.group(0)[:60]))
for path, line, name in found:
    print("%s:%d: %r" % (path, line, name))
print("ESCAPED-NAME-CHARACTERS: files=%d escaped_names=%d with_another_character=%d files_with=%d bytes=%s" % (
    files, names, len(found), len({f for f, _, _ in found}), {"0x%02x" % k: v for k, v in sorted(codes.items())}))
