#!/usr/bin/env python3
"""Does any text on disk hold the one shape on which release 1.0.19's reader and the grammar ended a conditional keyword
differently: the keyword directly followed by a character outside ASCII? The two word classes agree on every ASCII
character, so a byte above 0x7F right after the keyword is necessary for a difference. Read on bytes, in any encoding.

argv: <name>=<file list> ... (one path per line, relative to the repository root) or <name>=<directory>/ (its .sv and .svh)."""
import pathlib
import re
import sys

PATTERN = re.compile(rb"`(?:ifdef|ifndef|elsif|else|endif)([\x80-\xff])")
for arg in sys.argv[1:]:
    name, _, where = arg.partition("=")
    if where.endswith("/"):
        paths = sorted(str(p) for p in pathlib.Path(where).iterdir() if p.suffix in (".sv", ".svh"))
    else:
        paths = [line for line in pathlib.Path(where).read_text().splitlines() if line.strip()]
    files = sites = unread = 0
    first = []
    for path in paths:
        try:
            data = pathlib.Path(path).read_bytes()
        except OSError:
            unread += 1
            continue
        files += 1
        for match in PATTERN.finditer(data):
            sites += 1
            if len(first) < 5:
                first.append(f"{path}@{match.start()}")
    print(f"KEYWORD-THEN-NON-ASCII: {name} files={files} unread={unread} sites={sites}", *first)
