#!/usr/bin/env python3
"""BOOK-STRAY-BACKTICKS: does a rendered book page show a backtick that should have been a code span's delimiter?

SV-CORPUS-GRAD.13c.2v.57 (2026-11-17, found while svpp release 1.0.21 was committed).

THE FINDING. A code span cannot hold a backtick run of its delimiter's length. `` `"`"` `` is three single runs: the
first two pair, and the third pairs with the next single backtick of the paragraph, so prose and code swap from there
on. A span that holds the paste token needs three backticks around it; a regular expression that excludes a backtick
needs two. A backslash does not help: inside a code span it is a character. `scripts/check_table_arity.sh` counts the
class inside tables, from the source. Outside a table nothing looked, and release 1.0.21's own documents (which are
about backticks) carried it into nine files before the commit hook refused two tables.

THE ORACLE IS THE RENDERED PAGE. Whatever the source looks like, a delimiter that found its partner is gone from the
page, and one that did not is printed. So: every literal backtick in a page's `<main>`, outside `<code>`, `<pre>`,
`<script>` and `<style>`, is a delimiter that failed. No model of the markdown rules is involved.

WHAT IT DOES. Reads each page (`print.html`, `404.html` and `toc.html` are left out: the first repeats every page) and
prints, for a page with at least one, its count and the text around the first; then one line:
  BOOK-STRAY-BACKTICKS: book=DIR pages=N backticks_outside_code=N pages_with_one=N
A page with no `<main>` is REFUSED: a count over nothing is not a zero.

WHAT IT DOES NOT SAY. Where in the source the span opened. The backtick the page prints is where the pairing ran out,
which is at or after the span that could not hold its content; read the paragraph from its start.

USAGE (from the repository root)
  book_stray_backticks.py --book docs/<book>-html [--max N]     # exit 1 when the count is over N (default 0)
  book_stray_backticks.py PAGE.html [PAGE.html ...] [--max N]
  book_stray_backticks.py --self-test

EXIT 0 the count is at or under --max; 1 it is over; 2 no page, a page with no <main>, or a usage error.
"""
import glob
import os
import sys
from html.parser import HTMLParser

OUTSIDE = ("code", "pre", "script", "style")
LEFT_OUT = ("print.html", "404.html", "toc.html")


class Page(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.in_main = 0
        self.saw_main = False
        self.skipping = 0
        self.hits = []

    def handle_starttag(self, tag, attrs):
        if tag == "main":
            self.in_main += 1
            self.saw_main = True
        elif tag in OUTSIDE:
            self.skipping += 1

    def handle_endtag(self, tag):
        if tag == "main" and self.in_main:
            self.in_main -= 1
        elif tag in OUTSIDE and self.skipping:
            self.skipping -= 1

    def handle_data(self, data):
        if not self.in_main or self.skipping:
            return
        at = data.find("`")
        while at != -1:
            self.hits.append(" ".join(data[max(0, at - 50):at + 40].split()))
            at = data.find("`", at + 1)


def stray(html_text):
    """(the text around each backtick the page prints outside code, whether the page has a <main>)."""
    page = Page()
    page.feed(html_text)
    page.close()
    return page.hits, page.saw_main


def self_test():
    passed = failed = 0

    def check(name, got, want):
        nonlocal passed, failed
        ok = got == want
        passed += ok
        failed += not ok
        print(f"  {'PASS' if ok else 'FAIL'}  {name}" + ("" if ok else f": got {got!r}, wanted {want!r}"))

    count = lambda body: len(stray(f"<html><body><main>{body}</main></body></html>")[0])
    check("a span that found its partner prints no backtick", count("<p>the <code>`define</code> word</p>"), 0)
    check("a delimiter that found none is printed", count("<p>the string <code>\"</code>\"` is</p>"), 1)
    check("a fenced block is code", count("<pre><code>`define A `B\n</code></pre>"), 0)
    check("a character reference is a backtick", count("<p>a &#96; and a &#x60;</p>"), 2)
    check("a script and a style are no text", count("<script>var a = `x`;</script><style>a::before{content:'`'}</style>"), 0)
    check("text outside <main> is not the page's", len(stray("<html><body><nav>`</nav><main><p>x</p></main></body></html>")[0]), 0)
    check("a page with no <main> says so", stray("<html><body><p>`</p></body></html>"), ([], False))
    check("code inside emphasis inside a paragraph", count("<p><em>the <code>``</code> token</em> and ``</p>"), 2)
    print(f"BOOK-STRAY-BACKTICKS-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    limit, book, pages = 0, None, []
    args = list(argv)
    while args:
        arg = args.pop(0)
        if arg == "--max" and args:
            limit = int(args.pop(0))
        elif arg == "--book" and args:
            book = args.pop(0)
        elif arg.startswith("--"):
            print(__doc__, file=sys.stderr)
            return 2
        else:
            pages.append(arg)
    if book:
        pages += sorted(p for p in glob.glob(os.path.join(book, "*.html")) if os.path.basename(p) not in LEFT_OUT)
    if not pages:
        print("book_stray_backticks: no page to read: a count over nothing is not a zero", file=sys.stderr)
        return 2
    total = with_one = 0
    for path in pages:
        try:
            hits, has_main = stray(open(path, encoding="utf-8").read())
        except OSError as error:
            print(f"book_stray_backticks: {error}", file=sys.stderr)
            return 2
        if not has_main:
            print(f"book_stray_backticks: {path} has no <main>: it is not a page of a rendered book", file=sys.stderr)
            return 2
        if hits:
            with_one += 1
            total += len(hits)
            print(f"  {path}: {len(hits)}  …{hits[0]}…")
    print(f"BOOK-STRAY-BACKTICKS: book={book or '-'} pages={len(pages)} backticks_outside_code={total} pages_with_one={with_one}")
    return 0 if total <= limit else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
