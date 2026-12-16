#!/usr/bin/env python3
"""scripts/mdbook_out_links.py - a link that leaves its book leads somewhere on the published site too.

BOOK-PARAGRAPH-SHAPE.3 (b), 2026-12-16. The books are written in the repository, and a page links to a contract, a task
or another book by its relative path: right on GitHub and in an editor. The site (scripts/build_books_site.py) holds the
rendered books alone, so 254 such links of the eleven books led to a missing page (`contracts/....html`, 404). The sources
keep their relative links. This mdBook preprocessor rewrites them when a book is built:

    [preprocessor.out-links]
    command = "python3 -I ../../scripts/mdbook_out_links.py"
    after = ["links", "derived-blocks"]

THE READING of a relative link `[text](TARGET#anchor)`, outside code:
  1. TARGET is a chapter of this book, or another file under its `src/`: left as it is, mdBook resolves it.
  2. TARGET is a chapter of another book, or a document that a chapter of some book includes whole (the preprocessor's
     contract is one): that chapter's address on the site.
  3. TARGET is any other tracked file or directory: its address in the repository on the published branch.
  4. TARGET is nothing: the build FAILS, and the message names the page and the link. A file that Git does not track counts as
     nothing: nobody who reads the site can open it.
A link is read from the chapter's own directory first, then from the directory of each document the chapter includes: an
included document's links are written for the place where the document stands.

The repository's address and branch come from the book's `git-repository-url` and `edit-url-template`; the site's address is the
one GitHub gives that repository (`https://OWNER.github.io/NAME/`), each book under its directory's name.

VERBS
  (none)        the mdBook protocol: [context, book] as JSON on stdin, the book on stdout; `supports RENDERER` answers yes.
  check         every book (docs/*/book.toml) registers this preprocessor, and no link of any chapter leads nowhere.
  rendered      every link of every built page (docs/NAME-html, or `rendered DIR` for DIR/NAME) leads to a page that is there and
                to an anchor that the page holds, across the books too. An anchor exists only once a page is rendered, so no
                reading of the sources can ask this. A link into the repository is not followed. An anchor of a page that holds
                the notice of a derived block that could not render on this host is not judged, and is counted.
  --self-test   each reading and each refusal on a throwaway repository under rust/target.

EXIT 0 ok; 1 a link leads nowhere, or a book does not register the preprocessor; 2 refused (an unreadable input or verb).
"""
import html
import io
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TABLE = "[preprocessor.out-links]"
COMMAND = 'command = "python3 -I ../../scripts/mdbook_out_links.py"'
ORDER = 'after = ["links", "derived-blocks"]'
FENCE = re.compile(r"^\s{0,3}(?:> ?)*\s{0,3}(`{3,}(?=[^`]*$)|~{3,})")
CODE_SPAN = re.compile(r"(?<!`)(`+)(?!`)(?:(?!\n[ \t]*\n).)*?(?<!`)\1(?!`)", re.S)
COMMENT = re.compile(r"<!--.*?-->", re.S)
INLINE = re.compile(r"(\]\(\s*<?)([^()\s<>]+(?:\([^()\s]*\)[^()\s<>]*)*)(>?(?:\s+(?:\"[^\"]*\"|'[^']*'))?\s*\))")
REFERENCE = re.compile(r"^(\s{0,3}\[[^\]\n]+\]:\s+<?)([^\s<>]+)(.*)$", re.M)
ABSOLUTE = re.compile(r"^(?:[A-Za-z][A-Za-z0-9+.-]*:|//)")
INCLUDE = re.compile(r"^\{\{#include ([^}:\s]+)\}\}\s*$", re.M)


class Refusal(Exception):
    pass


class Tree:
    """The repository as the links see it: what Git tracks, the books with their chapters, the documents chapters include."""

    def __init__(self, root):
        self.root = Path(root).resolve()
        try:
            listed = subprocess.run(["git", "-C", str(self.root), "ls-files", "-z", "--cached"], capture_output=True, check=True).stdout
        except (OSError, subprocess.CalledProcessError) as error:
            raise Refusal(f"cannot list the files Git tracks under {self.root}: {error}")
        self.files = {name.decode("utf-8", "surrogateescape") for name in listed.split(b"\0") if name}
        self.directories = {""}
        for name in self.files:
            while "/" in name:
                name = name.rsplit("/", 1)[0]
                if name in self.directories:
                    break
                self.directories.add(name)
        self.books = sorted(t.split("/")[1] for t in self.files if re.fullmatch(r"docs/[^/]+/book\.toml", t))
        if not self.books:
            raise Refusal(f"no docs/*/book.toml is tracked under {self.root}")
        self.chapters, self.included = {}, {}
        for book in self.books:
            summary = self.read(f"docs/{book}/src/SUMMARY.md")
            for _a, target, _b in INLINE.findall(outside_code(summary)):
                page = os.path.normpath(f"docs/{book}/src/{target.partition('#')[0]}")
                self.chapters[page] = book
                for document in self.includes(page):
                    self.included.setdefault(document, page)
        toml = self.read(f"docs/{self.books[0]}/book.toml")
        url = re.search(r'^git-repository-url\s*=\s*"(https://github\.com/([^/"]+)/([^/"]+?))/?"', toml, re.M)
        branch = re.search(r'^edit-url-template\s*=\s*"https://github\.com/[^/"]+/[^/"]+/edit/([^/"]+)/', toml, re.M)
        if not url or not branch:
            raise Refusal(f"docs/{self.books[0]}/book.toml names no GitHub git-repository-url, or no branch in edit-url-template")
        self.repository, self.branch = url.group(1), branch.group(1)
        self.site = f"https://{url.group(2)}.github.io/{url.group(3)}"

    def read(self, path):
        try:
            return (self.root / path).read_text(encoding="utf-8")
        except OSError as error:
            raise Refusal(f"cannot read {path}: {error}")

    def includes(self, page):
        """The documents outside its book that a chapter includes whole."""
        try:
            text = (self.root / page).read_text(encoding="utf-8")
        except OSError:
            return []
        here = os.path.dirname(page)
        return [p for p in (os.path.normpath(os.path.join(here, t)) for t in INCLUDE.findall(text)) if p in self.files]

    def page_address(self, page):
        book = self.chapters[page]
        name = os.path.relpath(page, f"docs/{book}/src")
        directory, leaf = os.path.split(name)
        leaf = "index.html" if leaf.lower() == "readme.md" else re.sub(r"\.md$", ".html", leaf)
        return f"{self.site}/{book}/" + (f"{directory}/" if directory else "") + leaf

    def resolve(self, page, target):
        """TARGET as PAGE should carry it, or None when it leads nowhere."""
        path, mark, anchor = target.partition("#")
        book = self.chapters.get(page) or page.split("/")[1]
        source = f"docs/{book}/src"
        for base in [os.path.dirname(page)] + sorted({os.path.dirname(d) for d in self.includes(page)}):
            found = os.path.normpath(os.path.join(base, path))
            if found.startswith(".."):
                continue
            found = "" if found == "." else found
            if found == source or found.startswith(source + "/"):
                chapter = re.sub(r"\.html$", ".md", found)
                if chapter in self.chapters or (found in self.files and not found.endswith(".md")):
                    return os.path.relpath(found, os.path.dirname(page)) + mark + anchor
            found = self.included.get(found, found)
            if found in self.chapters:
                return self.page_address(found) + mark + anchor
            if found in self.files:
                return f"{self.repository}/blob/{self.branch}/{found}{mark}{anchor}"
            if found in self.directories:
                return f"{self.repository}/tree/{self.branch}/{found}".rstrip("/") + mark + anchor
        return None


def outside_code(text):
    """TEXT with each character of a fenced block, a code span or a comment replaced by a blank: same length, same lines."""
    lines, fence = text.split("\n"), None
    for at, line in enumerate(lines):
        mark = FENCE.match(line)
        if fence is None and mark:
            fence = mark.group(1)
        elif fence is not None:
            if mark and mark.group(1)[0] == fence[0] and len(mark.group(1)) >= len(fence) and not line[mark.end():].strip():
                fence = None
        else:
            continue
        lines[at] = " " * len(line)
    blank = lambda match: re.sub(r"[^\n]", " ", match.group(0))
    return COMMENT.sub(blank, CODE_SPAN.sub(blank, "\n".join(lines)))


def rewrite(tree, page, text):
    """(the text with each link that leaves the book rewritten, the links that lead nowhere)"""
    readable, changes, dead = outside_code(text), [], []
    for match in list(INLINE.finditer(readable)) + list(REFERENCE.finditer(readable)):
        target = match.group(2)
        if ABSOLUTE.match(target) or target.startswith("#"):
            continue
        found = tree.resolve(page, target)
        if found is None:
            dead.append(target)
        elif found != target:
            changes.append((match.start(2), match.end(2), found))
    for start, end, found in sorted(changes, reverse=True):
        text = text[:start] + found + text[end:]
    return text, dead


def chapters_of(items):
    for item in items:
        chapter = item.get("Chapter") if isinstance(item, dict) else None
        if chapter:
            yield chapter
            yield from chapters_of(chapter.get("sub_items") or [])


def preprocess(stream_in, stream_out, root=None):
    context, book = json.load(stream_in)
    tree = Tree(root or ROOT)
    source = Path(context.get("root") or ".") / (((context.get("config") or {}).get("book") or {}).get("src") or "src")
    dead = []
    for chapter in chapters_of(book.get("items", book.get("sections", []))):
        where = chapter.get("source_path") or chapter.get("path")
        if not where:
            continue
        page = os.path.relpath((source / where).resolve(), tree.root)
        chapter["content"], nowhere = rewrite(tree, page, chapter.get("content") or "")
        dead.extend((page, target) for target in nowhere)
    for page, target in dead:
        print(f"out-links: ERROR: {page}: the link `{target}` leads to no chapter and no file that Git tracks", file=sys.stderr)
    if dead:
        return 1
    json.dump(book, stream_out)
    return 0


def check(root=None, out=sys.stdout):
    tree = Tree(root or ROOT)
    faults, links = [], 0
    for book in tree.books:
        section = tree.read(f"docs/{book}/book.toml").partition(TABLE)[2].split("\n[", 1)[0].split("\n")
        if COMMAND not in section or ORDER not in section:
            faults.append(f"docs/{book}/book.toml does not register the preprocessor ({TABLE}, its command and its order)")
    for page in sorted(tree.chapters):
        if page not in tree.files:
            faults.append(f"{page}: a SUMMARY.md lists it and Git does not track it")
            continue
        text = INCLUDE.sub(lambda m: tree.read(os.path.normpath(os.path.join(os.path.dirname(page), m.group(1)))), tree.read(page))
        after, dead = rewrite(tree, page, text)
        links += sum(1 for a, b in zip(text.split("\n"), after.split("\n")) if a != b)
        faults += [f"{page}: the link `{target}` leads to no chapter and no file that Git tracks" for target in dead]
    for fault in faults:
        print(f"out-links: {fault}", file=out)
    print(f"OUT-LINKS: books={len(tree.books)} chapters={len(tree.chapters)} lines_rewritten={links} faults={len(faults)}", file=out)
    return 1 if faults else 0


HREF = re.compile(r'<a href="([^"]+)"')
IDENTIFIER = re.compile(r'\bid="([^"]+)"')
# the words scripts/mdbook_derived_blocks.py puts where a block could not render: on a host without the debug generator a
# grammar reference holds them in place of its rules, and each rule's anchor is missing for that reason alone
NOTICE = "Not rendered in this build."


def rendered(directory=None, root=None, out=sys.stdout):
    """Every link of the built books: the page is there, and so is the anchor. DIRECTORY holds the books by name (the site's
    layout); without it each book is docs/NAME-html, where its own gate builds it."""
    tree = Tree(root or ROOT)
    place = {b: (Path(directory) / b if directory else tree.root / "docs" / f"{b}-html").resolve() for b in tree.books}
    for book, where in place.items():
        if not (where / "index.html").is_file():
            raise Refusal(f"{book}: no built book at {where}: build it first (make -C rust SHELL=/bin/bash mdbook_docs_gate)")
    identifiers, partial, faults, links, unjudged = {}, set(), [], 0, 0
    for book, where in place.items():
        for page in sorted(where.rglob("*.html")):
            if page.name in ("print.html", "404.html", "toc.html"):
                continue
            for href in HREF.findall(page.read_text(encoding="utf-8")):
                link = html.unescape(href)
                if link.startswith(tree.site + "/"):
                    other, _mark, rest = link[len(tree.site) + 1:].partition("/")
                    target, _mark, anchor = rest.partition("#")
                    found = place[other] / target if other in place else None
                elif ABSOLUTE.match(link):
                    continue
                else:
                    target, _mark, anchor = link.partition("#")
                    found = page.parent / target if target else page
                links += 1
                if found is not None and found.is_dir():
                    found = found / "index.html"
                if found is None or not found.is_file():
                    faults.append(f"{book}/{page.relative_to(where)}: the link `{link}` names no built page")
                elif anchor and found.suffix == ".html":
                    if found not in identifiers:
                        text = found.read_text(encoding="utf-8")
                        identifiers[found] = {html.unescape(i) for i in IDENTIFIER.findall(text)}
                        if NOTICE in text:
                            partial.add(found)
                    if anchor not in identifiers[found] and found in partial:
                        unjudged += 1
                    elif anchor not in identifiers[found]:
                        faults.append(f"{book}/{page.relative_to(where)}: the link `{link}` names an anchor that the page does not hold")
    for fault in faults:
        print(f"out-links: {fault}", file=out)
    print(f"OUT-LINKS-RENDERED: books={len(place)} links={links} faults={len(faults)} not_judged={unjudged}", file=out)
    return 1 if faults or not links else 0


def self_test():
    base = ROOT / "rust" / "target" / f"mdbook_out_links_self_test.{os.getpid()}"
    shutil.rmtree(base, ignore_errors=True)
    toml = ('[book]\ntitle = "T"\n[output.html]\ngit-repository-url = "https://github.com/o/r"\n'
            f'edit-url-template = "https://github.com/o/r/edit/main/{{path}}"\n{TABLE}\n{COMMAND}\n{ORDER}\n')
    files = {"docs/a/book.toml": toml, "docs/b/book.toml": toml, "docs/a/src/SUMMARY.md": "- [One](one.md)\n- [Two](sub/two.md)\n",
             "docs/b/src/SUMMARY.md": "- [Intro](README.md)\n- [C](contract.md)\n", "docs/a/src/one.md": "x\n", "docs/a/src/sub/two.md": "y\n",
             "docs/a/src/pic.svg": "<svg/>\n", "docs/b/src/README.md": "z\n", "docs/b/src/contract.md": "{{#include ../../contracts/C.md}}\n",
             "docs/contracts/C.md": "[t](../tasks/T.md) [one](../a/src/one.md)\n", "docs/contracts/D.md": "d\n", "docs/tasks/T.md": "t\n", "README.md": "r\n"}
    results = []

    def arm(title, got, want):
        results.append(got == want)
        print(f"  {'PASS' if got == want else 'FAIL'}  {title}" + ("" if got == want else f": got {got!r}, wanted {want!r}"))

    try:
        for name, text in files.items():
            (base / name).parent.mkdir(parents=True, exist_ok=True)
            (base / name).write_text(text, encoding="utf-8")
        for argv in (["init", "-q"], ["add", "-A"]):
            subprocess.run(["git", "-C", str(base)] + argv, check=True, capture_output=True)
        (base / "docs/tasks/untracked.md").write_text("u\n", encoding="utf-8")
        tree, one = Tree(base), "docs/a/src/one.md"
        read = lambda text, page=one: rewrite(tree, page, text)
        arm("a chapter of the same book is left alone", read("[t](sub/two.md#x)"), ("[t](sub/two.md#x)", []))
        arm("a rendered name of a chapter of the same book is left alone", read("[t](sub/two.html)"), ("[t](sub/two.html)", []))
        arm("a picture of the same book is left alone", read("![p](pic.svg)"), ("![p](pic.svg)", []))
        arm("an address and an anchor are left alone", read("[t](https://x.y/z.md) [u](#here)"), ("[t](https://x.y/z.md) [u](#here)", []))
        arm("another book's chapter: the site", read("[t](../../b/src/README.md#s)")[0], "[t](https://o.github.io/r/b/index.html#s)")
        arm("a document that a book includes: that chapter", read("[t](../../contracts/C.md#s)")[0], "[t](https://o.github.io/r/b/contract.html#s)")
        arm("any other tracked file: the repository", read('[t](../../contracts/D.md#s "a title")')[0], '[t](https://github.com/o/r/blob/main/docs/contracts/D.md#s "a title")')
        arm("a directory: the repository's tree", read("[t](../../tasks/)")[0], "[t](https://github.com/o/r/tree/main/docs/tasks)")
        arm("a reference definition", read("[t]: ../../../README.md\n")[0], "[t]: https://github.com/o/r/blob/main/README.md\n")
        arm("an included document's links are read from where it stands", read(files["docs/contracts/C.md"], "docs/b/src/contract.md")[0],
            "[t](https://github.com/o/r/blob/main/docs/tasks/T.md) [one](https://o.github.io/r/a/one.html)\n")
        arm("code is no link", read("`[t](no.md)`\n```\n[t](no.md)\n```\n<!-- [t](no.md) -->")[1], [])
        arm("RED: a file that is not there", read("[t](../../contracts/E.md)")[1], ["../../contracts/E.md"])
        arm("RED: a file Git does not track", read("[t](../../tasks/untracked.md)")[1], ["../../tasks/untracked.md"])
        arm("RED: a path above the repository", read("[t](../../../../x.md)")[1], ["../../../../x.md"])
        arm("RED: a page of this book that no SUMMARY lists", read("[t](three.md)")[1], ["three.md"])
        book = lambda text: io.StringIO(json.dumps([{"root": str(base / "docs/a"), "config": {"book": {"src": "src"}}},
                                                    {"items": [{"Chapter": {"path": "one.md", "source_path": "one.md", "content": text, "sub_items": []}}]}]))
        out = io.StringIO()
        arm("the protocol: a good book is written", (preprocess(book("[t](../../contracts/D.md)"), out, base), "blob/main/docs/contracts/D.md" in out.getvalue()), (0, True))
        out, kept, sys.stderr = io.StringIO(), sys.stderr, io.StringIO()
        try:
            code = preprocess(book("[t](gone.md)"), out, base)
        finally:
            said, sys.stderr = sys.stderr.getvalue(), kept
        arm("RED: the protocol: a dead link stops the build and is named", (code, out.getvalue(), "docs/a/src/one.md: the link `gone.md`" in said), (1, "", True))
        arm("check: the throwaway books hold", check(base, io.StringIO()), 0)
        pages = {"a/index.html": '<h1 id="top">', "a/one.html": '<a href="index.html#top"> <a href="https://o.github.io/r/b/contract.html#known">',
                 "b/index.html": '<a href="https://x.y/">', "b/contract.html": '<h2 id="known">'}
        for name, text in pages.items():
            (base / "site" / name).parent.mkdir(parents=True, exist_ok=True)
            (base / "site" / name).write_text(text, encoding="utf-8")

        def built(name, text):
            (base / "site" / name).write_text(text, encoding="utf-8")
            said = io.StringIO()
            code = rendered(base / "site", base, said)
            (base / "site" / name).write_text(pages[name], encoding="utf-8")
            return code, said.getvalue().split("\n")[0]

        arm("rendered: each page and anchor is there", built("a/one.html", pages["a/one.html"]), (0, "OUT-LINKS-RENDERED: books=2 links=2 faults=0 not_judged=0"))
        arm("rendered: an anchor of a page whose derived block could not render here is counted, not judged",
            built("b/contract.html", f"<p>{NOTICE}</p>"), (0, "OUT-LINKS-RENDERED: books=2 links=2 faults=0 not_judged=1"))
        arm("the notice's words are the ones the derived-block script writes", NOTICE in (ROOT / "scripts/mdbook_derived_blocks.py").read_text(encoding="utf-8"), True)
        arm("RED: rendered: an anchor that its page does not hold", built("a/one.html", '<a href="index.html#gone">'),
            (1, "out-links: a/one.html: the link `index.html#gone` names an anchor that the page does not hold"))
        arm("RED: rendered: an anchor of another book", built("b/contract.html", '<h2 id="renamed">'),
            (1, "out-links: a/one.html: the link `https://o.github.io/r/b/contract.html#known` names an anchor that the page does not hold"))
        arm("RED: rendered: a page that is not built", built("a/one.html", '<a href="../contracts/C.html">'),
            (1, "out-links: a/one.html: the link `../contracts/C.html` names no built page"))
        (base / "site/b/index.html").unlink()
        try:
            refused = rendered(base / "site", base, io.StringIO())
        except Refusal as error:
            refused = "no built book" in str(error)
        arm("RED: rendered: a book that is not built is refused, never skipped", refused, True)
        (base / "docs/b/book.toml").write_text(toml.replace(ORDER, ""), encoding="utf-8")
        arm("RED: check: a book that does not register it", check(base, io.StringIO()), 1)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print(f"OUT-LINKS-SELF-TEST: pass={sum(results)} fail={len(results) - sum(results)}")
    return 0 if results and all(results) else 1


def main(argv):
    try:
        if not argv:
            return preprocess(sys.stdin, sys.stdout)
        if argv[0] == "supports":
            return 0
        if argv == ["check"]:
            return check()
        if argv[0] == "rendered" and len(argv) <= 2:
            return rendered(*argv[1:])
        if argv == ["--self-test"]:
            return self_test()
    except Refusal as error:
        print(f"out-links: REFUSED: {error}", file=sys.stderr)
        return 2
    print(f"out-links: REFUSED: unknown verb or arguments: {' '.join(argv)} (see the module docstring)", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
