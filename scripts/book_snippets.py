#!/usr/bin/env python3
"""scripts/book_snippets.py - the Rust a book shows is Rust that a test of this repository compiles and runs.

A page names a region of a Rust source in a derived block, and the block's body is the region, written when the book is built
(scripts/mdbook_derived_blocks.py, class `tree`):

    <!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs walk -->
    <!-- END DERIVED -->

A region stands in its source between `// BOOK-SNIPPET-BEGIN walk` and `// BOOK-SNIPPET-END walk`; its lines are shown without the
indentation of the BEGIN line. The source is one a test target compiles, so a page cannot show a call that no longer exists.

VERBS
  block MARKER      the block for one BEGIN line, on stdout: what the book build asks for
  check             every book in BOOKS: a page holds no Rust block typed by hand, each marker names a region that exists, and each
                    region of the book's source is shown on a page or named in UNSHOWN
  --self-test       each refusal on throwaway books (nothing in the tree is written)

EXIT 0 ok; 1 a check failed; 2 refused (an unreadable source, a malformed region, an unknown verb).
"""
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MARKER = re.compile(r"^<!-- BEGIN DERIVED book_snippets\.py (rust/src/[A-Za-z0-9_/]+\.rs) ([a-z0-9-]+) -->$")
MARK = re.compile(r"^(\s*)// BOOK-SNIPPET-(BEGIN|END) (\S+)\s*$")
END_LINE = "<!-- END DERIVED -->"
# a fence that says its text is Rust: ```rust, ~~~rust, ```rust,ignore, ```rs
RUST_FENCE = re.compile(r"^\s{0,3}(?:`{3,}|~{3,})\s*(?:rust|rs)\b", re.IGNORECASE)
# the books whose Rust is held here: the pages' directory and the source of its regions
BOOKS = (("docs/regex_parser_book/src", "rust/src/families/regex/book_calls.rs"),)
# regions a page does not show, each with its reason
UNSHOWN = {}


class Refusal(Exception):
    """An input this script cannot read as it must be: exit 2."""


def regions(path, root=ROOT):
    """name -> the region's lines, without the indentation of its BEGIN line."""
    try:
        source = (root / path).read_text(encoding="utf-8")
    except OSError as error:
        raise Refusal(f"{path}: {error.strerror}")
    found, name, indent, body = {}, None, "", []
    for number, line in enumerate(source.split("\n"), 1):
        mark = MARK.match(line)
        if mark and mark.group(2) == "BEGIN":
            if name is not None or mark.group(3) in found:
                raise Refusal(f"{path}:{number}: region `{mark.group(3)}` opened twice or inside another")
            name, indent, body = mark.group(3), mark.group(1), []
        elif mark:
            if name != mark.group(3):
                raise Refusal(f"{path}:{number}: END `{mark.group(3)}` closes nothing")
            found[name], name = "\n".join(body), None
        elif name is not None:
            body.append(line[len(indent):] if line.startswith(indent) else line.lstrip())
    if name is not None:
        raise Refusal(f"{path}: region `{name}` is never closed")
    return found


def block(marker, root=ROOT):
    named = MARKER.match(marker)
    if not named:
        raise Refusal(f"not a BEGIN line of this script: {marker[:120]!r}")
    path, name = named.groups()
    found = regions(path, root)
    if name not in found:
        raise Refusal(f"{path} has no region `{name}`; it has {', '.join(sorted(found))}")
    return "\n".join((marker, "```rust", found[name], "```", END_LINE))


def check(root=ROOT, books=BOOKS, unshown=None):
    """The list of what is wrong, empty when nothing is."""
    unshown = UNSHOWN if unshown is None else unshown
    wrong = []
    for pages, source in books:
        shown, names, seen = set(), regions(source, root), 0
        for page in sorted((root / pages).glob("**/*.md")):
            seen += 1
            where = page.relative_to(root)
            for number, line in enumerate(page.read_text(encoding="utf-8").split("\n"), 1):
                if RUST_FENCE.match(line):
                    wrong.append(f"{where}:{number}: a Rust block typed by hand; show a region of {source}, or call the block `text`")
                if "BEGIN DERIVED book_snippets.py" in line:
                    named = MARKER.match(line)
                    if not named or named.group(1) != source or named.group(2) not in names:
                        wrong.append(f"{where}:{number}: names no region of {source}: {line[:120]}")
                    else:
                        shown.add(named.group(2))
        if not seen:
            wrong.append(f"{pages}: no page read")
        wrong += [f"{source}: region `{name}` stands on no page" for name in sorted(set(names) - shown - set(unshown))]
        wrong += [f"{source}: `{name}` is named as not shown, and it is shown or gone" for name in sorted(set(unshown) & (shown | (set(unshown) - set(names))))]
    return wrong


def self_test():
    source, book = "rust/src/a.rs", "docs/a/src"
    good = "    // BOOK-SNIPPET-BEGIN one\n    fn one() {\n        two();\n    }\n    // BOOK-SNIPPET-END one\n"
    marker = f"<!-- BEGIN DERIVED book_snippets.py {source} one -->"
    page = f"# A page\n\n{marker}\n{END_LINE}\n\n```text\nfn shown_as_text() {{}}\n```\n"
    failures = []

    def want(label, condition):
        if not condition:
            failures.append(label)

    with tempfile.TemporaryDirectory(dir=ROOT / "rust" / "target") as scratch:
        root = Path(scratch)
        (root / "rust/src").mkdir(parents=True)
        (root / book).mkdir(parents=True)

        def tree(rust, text):
            (root / source).write_text(rust, encoding="utf-8")
            (root / book / "page.md").write_text(text, encoding="utf-8")
            return check(root, ((book, source),), {})

        def refused(call):
            try:
                call()
            except Refusal:
                return True
            return False

        want("a good book passes", tree(good, page) == [])
        want("the block is the region without its indentation", block(marker, root) == f"{marker}\n```rust\nfn one() {{\n    two();\n}}\n```\n{END_LINE}")
        for fence in ("```rust", "```rust,ignore", "~~~ rust", "```rs", "   ```rust"):
            want(f"{fence} is a Rust block typed by hand", len(tree(good, f"{page}\n{fence}\nfn x() {{}}\n```\n")) == 1)
        want("a marker without its region", len(tree(good, page + marker.replace(" one ", " two ") + "\n" + END_LINE + "\n")) == 1)
        want("a region on no page", len(tree(good + good.replace(" one", " three"), page)) == 1)
        (root / source).write_text(good, encoding="utf-8")
        want("a block for an unknown region", refused(lambda: block(marker.replace(" one ", " two "), root)))
        want("a marker of another script", refused(lambda: block("<!-- BEGIN DERIVED other.py -->", root)))
        for label, rust in (("a region never closed", good.split("    // BOOK-SNIPPET-END")[0]), ("a region opened twice", good + good),
                            ("an END that closes nothing", "// BOOK-SNIPPET-END one\n")):
            (root / source).write_text(rust, encoding="utf-8")
            want(label, refused(lambda: regions(source, root)))
        want("a source that is not there", refused(lambda: regions("rust/src/none.rs", root)))
    print(f"book-snippets: self-test {'PASSED' if not failures else 'FAILED: ' + '; '.join(failures)}")
    return 1 if failures else 0


def main(arguments):
    if arguments == ["--self-test"]:
        return self_test()
    if len(arguments) == 2 and arguments[0] == "block":
        print(block(arguments[1]))
        return 0
    if arguments == ["check"]:
        wrong = check()
        for line in wrong:
            print(f"book-snippets: {line}")
        print(f"book-snippets: {'FAIL' if wrong else 'OK'} ({len(BOOKS)} book)")
        return 1 if wrong else 0
    raise Refusal(f"unknown call {arguments!r}; block MARKER, check or --self-test")


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except Refusal as refusal:
        print(f"book-snippets: REFUSED - {refusal}", file=sys.stderr)
        sys.exit(2)
