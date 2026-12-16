#!/usr/bin/env python3
"""Build every mdBook of the repository into ONE static site: a landing page and one directory per book.

WHY (REPO-HYGIENE.3 item 8, 2026-11-19). A built book is a generated file and is not kept in Git (the rule of
2026-11-18). The renders had been tracked so that a book could be read without `mdbook`; taking them out of Git
must not take that away. The hosted workflow `.github/workflows/books-site.yml` runs this script on every push and
publishes the directory it writes as the repository's Pages site, through the artifact-based deployment: no built
file enters any branch.

WHAT IT DOES.
  * The roster is DERIVED: every directory `docs/<name>/` that holds a `book.toml`. The platform book (`docs/book`)
    comes first, the others in name order. No list of books is typed here, so a book added tomorrow is on the site.
  * Each book is built by `mdbook build <book> --dest-dir <out>/<name>` and must leave `<out>/<name>/index.html`.
  * A published book has no hole (REPO-HYGIENE.3 item 9): every book renders its derived sections when it is built
    (scripts/mdbook_derived_blocks.py), and this builder runs mdbook with PGEN_DERIVED_BLOCKS_REQUIRE_BUILD=1, so a
    section that needs a product of the repository's build (the Grammar Reference needs the debug `ast_pipeline`)
    fails the site where that product is missing, instead of publishing a notice. The Pages workflow builds it first
    (the regeneration step); a local run needs `make -C rust SHELL=/bin/bash regenerate_generated_parsers` once.
  * `<out>/index.html` lists the books by the title each `book.toml` declares.
  * It writes `<out>` and nothing else. An existing `<out>` is replaced only when a previous run of this script
    wrote it (it holds the marker `.books_site`): a directory this script did not write is refused, never removed.

USAGE
    python3 scripts/build_books_site.py --out rust/target/books_site     # build the site (exit 0, 1 a book failed, 2 refused)
    python3 scripts/build_books_site.py --list                           # the derived roster, one book per line
    python3 scripts/build_books_site.py --self-test                      # no mdbook needed: the builder is a stub
A build ends with `BOOKS-SITE: books=N pages=N out=<path>`, then `OUT-LINKS-RENDERED: …`, the reading of every link of the site
(scripts/mdbook_out_links.py); a link that leads to no page or to no anchor fails it. `<out>` is a local output (ignored under
`rust/target/`); it is never staged.
"""
import argparse, html, os, shutil, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARKER = ".books_site"
PLATFORM_BOOK = "book"   # docs/book: the platform book, listed first
# What the site requires of every book's derived sections (scripts/mdbook_derived_blocks.py, REQUIRE_BUILD).
SITE_ENV = {"PGEN_DERIVED_BLOCKS_REQUIRE_BUILD": "1"}


class Refused(Exception):
    """The site cannot be built as asked (exit 2): nothing was written."""


def find_books(root: Path) -> list[tuple[str, str]]:
    """[(name, title)]: every `docs/<name>/book.toml`, the platform book first. A book with no title is refused: the
    landing page names each book by it."""
    books = []
    for toml in sorted((root / "docs").glob("*/book.toml")):
        with open(toml, "rb") as fh:
            title = (tomllib.load(fh).get("book") or {}).get("title")
        if not isinstance(title, str) or not title.strip():
            raise Refused(f"{toml.relative_to(root)} declares no [book] title")
        books.append((toml.parent.name, title.strip()))
    if not books:
        raise Refused(f"no docs/*/book.toml under {root}: a site with no book is not a site")
    return sorted(books, key=lambda b: (b[0] != PLATFORM_BOOK, b[0]))


def index_html(books: list[tuple[str, str]], revision: str) -> str:
    """The landing page: one link per book, by its declared title. Self-contained (no script, no remote asset)."""
    items = "\n".join(f'      <li><a href="{html.escape(name, quote=True)}/index.html">{html.escape(title)}</a>'
                      f'<span class="dir">docs/{html.escape(name)}/</span></li>' for name, title in books)
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>PGEN books</title>
  <style>
    :root {{ color-scheme: light dark; --fg: #1b1f24; --bg: #ffffff; --muted: #5b6570; --link: #0b57d0; }}
    @media (prefers-color-scheme: dark) {{ :root {{ --fg: #e6e9ed; --bg: #14171a; --muted: #9aa4af; --link: #8ab4f8; }} }}
    body {{ margin: 0 auto; max-width: 46rem; padding: 2rem 1rem; background: var(--bg); color: var(--fg);
           font: 1rem/1.55 system-ui, sans-serif; }}
    h1 {{ font-size: 1.6rem; margin: 0 0 .25rem; }}
    p {{ color: var(--muted); margin: 0 0 1.5rem; }}
    ul {{ list-style: none; margin: 0; padding: 0; }}
    li {{ border-top: 1px solid color-mix(in srgb, var(--muted) 35%, transparent); padding: .8rem 0; }}
    a {{ color: var(--link); font-weight: 600; text-decoration: none; }}
    a:hover {{ text-decoration: underline; }}
    .dir {{ color: var(--muted); display: block; font: .85rem ui-monospace, monospace; }}
  </style>
</head>
<body>
  <h1>PGEN books</h1>
  <p>{len(books)} books, built from the Markdown sources of revision <code>{html.escape(revision)}</code>.
     The platform book comes first; each parser family has a book of its own.</p>
  <ul>
{items}
  </ul>
</body>
</html>
"""


def mdbook_build(book_dir: Path, dest: Path, run_command=subprocess.run) -> tuple[int, str]:
    """(exit code, what mdbook said) of `mdbook build <book_dir> --dest-dir <dest>`, with SITE_ENV set."""
    try:
        run = run_command(["mdbook", "build", str(book_dir), "--dest-dir", str(dest)], capture_output=True, text=True,
                          env={**os.environ, **SITE_ENV})
    except FileNotFoundError:
        raise Refused("mdbook is not on PATH: install the version .github/workflows/mdbook-docs-gate.yml pins")
    return run.returncode, (run.stdout + run.stderr).strip()


def revision_of(root: Path) -> str:
    """The short id of the revision the books are built from, or `unknown` outside a checkout."""
    run = subprocess.run(["git", "-C", str(root), "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
    return run.stdout.strip() if run.returncode == 0 and run.stdout.strip() else "unknown"


def build_site(root: Path, out: Path, builder=mdbook_build, revision: str | None = None, say=print) -> int:
    """Write the site into `out`. 0 built, 1 a book failed (named; `out` is left as far as it got, marked as this
    script's). Raises Refused before any write when the roster or `out` is not what this script may use."""
    books = find_books(root)
    out = out.resolve()
    docs = (root / "docs").resolve()
    if out == root.resolve() or out == docs or docs in out.parents:
        raise Refused(f"{out} is the repository or lies under docs/: the site is written beside the sources, never among them")
    if out.exists():
        if not out.is_dir() or (any(out.iterdir()) and not (out / MARKER).is_file()):
            raise Refused(f"{out} exists and was not written by this script (no {MARKER}): it is not removed")
        shutil.rmtree(out)
    out.mkdir(parents=True)
    (out / MARKER).write_text("written by scripts/build_books_site.py; removed and rebuilt by its next run\n")
    for name, _title in books:
        rc, said = builder(root / "docs" / name, out / name)
        if rc != 0:
            say(f"books-site: FAILED: mdbook build docs/{name} exited {rc}\n{said}")
            return 1
        if not (out / name / "index.html").is_file():
            say(f"books-site: FAILED: mdbook build docs/{name} exited 0 and wrote no {name}/index.html")
            return 1
    (out / "index.html").write_text(index_html(books, revision if revision is not None else revision_of(root)), encoding="utf-8")
    pages = sum(1 for _ in out.rglob("*.html"))
    try:
        shown = out.relative_to(root.resolve())
    except ValueError:
        shown = out
    say(f"BOOKS-SITE: books={len(books)} pages={pages} out={shown}")
    return 0


def self_test() -> int:
    scratch = ROOT / "rust" / "target" / f"books_site_selftest_{os.getpid()}"
    shutil.rmtree(scratch, ignore_errors=True)
    results = []

    def arm(title: str, ok: bool) -> None:
        results.append(ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {title}")

    def tree(name: str, books: dict[str, str | None]) -> Path:
        root = scratch / name
        for book, title in books.items():
            (root / "docs" / book).mkdir(parents=True)
            (root / "docs" / book / "book.toml").write_text("[book]\nsrc = \"src\"\n" + (f"title = {title}\n" if title else ""))
        (root / "docs").mkdir(parents=True, exist_ok=True)
        return root

    def stub(book_dir: Path, dest: Path) -> tuple[int, str]:
        dest.mkdir(parents=True)
        (dest / "index.html").write_text(f"<p>{book_dir.name}</p>")
        (dest / "chapter.html").write_text("<p>chapter</p>")
        return 0, ""

    def refused(call) -> str:
        try:
            call()
        except Refused as why:
            return str(why)
        return ""

    try:
        three = tree("three", {"zeta_parser_book": '"Zeta"', "book": '"Platform <&> \\"quoted\\""', "alpha_parser_book": '"Alpha"'})
        arm("the roster is derived from docs/*/book.toml, the platform book first, the others in name order",
            find_books(three) == [("book", 'Platform <&> "quoted"'), ("alpha_parser_book", "Alpha"), ("zeta_parser_book", "Zeta")])
        (three / "docs" / "notes").mkdir()
        (three / "docs" / "alpha_parser_book-html").mkdir()
        arm("a directory with no book.toml (a render, a notes folder) is not a book", len(find_books(three)) == 3)
        page = index_html(find_books(three), "abc<1>")
        arm("the landing page links each book once, in roster order, and escapes a title and the revision",
            [page.index(f'href="{n}/index.html"') for n in ("book", "alpha_parser_book", "zeta_parser_book")] == sorted(
                page.index(f'href="{n}/index.html"') for n in ("book", "alpha_parser_book", "zeta_parser_book"))
            and "Platform &lt;&amp;&gt; &quot;quoted&quot;" in page and "abc&lt;1&gt;" in page and page.count("<li>") == 3
            and "<script" not in page and "http" not in page)
        said = []
        out = three / "rust" / "target" / "site"
        rc = build_site(three, out, builder=stub, revision="r1", say=said.append)
        arm("a build writes one directory per book, the landing page and the marker; its last line counts them and "
            "names the output relative to the tree",
            rc == 0 and sorted(p.name for p in out.iterdir()) == [MARKER, "alpha_parser_book", "book", "index.html", "zeta_parser_book"]
            and said[-1] == "BOOKS-SITE: books=3 pages=7 out=rust/target/site")
        (out / "stale.html").write_text("left by the last run")
        rc = build_site(three, out, builder=stub, revision="r2", say=said.append)
        arm("a directory this script wrote is replaced whole: nothing of the last run is left",
            rc == 0 and not (out / "stale.html").exists() and "r2" in (out / "index.html").read_text())
        foreign = scratch / "foreign"
        foreign.mkdir()
        (foreign / "keep.txt").write_text("not ours")
        why = refused(lambda: build_site(three, foreign, builder=stub, say=said.append))
        arm("RED: a directory this script did not write is refused and left as it was",
            "was not written by this script" in why and (foreign / "keep.txt").read_text() == "not ours" and not (foreign / MARKER).exists())
        empty = scratch / "empty_out"
        empty.mkdir()
        arm("an empty directory is not somebody's work: it is used", build_site(three, empty, builder=stub, revision="r", say=said.append) == 0)
        why = refused(lambda: build_site(three, three / "docs" / "book" / "site", builder=stub, say=said.append))
        arm("RED: an output under docs/ is refused before any write", "lies under docs/" in why and not (three / "docs" / "book" / "site").exists())
        arm("RED: a tree with no book is refused", "no docs/*/book.toml" in refused(lambda: find_books(tree("none", {}))))
        arm("RED: a book with no title is refused by name",
            "docs/b_parser_book/book.toml declares no [book] title" in refused(lambda: find_books(tree("untitled", {"book": '"P"', "b_parser_book": None}))))
        failing = lambda book_dir, dest: (3, "boom") if book_dir.name == "alpha_parser_book" else stub(book_dir, dest)
        said.clear()
        rc = build_site(three, scratch / "site_fail", builder=failing, revision="r", say=said.append)
        arm("RED: a book whose build fails stops the site, named, with what mdbook said; no landing page is written",
            rc == 1 and said[-1].startswith("books-site: FAILED: mdbook build docs/alpha_parser_book exited 3") and "boom" in said[-1]
            and not (scratch / "site_fail" / "index.html").exists())
        silent = lambda book_dir, dest: (0, "")
        rc = build_site(three, scratch / "site_silent", builder=silent, revision="r", say=said.append)
        arm("RED: a build that exits 0 and writes no index.html is a failure, not a book", rc == 1 and "wrote no book/index.html" in said[-1])
        seen = {}

        def recording(argv, **kwargs):
            seen.update(argv=argv, env=kwargs.get("env") or {})
            return subprocess.CompletedProcess(argv, 0, "", "")

        mdbook_build(three / "docs" / "book", scratch / "env_probe", run_command=recording)
        arm("each book is built with every derived section's build class required: no published book has a hole",
            seen.get("argv", [None])[0] == "mdbook" and seen.get("env", {}).get("PGEN_DERIVED_BLOCKS_REQUIRE_BUILD") == "1"
            and "PATH" in seen.get("env", {}))
        real = find_books(ROOT)
        arm(f"on this tree the roster is the platform book and the parser books ({len(real)} books, each with a title)",
            real[0][0] == PLATFORM_BOOK and len(real) >= 2 and all(n.endswith("_parser_book") for n, _ in real[1:]))
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print(f"BOOKS-SITE-SELF-TEST: pass={sum(results)} fail={len(results) - sum(results)}")
    return 0 if all(results) else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    ap.add_argument("--out", type=Path, help="the directory to write the site into (replaced when this script wrote it)")
    ap.add_argument("--list", action="store_true", help="print the derived roster and exit")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    try:
        if args.list:
            for name, title in find_books(ROOT):
                print(f"docs/{name}\t{title}")
            return 0
        if args.out is None:
            ap.error("--out DIR, --list or --self-test")
        out = args.out if args.out.is_absolute() else ROOT / args.out
        rc = build_site(ROOT, out)
        if rc != 0:
            return rc
        # BOOK-PARAGRAPH-SHAPE.3: the site is the one place that holds every book as a reader meets it: each link of each page
        # leads to a page that is there and to an anchor that the page holds.
        links = subprocess.run([sys.executable, "-I", str(ROOT / "scripts" / "mdbook_out_links.py"), "rendered", str(out)])
        return 1 if links.returncode else 0
    except Refused as why:
        print(f"books-site: REFUSED: {why}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
