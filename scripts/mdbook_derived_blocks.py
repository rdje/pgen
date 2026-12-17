#!/usr/bin/env python3
"""scripts/mdbook_derived_blocks.py - a derived block is rendered when its book is built, never kept in Git.

REPO-HYGIENE.3 item 9 (decided 2026-11-19). The director's rule of 2026-11-18
(docs/decisions/project_generated_artifacts_stay_out_of_git.md): a file a command writes again is never tracked, and
"small size ... does not exempt an artifact". A page a hand wrote may hold a block a command writes, between
`<!-- BEGIN DERIVED ... -->` and `<!-- END DERIVED -->`: a doctrine roster, a grammar reference, a status table. The
block's BODY is generated content. So the tracked page keeps the two marker lines and nothing between them, and this
script renders the body when the book is built, as an mdBook preprocessor registered in every book's `book.toml`:

    [preprocessor.derived-blocks]
    command = "python3 -I ../../scripts/mdbook_derived_blocks.py"
    after = ["links"]

THE REGISTRY (`WRITERS`, below) is the closed list of block writers this script will run. A marker line is matched
against it in full, so a page cannot make the build run a command the registry does not name. A block whose marker no
writer matches is left exactly as it is: those are the writers item 9 has not moved yet, and their pages still carry
their bodies (the inventory counts them as `mixed`).

Each writer says what its rendering needs:
  tree   every input is a tracked file: it renders wherever the tree is. A failure FAILS THE BUILD (exit 1), so a book
         is never published with a hole where a tracked derivation should be.
  build  a product of this repository's own build as well (the debug `ast_pipeline`, which reads a grammar the way the
         code generator does): where that product is absent, the built page shows a visible notice naming the command,
         and the build goes on. With PGEN_DERIVED_BLOCKS_REQUIRE_BUILD=1 a `build` failure FAILS THE BUILD like a `tree`
         one: the site builder (scripts/build_books_site.py) sets it, and the Pages workflow builds the product first,
         so a published book has no hole either.
  host   a local output only a release host has (a corpus run's tables): a visible notice where it cannot render,
         always; no build can be required to have it.

VERBS
  (none)                 the mdBook protocol: [context, book] as JSON on stdin, the book with every registered block
                         rendered on stdout. `supports RENDERER` answers yes for every renderer.
  expand PAGE            PAGE with every registered block rendered, on stdout: what a reader of the built book reads.
                         A check that reads a block's content reads it through this verb, never from the tracked page.
  strip PAGE...          empty the body of every registered block in each PAGE, in place: the act that moves a writer
                         out of Git, run once per page when the writer is registered.
  check [--render] [PAGE...]
                         every registered block in each PAGE (default: every page a writer declares) has an EMPTY body,
                         every declared page holds a block of its writer, and every book holding a registered block
                         (with no PAGE: every book, docs/*/book.toml) registers this preprocessor; with --render, each
                         block also renders here (a `build` or `host` block that cannot is reported, not failed, unless
                         its class is required).
  list                   the registry: each writer, its class, its command and its declared pages.
  --self-test            every verb on throwaway pages and writers under rust/target (the real tree is only read).

EXIT 0 ok; 1 a check failed, or a block whose class is required failed to render; 2 refused (an input that cannot be
read, a malformed block, an unknown verb).
"""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BEGIN_PREFIX = "<!-- BEGIN DERIVED"
END_LINE = "<!-- END DERIVED -->"
# A writer may name itself in its END line (`<!-- END DERIVED svpp_contract_reference.py -->`); either form closes a block.
END_RE = re.compile(r"^<!-- END DERIVED(?: [^ >][^>]*)? -->$")
# A fenced code block as CommonMark 0.31.2 §4.5 reads one, which is how mdBook renders it: three or more backticks or tildes
# after at most three spaces. "If the info string comes after a backtick fence, it may not contain any backtick characters",
# so a line that opens with a code span of three or more backticks is a paragraph, not a fence (REPO-HYGIENE.6: such a line
# hid the seven blocks below it on the svpp parser contract's page). A closing fence is at least as long as the opening one,
# of the same character, "and may be followed only by spaces or tabs".
FENCE = re.compile(r"^\s{0,3}(`{3,}(?=[^`]*$)|~{3,})")
FENCE_CLOSE = re.compile(r"^\s{0,3}(`{3,}|~{3,})[ \t]*$")
PREPROCESSOR_TABLE = "[preprocessor.derived-blocks]"
PREPROCESSOR_COMMAND = 'command = "python3 -I ../../scripts/mdbook_derived_blocks.py"'
# mdBook runs a custom preprocessor before its own `links` preprocessor unless told otherwise, and then a block inside a
# document a chapter includes is never seen (measured on the svpp book's Integration Contract chapter, PGEN-REPO-HYGIENE-0072)
PREPROCESSOR_ORDER = 'after = ["links"]'
RENDER_TIMEOUT_S = 600
CLASSES = ("tree", "build", "host")
REQUIRE_BUILD = "PGEN_DERIVED_BLOCKS_REQUIRE_BUILD"
WHY = "REPO-HYGIENE.3 item 9: a derived block's body is generated content and is rendered when the book is built"


class Refusal(Exception):
    """An input this script cannot read as it must be: exit 2, never a pass."""


class Writer:
    """One registered block writer.

    `marker` is the exact BEGIN line a page carries (and the first line the writer prints); `end` the END line that
    closes its block; `argv` the command, run from the repository root; `needs` is `tree`, `build` or `host` (module
    docstring); `pages` the pages that must hold its block.

    A writer whose blocks differ by their marker (one writer, many kinds of block) gives `pattern` instead of `marker`:
    the whole BEGIN line must match it, and its command may name `{marker}` (the block's BEGIN line, passed as ONE
    argument, never through a shell) and `{page}` (the repository-relative page the block is rendered for), which the
    writer then reads and validates itself.
    """

    def __init__(self, key, marker, argv, needs, pages, end=END_LINE, pattern=None):
        if needs not in CLASSES:
            raise ValueError(f"writer {key}: needs must be one of {CLASSES}, not {needs!r}")
        if not END_RE.match(end):
            raise ValueError(f"writer {key}: {end!r} is not an END DERIVED line")
        if (marker is None) == (pattern is None):
            raise ValueError(f"writer {key}: give exactly one of marker and pattern")
        self.key, self.marker, self.end, self.pattern = key, marker, end, pattern
        self.argv, self.needs, self.pages = tuple(argv), needs, tuple(pages)

    def matches(self, line):
        return line == self.marker if self.pattern is None else bool(self.pattern.fullmatch(line))

    def argv_for(self, marker=None, page=None):
        """The command for one block: `{marker}` and `{page}` replaced, each as one whole argument."""
        values = {"{marker}": marker or self.marker or "", "{page}": page or ""}
        return tuple(values.get(arg, arg) for arg in self.argv)

    def command(self, marker=None, page=None):
        return " ".join(self.argv_for(marker, page))

    def required(self, environ=None):
        """True when a failure to render this writer's block fails the build: always for `tree`, for `build` only when
        PGEN_DERIVED_BLOCKS_REQUIRE_BUILD=1, never for `host`."""
        env = os.environ if environ is None else environ
        return self.needs == "tree" or (self.needs == "build" and env.get(REQUIRE_BUILD) == "1")

    def describe(self):
        return self.marker or f"a BEGIN line matching {self.pattern.pattern}"


# The per-family status block of each parser book and the cross-family view of the platform book
# (scripts/report_family_status.sh): one writer each, over the done-bar register's families (the self-test holds the two
# equal). Class `tree` where the block derives from tracked files alone; `host` where it reads a corpus run's local
# outputs, which a fresh checkout lacks. Measured 2026-11-20 on a detached worktree of HEAD (PGEN-REPO-HYGIENE-0073):
# eight families render there (exit 0); `systemverilog` and `vhdl` and the cross-family view say NOT EVALUATED (exit 4:
# their corpus censuses are local outputs).
STATUS_FAMILIES = ("ebnf", "json", "regex", "return_annotation", "rtl_const_expr", "rtl_frontend", "semantic_annotation",
                   "systemverilog", "systemverilog_preprocessor", "vhdl")
STATUS_HOST_FAMILIES = ("systemverilog", "vhdl")

# The parser books' Grammar Reference: one writer per family, the closed population scripts/report_grammar_reference.sh
# lists (the self-test holds the two equal). Class `build`: the writer reads the grammar through the debug ast_pipeline.
GRAMMAR_REFERENCE_FAMILIES = ("ebnf", "json", "regex", "return_annotation", "rtl_const_expr", "rtl_frontend",
                              "semantic_annotation", "systemverilog", "systemverilog_preprocessor", "vhdl")


WRITERS = (
    Writer(
        key="report_doctrines",
        marker="<!-- BEGIN DERIVED: scripts/report_doctrines.sh --markdown -->",
        argv=("bash", "scripts/report_doctrines.sh", "--markdown"),
        needs="tree",
        pages=("docs/book/src/the-enforced-doctrines.md",),
    ),
    Writer(
        key="svpp_ceremony_durations",
        marker="<!-- BEGIN DERIVED svpp_ceremony_durations.py markdown -->",
        end="<!-- END DERIVED svpp_ceremony_durations.py -->",
        argv=("python3", "-I", "scripts/svpp_ceremony_durations.py", "markdown"),
        needs="tree",
        pages=("docs/systemverilog_preprocessor_parser_book/src/schema-versioning.md",),
    ),
) + tuple(
    Writer(
        key=f"grammar_reference:{family}",
        marker=f"<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh {family} --markdown -->",
        argv=("bash", "scripts/report_grammar_reference.sh", family, "--markdown"),
        needs="build",
        pages=(f"docs/{family}_parser_book/src/grammar-reference.md",),
    )
    for family in GRAMMAR_REFERENCE_FAMILIES
) + tuple(
    Writer(
        key=f"family_status:{family}",
        marker=f"<!-- BEGIN DERIVED: scripts/report_family_status.sh {family} --markdown -->",
        argv=("bash", "scripts/report_family_status.sh", family, "--markdown"),
        needs="host" if family in STATUS_HOST_FAMILIES else "tree",
        pages=(f"docs/{family}_parser_book/src/status-and-distance.md",),
    )
    for family in STATUS_FAMILIES
) + (
    Writer(
        key="family_status:cross-family",
        marker="<!-- BEGIN DERIVED: scripts/report_family_status.sh --cross-family --markdown -->",
        argv=("bash", "scripts/report_family_status.sh", "--cross-family", "--markdown"),
        needs="host",
        pages=("docs/book/src/roadmap-and-live-status.md",),
    ),
    # The svpp contract reference: rule quotes, Rust items and snippets, the annotation totals. One writer, four kinds of
    # block, told apart by the marker, which the writer reads and validates itself (its own BEGIN pattern). Class `tree`:
    # it reads the grammars, the AST-shape manifest, the Rust sources and the books' test modules, all tracked.
    Writer(
        key="svpp_contract_reference",
        marker=None,
        pattern=re.compile(r"<!-- BEGIN DERIVED svpp_contract_reference\.py (?:rules|totals|snippet|item)[^>]*-->"),
        end="<!-- END DERIVED svpp_contract_reference.py -->",
        argv=("python3", "-I", "scripts/svpp_contract_reference.py", "block", "{page}", "{marker}"),
        needs="tree",
        pages=("docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md",)
        + tuple(f"docs/systemverilog_parser_book/src/{page}" for page in (
            "ast-envelope.md", "examples-minimal-module.md", "parse-content-variants.md", "public-api.md", "quickstart.md",
            "rules-top-level.md", "walking-the-ast.md"))
        + tuple(f"docs/systemverilog_preprocessor_parser_book/src/{page}" for page in (
            "ast-envelope.md", "examples-conditional.md", "examples-single-define.md", "public-api.md", "quickstart.md",
            "rules-top-level.md", "walking-the-ast.md")),
    ),
    # The Rust of a parser book: a region of a source that a test target compiles and runs, named by the marker. Class `tree`.
    Writer(
        key="book_snippets",
        marker=None,
        pattern=re.compile(r"<!-- BEGIN DERIVED book_snippets\.py rust/src/[A-Za-z0-9_/]+\.rs [a-z0-9-]+ -->"),
        argv=("python3", "-I", "scripts/book_snippets.py", "block", "{marker}"),
        needs="tree",
        pages=tuple(f"docs/regex_parser_book/src/{page}" for page in (
            "examples-anchors.md", "examples-char-class.md", "examples-escapes.md", "examples-groups-alt.md",
            "examples-literals.md", "examples-quantifiers.md", "json-carrier.md",
            "migration-from-recursive-envelope.md", "parse-content-variants.md", "public-api.md", "rules-atom.md",
            "rules-char-class.md", "rules-escape.md", "rules-groups.md", "rules-modifiers.md", "rules-quantifier.md",
            "rules-top-level.md", "schema-versioning.md", "walking-the-ast.md")),
    ),
)


class Block:
    """A block found in a page: its BEGIN and END lines, their line numbers (0-based) and its body lines."""

    def __init__(self, marker, end_line, begin, end, body):
        self.marker, self.end_line, self.begin, self.end, self.body = marker, end_line, begin, end, body


def find_blocks(text, where="page"):
    """Every `<!-- BEGIN DERIVED` block of a Markdown text, in order.

    A marker counts only at the start of a line and outside a fenced code block, so a page that shows the marker in an
    example is not read as holding a block. Inside a block, the first END line closes it (a body may hold fences of its
    own). A BEGIN inside a block, or a block left open, is refused: a page the build cannot read unambiguously is never
    rendered by guesswork.
    """
    lines = text.split("\n")
    blocks, fence, i = [], None, 0
    while i < len(lines):
        line = lines[i]
        if fence is not None:
            closed = FENCE_CLOSE.match(line)
            if closed and closed.group(1)[0] == fence[0] and len(closed.group(1)) >= len(fence):
                fence = None
            i += 1
            continue
        opened = FENCE.match(line)
        if opened:
            fence = opened.group(1)
            i += 1
            continue
        if line.startswith(BEGIN_PREFIX):
            for j in range(i + 1, len(lines)):
                if lines[j].startswith(BEGIN_PREFIX):
                    raise Refusal(f"{where}:{j + 1}: a BEGIN DERIVED inside the block opened at line {i + 1}")
                if END_RE.match(lines[j]):
                    blocks.append(Block(line, lines[j], i, j, lines[i + 1:j]))
                    i = j
                    break
            else:
                raise Refusal(f"{where}:{i + 1}: a BEGIN DERIVED block with no END DERIVED line")
        i += 1
    return blocks


def writer_for(marker, writers=None):
    for writer in WRITERS if writers is None else writers:
        if writer.matches(marker):
            return writer
    return None


def render(writer, root=None, marker=None, page=None):
    """(ok, text): the block a writer prints for MARKER (its own marker by default) on PAGE, or why it could not render.
    The text must be a block for that marker: its first line the marker, its last the writer's END line."""
    marker = marker or writer.marker
    try:
        done = subprocess.run(writer.argv_for(marker, page), cwd=root or ROOT, capture_output=True, text=True,
                              timeout=RENDER_TIMEOUT_S)
    except (OSError, subprocess.TimeoutExpired) as error:
        return False, f"`{writer.command(marker, page)}` did not complete: {error}"
    out = done.stdout.rstrip("\n")
    if done.returncode != 0:
        said = (done.stderr.strip().splitlines() or ["(nothing on stderr)"])[-1]
        return False, f"`{writer.command(marker, page)}` exited {done.returncode}: {said}"
    lines = out.split("\n")
    if lines[0] != marker or lines[-1] != writer.end or len(lines) < 3:
        return False, (f"`{writer.command(marker, page)}` printed no block for its marker (first line {lines[0][:80]!r}, "
                       f"last line {lines[-1][:80]!r}, {len(lines)} lines)")
    return True, out


def notice(writer, reason, marker=None, page=None):
    """What a built page shows where a block whose class is not required could not render: visible, naming the command."""
    return "\n".join((
        marker or writer.marker,
        "",
        f"> ⚠️ **Not rendered in this build.** This section is derived by `{writer.command(marker, page)}` when the book "
        f"is built, and that command could not run here: {reason}. Build the book where its inputs exist.",
        "",
        writer.end,
    ))


def expand_text(text, where="page", writers=None, root=None, environ=None, page=None):
    """(text, failures): TEXT with every registered block rendered for PAGE (the repository-relative page it is built
    as; `where` by default). A failure is (writer, reason); a block whose class is not required is replaced by its
    notice, a required one that failed is left empty and reported."""
    page = page or where
    blocks = find_blocks(text, where)
    lines = text.split("\n")
    failures = []
    for block in reversed(blocks):
        writer = writer_for(block.marker, writers)
        if writer is None:
            continue
        if block.end_line != writer.end:
            raise Refusal(f"{where}:{block.end + 1}: the block of {writer.key} closes with {block.end_line!r}, "
                          f"not its writer's {writer.end!r}")
        if block.body:
            raise Refusal(f"{where}:{block.begin + 1}: the block of {writer.key} has a body in the tracked page; "
                          f"its body is rendered at build time ({WHY}). Empty it: "
                          f"python3 scripts/mdbook_derived_blocks.py strip {where}")
        ok, rendered = render(writer, root, block.marker, page)
        if not ok:
            failures.append((writer, rendered))
            if writer.required(environ):
                continue
            rendered = notice(writer, rendered, block.marker, page)
        lines[block.begin:block.end + 1] = rendered.split("\n")
    return "\n".join(lines), failures


def strip_text(text, where="page", writers=None):
    """(text, emptied): TEXT with the body of every registered block removed."""
    lines = text.split("\n")
    emptied = 0
    for block in reversed(find_blocks(text, where)):
        if writer_for(block.marker, writers) is not None and block.body:
            del lines[block.begin + 1:block.end]
            emptied += 1
    return "\n".join(lines), emptied


def registered_bodies(text, where="page", writers=None):
    """The writer keys whose block has a body in TEXT: what the commit hook refuses in a staged page."""
    return [writer_for(b.marker, writers).key for b in find_blocks(text, where)
            if writer_for(b.marker, writers) is not None and b.body]


def has_unregistered_body(text, where="page", writers=None):
    """True when TEXT holds a block, with a body, that no writer is registered for: a page item 9 has not moved yet."""
    return any(writer_for(b.marker, writers) is None and b.body for b in find_blocks(text, where))


# A document outside every book whose derived blocks a book renders, by including it in one of its chapters: the
# document -> the chapter that includes it (`{{#include <document, relative to the chapter>}}`), listed in its book's
# SUMMARY.md. The svpp integration contract is read by downstream consumers at its own path; its book publishes it.
INCLUDED_DOCUMENTS = {
    "docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md":
        "docs/systemverilog_preprocessor_parser_book/src/integration-contract.md",
}


def include_line(document, chapter):
    return "{{#include " + os.path.relpath(document, os.path.dirname(chapter)) + "}}"


def book_of(page):
    """The book directory a page belongs to (`docs/<book>/src/...` -> `docs/<book>`; an included document -> the book of
    the chapter that includes it), or None for a page no book builds."""
    if str(page) in INCLUDED_DOCUMENTS:
        return book_of(INCLUDED_DOCUMENTS[str(page)])
    parts = Path(page).parts
    if len(parts) >= 4 and parts[0] == "docs" and parts[2] == "src":
        return Path(parts[0], parts[1])
    return None


def book_registers(book_dir, root=None):
    """True when the book's book.toml registers this preprocessor with the expected command."""
    toml = (root or ROOT) / book_dir / "book.toml"
    try:
        text = toml.read_text(encoding="utf-8")
    except OSError:
        return False
    if PREPROCESSOR_TABLE not in text:
        return False
    section = text.split(PREPROCESSOR_TABLE, 1)[1].split("\n[", 1)[0].split("\n")
    return PREPROCESSOR_COMMAND in section and PREPROCESSOR_ORDER in section


# --- the mdBook protocol ------------------------------------------------------------------------------------------------

def preprocess(stream_in, stream_out, writers=None, root=None, environ=None):
    context, book = json.load(stream_in)
    # the repository root comes from this script's own path, so a copy of the tree is read as itself; the context gives
    # the book's own root and source directory, from which each chapter's repository-relative page is named
    base = root or ROOT
    book_src = Path(context.get("root") or ".") / (((context.get("config") or {}).get("book") or {}).get("src") or "src")
    failures = []

    def page_of(source_path):
        try:
            return str((book_src / source_path).resolve().relative_to(Path(base).resolve()))
        except ValueError:
            return source_path

    def walk(items):
        for item in items:
            chapter = item.get("Chapter") if isinstance(item, dict) else None
            if not chapter:
                continue
            where = chapter.get("source_path") or chapter.get("path") or chapter.get("name", "chapter")
            content, failed = expand_text(chapter.get("content") or "", where, writers, root, environ, page_of(where))
            chapter["content"] = content
            failures.extend((where, writer, reason) for writer, reason in failed)
            walk(chapter.get("sub_items") or [])

    walk(book.get("items", book.get("sections", [])))  # `items` since mdBook 0.5, `sections` before it
    for where, writer, reason in failures:
        level = "ERROR" if writer.required(environ) else "WARNING"
        print(f"derived-blocks: {level}: {where}: {reason}", file=sys.stderr)
    if any(writer.required(environ) for _w, writer, _r in failures):
        print("derived-blocks: a block whose class is required here did not render; the book is not built with a hole "
              f"in it (a `tree` block always; a `build` block when {REQUIRE_BUILD}=1)", file=sys.stderr)
        return 1
    json.dump(book, stream_out)
    return 0


# --- verbs ----------------------------------------------------------------------------------------------------------------

def relative_to_root(page, root=None):
    """A page as a path relative to the repository root: an absolute path under the root, or a path relative to the
    current directory, both name the same page, and `book_of` reads only the relative form."""
    base = (root or ROOT).resolve()
    path = Path(page)
    if not path.is_absolute():
        if (base / path).exists() or not (Path.cwd() / path).exists():
            return str(path)
        path = Path.cwd() / path
    try:
        return str(path.resolve().relative_to(base))
    except ValueError:
        raise Refusal(f"{page} is not under the repository root {base}")


def read_page(page, root=None):
    path = (root or ROOT) / page
    try:
        return path.read_text(encoding="utf-8")
    except OSError as error:
        raise Refusal(f"cannot read {page}: {error}")


def included_document_fault(document, root=None):
    """Why the book that should render DOCUMENT's blocks does not (None when it does): the chapter must exist, include
    the document by its relative path, and be listed in the book's SUMMARY.md."""
    base = root or ROOT
    chapter = INCLUDED_DOCUMENTS[document]
    try:
        text = (base / chapter).read_text(encoding="utf-8")
    except OSError:
        return f"{document}: the chapter that should include it, {chapter}, does not exist: no book renders its blocks"
    if include_line(document, chapter) not in text.split("\n"):
        return f"{document}: {chapter} does not hold the line {include_line(document, chapter)}: no book renders its blocks"
    summary_path = base / book_of(chapter) / "src" / "SUMMARY.md"
    try:
        summary = summary_path.read_text(encoding="utf-8")
    except OSError:
        summary = ""
    if f"({os.path.relpath(chapter, os.path.dirname(summary_path.relative_to(base)))})" not in summary:
        return f"{document}: {chapter} is not listed in {summary_path.relative_to(base)}: the book does not build it"
    return None


def check(pages, do_render, writers=None, root=None, out=sys.stdout, environ=None):
    """(exit code, summary line). Every failure is printed on its own line before the verdict."""
    writers = WRITERS if writers is None else writers
    declared = [(w, p) for w in writers for p in w.pages]
    targets = [relative_to_root(p, root) for p in pages] if pages else sorted({p for _w, p in declared})
    failures, blocks_seen, rendered, not_rendered, unregistered = [], 0, 0, 0, 0
    books = set()
    for page in targets:
        blocks = find_blocks(read_page(page, root), page)
        mine = [(b, writer_for(b.marker, writers)) for b in blocks]
        unregistered += sum(1 for _b, w in mine if w is None)
        for writer, declared_page in declared:
            if declared_page == page and not any(w is writer for _b, w in mine):
                failures.append(f"{page}: holds no block of {writer.key} ({writer.describe()})")
        if any(w is not None for _b, w in mine) and page in INCLUDED_DOCUMENTS:
            why = included_document_fault(page, root)
            if why:
                failures.append(why)
        for block, writer in mine:
            if writer is None:
                continue
            blocks_seen += 1
            if block.body:
                failures.append(f"{page}:{block.begin + 1}: the block of {writer.key} has a {len(block.body)}-line body "
                                f"in the tracked page; empty it: python3 scripts/mdbook_derived_blocks.py strip {page}")
            book = book_of(page)
            if book is None:
                failures.append(f"{page}: a registered block outside a book's src/ is rendered by no build")
            else:
                books.add(book)
            if do_render:
                ok, said = render(writer, root, block.marker, page)
                if ok:
                    rendered += 1
                elif not writer.required(environ):
                    not_rendered += 1
                    print(f"derived-blocks: NOT RENDERED HERE ({writer.needs}): {page}: {said}", file=out)
                else:
                    failures.append(f"{page}: the block of {writer.key} does not render: {said}")
    if not pages:
        # the whole population: every book registers the preprocessor, so a block moved into any book renders there
        books |= {toml.parent.relative_to((root or ROOT)) for toml in sorted(((root or ROOT) / "docs").glob("*/book.toml"))}
    for book in sorted(books):
        if not book_registers(book, root):
            failures.append(f"{book}/book.toml does not register the preprocessor ({PREPROCESSOR_TABLE} with "
                            f"{PREPROCESSOR_COMMAND} and {PREPROCESSOR_ORDER}): the built book would show an empty block")
    for line in failures:
        print(f"derived-blocks: FAIL: {line}", file=out)
    summary = (f"DERIVED-BLOCKS: pages={len(targets)} registered_blocks={blocks_seen} "
               f"rendered={rendered if do_render else 'not-asked'} not_rendered={not_rendered} "
               f"unregistered_blocks={unregistered} books={len(books)} failures={len(failures)}")
    return (1 if failures else 0), summary


def list_writers(out=sys.stdout):
    for writer in WRITERS:
        print(f"{writer.key}\t{writer.needs}\t{writer.command()}\t{','.join(writer.pages)}", file=out)


# --- self-test ------------------------------------------------------------------------------------------------------------

def self_test():
    scratch = ROOT / "rust" / "target" / "mdbook_derived_blocks_self_test"
    shutil.rmtree(scratch, ignore_errors=True)
    (scratch / "scripts").mkdir(parents=True)
    (scratch / "docs" / "b" / "src").mkdir(parents=True)
    (scratch / "docs" / "b" / "book.toml").write_text(
        f'[book]\ntitle = "b"\n\n{PREPROCESSOR_TABLE}\n{PREPROCESSOR_COMMAND}\n{PREPROCESSOR_ORDER}\n', encoding="utf-8")
    (scratch / "docs" / "c" / "src").mkdir(parents=True)
    (scratch / "docs" / "c" / "book.toml").write_text('[book]\ntitle = "c"\n', encoding="utf-8")
    good = "<!-- BEGIN DERIVED: t good -->"
    (scratch / "scripts" / "good.sh").write_text(f"printf '%s\\n' '{good}' '' '| a |' '' '{END_LINE}'\n")
    (scratch / "scripts" / "fails.sh").write_text("echo 'no binary here' >&2; exit 2\n")
    (scratch / "scripts" / "bare.sh").write_text("echo 'a table with no markers'\n")
    w_good = Writer("good", good, ("bash", "scripts/good.sh"), "tree", ("docs/b/src/p.md",))
    w_host = Writer("host", "<!-- BEGIN DERIVED: t host -->", ("bash", "scripts/fails.sh"), "host", ())
    w_tree_fail = Writer("treefail", "<!-- BEGIN DERIVED: t treefail -->", ("bash", "scripts/fails.sh"), "tree", ())
    w_bare = Writer("bare", "<!-- BEGIN DERIVED: t bare -->", ("bash", "scripts/bare.sh"), "tree", ())
    w_build = Writer("build", "<!-- BEGIN DERIVED: t build -->", ("bash", "scripts/fails.sh"), "build", ())
    writers = (w_good, w_host, w_tree_fail, w_bare, w_build)
    unregistered = "<!-- BEGIN DERIVED: t not-moved-yet -->"
    page = f"# P\n\nprose\n\n{good}\n{END_LINE}\n\n{unregistered}\nkept body\n{END_LINE}\n"
    expected = f"# P\n\nprose\n\n{good}\n\n| a |\n\n{END_LINE}\n\n{unregistered}\nkept body\n{END_LINE}\n"
    results = []

    def arm(name, ok):
        results.append((name, bool(ok)))

    def raises(fn):
        try:
            fn()
        except Refusal:
            return True
        return False

    def raises_value(fn):
        try:
            fn()
        except ValueError:
            return True
        return False

    text, failed = expand_text(page, "p.md", writers, scratch)
    arm("expand renders a registered empty block and leaves an unregistered one as it is", text == expected and not failed)
    arm("strip of the expansion gives the tracked page back", strip_text(text, "p.md", writers) == (page, 1))
    arm("strip leaves an unregistered body", "kept body" in strip_text(text, "p.md", writers)[0])
    arm("a registered block with a body is refused by expand",
        raises(lambda: expand_text(f"{good}\nold body\n{END_LINE}\n", "p.md", writers, scratch)))
    arm("registered_bodies names it, and only it",
        registered_bodies(f"{good}\nold\n{END_LINE}\n{unregistered}\nx\n{END_LINE}\n", "p", writers) == ["good"])
    arm("has_unregistered_body sees a page not yet moved, and not a moved one",
        has_unregistered_body(page, "p", writers) and not has_unregistered_body(f"{good}\n{END_LINE}\n", "p", writers))
    arm("a marker inside a fenced code block is not a block",
        find_blocks(f"```text\n{good}\nnot a body\n{END_LINE}\n```\n", "p") == [])
    arm("a marker in prose (not at a line start) is not a block", find_blocks(f"see `{good}` here\n", "p") == [])
    arm("a body may hold fences of its own",
        len(find_blocks(f"{unregistered}\n```rust\nfn x() {{}}\n```\n{END_LINE}\n", "p")) == 1)
    span_line = "  ```` `define M ```\\`\"`\" ```` in a group is accepted"
    arm("a line that opens with a code span of three or more backticks is no fence (the contract's line, REPO-HYGIENE.6)",
        len(find_blocks(f"{span_line}\n\n{good}\n{END_LINE}\n", "p")) == 1)
    arm("a line of backticks followed by text does not close a fence",
        find_blocks(f"```text\n```rust\n{good}\n{END_LINE}\n```\n", "p") == [])
    arm("a tilde fence holds a marker, and a backtick line inside it closes nothing",
        find_blocks(f"~~~\n```\n{good}\n{END_LINE}\n~~~\n", "p") == [])
    named_end = "<!-- END DERIVED some_writer.py -->"
    named = find_blocks(f"{unregistered}\nbody\n{named_end}\n", "p")
    arm("an END line that names its writer closes a block", len(named) == 1 and named[0].end_line == named_end)
    arm("a block closed by another writer's END line is refused by expand",
        raises(lambda: expand_text(f"{good}\n{named_end}\n", "p", writers, scratch)))
    arm("an END-like line with trailing text is not an END line", not END_RE.match(END_LINE + " x")
        and not END_RE.match("<!-- END DERIVED  -->"))
    arm("a block left open is refused", raises(lambda: find_blocks(f"{good}\nbody\n", "p")))
    arm("a BEGIN inside a block is refused", raises(lambda: find_blocks(f"{good}\n{unregistered}\n{END_LINE}\n", "p")))
    host_text, host_failed = expand_text(f"{w_host.marker}\n{END_LINE}\n", "p", writers, scratch)
    arm("a host block that cannot render shows a visible notice naming its command and why",
        "Not rendered in this build" in host_text and "scripts/fails.sh" in host_text and "no binary here" in host_text
        and len(host_failed) == 1)
    _t, tree_failed = expand_text(f"{w_tree_fail.marker}\n{END_LINE}\n", "p", writers, scratch)
    arm("a tree block that cannot render is reported", len(tree_failed) == 1 and tree_failed[0][0] is w_tree_fail)
    build_text, build_failed = expand_text(f"{w_build.marker}\n{END_LINE}\n", "p", writers, scratch, environ={})
    arm("a build block that cannot render shows a notice by default",
        "Not rendered in this build" in build_text and len(build_failed) == 1)
    build_text, build_failed = expand_text(f"{w_build.marker}\n{END_LINE}\n", "p", writers, scratch,
                                           environ={REQUIRE_BUILD: "1"})
    arm("a build block that cannot render, its class required, is left empty and reported",
        "Not rendered" not in build_text and len(build_failed) == 1)
    _t, bare_failed = expand_text(f"{w_bare.marker}\n{END_LINE}\n", "p", writers, scratch)
    arm("a writer that prints no block for its marker is a failure, not a splice", len(bare_failed) == 1)

    def run_protocol(content, environ=None):
        import io
        book = {"items": [{"Chapter": {"name": "P", "content": content, "path": "p.md", "source_path": "p.md",
                                       "sub_items": [{"Chapter": {"name": "Q", "content": content, "path": "q.md",
                                                                  "source_path": "q.md", "sub_items": []}}]}},
                          "Separator"]}
        sink, err = io.StringIO(), io.StringIO()
        real_err, sys.stderr = sys.stderr, err
        try:
            code = preprocess(io.StringIO(json.dumps([{"root": "."}, book])), sink, writers, scratch,
                              {} if environ is None else environ)
        finally:
            sys.stderr = real_err
        return code, sink.getvalue(), err.getvalue()

    code, out, _err = run_protocol(page)
    chapters = json.loads(out)["items"][0]["Chapter"] if code == 0 else {}
    arm("the protocol renders every chapter, nested ones included, and keeps a separator",
        code == 0 and chapters.get("content") == expected and chapters["sub_items"][0]["Chapter"]["content"] == expected
        and json.loads(out)["items"][1] == "Separator")
    code, out, err = run_protocol(f"{w_tree_fail.marker}\n{END_LINE}\n")
    arm("the protocol fails the build on a tree block that cannot render, and says why",
        code == 1 and out == "" and "ERROR" in err and "no binary here" in err)
    code, out, err = run_protocol(f"{w_host.marker}\n{END_LINE}\n")
    arm("the protocol builds on with a notice for a host block, and warns", code == 0 and "WARNING" in err)
    code, out, err = run_protocol(f"{w_build.marker}\n{END_LINE}\n")
    arm("the protocol builds on with a notice for a build block by default", code == 0 and "WARNING" in err)
    code, out, err = run_protocol(f"{w_build.marker}\n{END_LINE}\n", {REQUIRE_BUILD: "1"})
    arm("the protocol fails the build on a build block when the build class is required", code == 1 and "ERROR" in err)

    (scratch / "docs" / "b" / "src" / "p.md").write_text(page, encoding="utf-8")
    import io
    sink = io.StringIO()
    code, summary = check(["docs/b/src/p.md"], True, writers, scratch, sink)
    arm("check passes a stripped page in a registered book, and counts the unregistered block",
        code == 0 and "registered_blocks=1" in summary and "rendered=1" in summary and "unregistered_blocks=1" in summary)
    (scratch / "docs" / "b" / "src" / "p.md").write_text(expected, encoding="utf-8")
    code, summary = check(["docs/b/src/p.md"], False, writers, scratch, io.StringIO())
    arm("check fails a page whose registered block has a body", code == 1 and "failures=1" in summary)
    code, summary = check([str(scratch / "docs" / "b" / "src" / "p.md")], False, writers, scratch, io.StringIO())
    arm("check reads an absolute path under the root as the same page", code == 1 and "failures=1" in summary)
    arm("a path outside the root is refused", raises(lambda: check([str(ROOT.parent / "x.md")], False, writers, scratch,
                                                                   io.StringIO())))
    (scratch / "docs" / "b" / "src" / "p.md").write_text("# P\n\nno block\n", encoding="utf-8")
    code, summary = check([], False, writers, scratch, io.StringIO())
    arm("check fails a declared page that lost its block", code == 1)
    (scratch / "docs" / "c" / "src" / "p.md").write_text(f"{good}\n{END_LINE}\n", encoding="utf-8")
    sink = io.StringIO()
    code, summary = check(["docs/c/src/p.md"], False, writers, scratch, sink)
    arm("check fails a book that does not register the preprocessor", code == 1 and "does not register" in sink.getvalue())
    (scratch / "docs" / "c" / "src" / "p.md").unlink()
    (scratch / "docs" / "b" / "src" / "p.md").write_text(page, encoding="utf-8")
    sink = io.StringIO()
    code, summary = check([], False, writers, scratch, sink)
    arm("check of the whole population fails a book that holds no block and does not register the preprocessor",
        code == 1 and "docs/c/book.toml does not register" in sink.getvalue() and "books=2" in summary)
    (scratch / "docs" / "x.md").write_text(f"{good}\n{END_LINE}\n", encoding="utf-8")
    sink = io.StringIO()
    code, summary = check(["docs/x.md"], False, writers, scratch, sink)
    arm("check fails a registered block outside a book", code == 1 and "outside a book" in sink.getvalue())
    sink = io.StringIO()
    (scratch / "docs" / "b" / "src" / "h.md").write_text(f"{w_host.marker}\n{END_LINE}\n", encoding="utf-8")
    code, summary = check(["docs/b/src/h.md"], True, writers, scratch, sink)
    arm("check --render reports a host block it cannot render and does not fail on it",
        code == 0 and "not_rendered=1" in summary and "NOT RENDERED HERE (host)" in sink.getvalue())
    (scratch / "docs" / "b" / "src" / "u.md").write_text(f"{w_build.marker}\n{END_LINE}\n", encoding="utf-8")
    sink = io.StringIO()
    code, summary = check(["docs/b/src/u.md"], True, writers, scratch, sink, environ={})
    arm("check --render reports a build block it cannot render, by default",
        code == 0 and "not_rendered=1" in summary and "NOT RENDERED HERE (build)" in sink.getvalue())
    code, summary = check(["docs/b/src/u.md"], True, writers, scratch, io.StringIO(), environ={REQUIRE_BUILD: "1"})
    arm("check --render fails a build block it cannot render when the build class is required",
        code == 1 and "failures=1" in summary)
    host_required = check(["docs/b/src/h.md"], True, writers, scratch, io.StringIO(), environ={REQUIRE_BUILD: "1"})
    arm("requiring the build class never requires a host block", host_required[0] == 0)
    # a writer of many kinds of block: one pattern, the block's own marker and its page passed as whole arguments
    (scratch / "scripts" / "pat.sh").write_text(f"printf '%s\\n' \"$2\" '' \"page=$1\" '' '{END_LINE}'\n")
    w_pat = Writer("pat", None, ("bash", "scripts/pat.sh", "{page}", "{marker}"), "tree", (),
                   pattern=re.compile(r"<!-- BEGIN DERIVED: t pat [^>]*-->"))
    m1, m2 = "<!-- BEGIN DERIVED: t pat one -->", "<!-- BEGIN DERIVED: t pat two \"quoted\" $HOME -->"
    text, failed = expand_text(f"{m1}\n{END_LINE}\n{m2}\n{END_LINE}\n", "docs/b/src/q.md", (w_pat,), scratch)
    arm("a pattern writer renders each block for its own marker, passed whole (no shell), and for its page",
        not failed and text == f"{m1}\n\npage=docs/b/src/q.md\n\n{END_LINE}\n{m2}\n\npage=docs/b/src/q.md\n\n{END_LINE}\n")
    arm("a writer gives exactly one of marker and pattern",
        all(raises_value(lambda kw=kw: Writer("x", argv=(), needs="tree", pages=(), **kw)) for kw in
            ({"marker": None}, {"marker": good, "pattern": re.compile("x")})))
    import io as _io
    book_json = {"items": [{"Chapter": {"name": "P", "content": f"{m1}\n{END_LINE}\n", "path": "p.md",
                                        "source_path": "p.md", "sub_items": []}}]}
    sink = _io.StringIO()
    code = preprocess(_io.StringIO(json.dumps([{"root": str(scratch / "docs" / "b"), "config": {"book": {"src": "src"}}},
                                               book_json])), sink, (w_pat,), scratch, {})
    arm("the protocol names each chapter by its repository-relative page",
        code == 0 and "page=docs/b/src/p.md" in json.loads(sink.getvalue())["items"][0]["Chapter"]["content"])
    # a document outside every book, rendered by the chapter of a book that includes it
    saved = dict(INCLUDED_DOCUMENTS)
    try:
        INCLUDED_DOCUMENTS.clear()
        INCLUDED_DOCUMENTS["docs/contracts/x.md"] = "docs/b/src/x-chapter.md"
        (scratch / "docs" / "contracts").mkdir()
        (scratch / "docs" / "contracts" / "x.md").write_text(f"# X\n\n{good}\n{END_LINE}\n", encoding="utf-8")
        verdicts = []
        for step in ("no chapter", "no include", "not in SUMMARY", "complete"):
            if step == "no include":
                (scratch / "docs" / "b" / "src" / "x-chapter.md").write_text("# X\n", encoding="utf-8")
            if step == "not in SUMMARY":
                (scratch / "docs" / "b" / "src" / "x-chapter.md").write_text(
                    include_line("docs/contracts/x.md", "docs/b/src/x-chapter.md") + "\n", encoding="utf-8")
            if step == "complete":
                (scratch / "docs" / "b" / "src" / "SUMMARY.md").write_text("# S\n\n- [X](x-chapter.md)\n", encoding="utf-8")
            code, _summary = check(["docs/contracts/x.md"], False, writers, scratch, _io.StringIO())
            verdicts.append(code)
        arm("an included document's book must hold the chapter, its include line and its SUMMARY entry",
            verdicts == [1, 1, 1, 0] and include_line("docs/contracts/x.md", "docs/b/src/x-chapter.md")
            == "{{#include ../../contracts/x.md}}" and book_of("docs/contracts/x.md") == Path("docs/b"))
    finally:
        INCLUDED_DOCUMENTS.clear()
        INCLUDED_DOCUMENTS.update(saved)
    arm("book_of reads only docs/<book>/src/...",
        book_of("docs/book/src/a.md") == Path("docs/book") and book_of("docs/contracts/X.md") is None
        and book_of("docs/book/a.md") is None)
    arm("every real writer's marker (or pattern) opens a BEGIN line and every declared page is built by a book",
        all((w.marker or w.pattern.pattern).startswith(BEGIN_PREFIX) and all(book_of(p) for p in w.pages)
            for w in WRITERS))
    arm("the real registry has no duplicate marker or key, and no fixed marker another writer's pattern also matches",
        len({w.marker or w.pattern.pattern for w in WRITERS}) == len(WRITERS) == len({w.key for w in WRITERS})
        and not any(o is not w and o.matches(w.marker) for w in WRITERS if w.marker for o in WRITERS))
    listed = subprocess.run(["bash", "scripts/report_grammar_reference.sh", "--list"], cwd=ROOT, capture_output=True,
                            text=True)
    register = json.loads((ROOT / "rust/test_data/grammar_quality/done_bar_family_register_v0.json").read_text())
    arm("the registry's status writers are exactly the done-bar register's families, and the host ones among them",
        sorted(register["families"]) == sorted(STATUS_FAMILIES) and set(STATUS_HOST_FAMILIES) <= set(STATUS_FAMILIES))
    arm("the registry's Grammar Reference writers are exactly the families report_grammar_reference.sh lists",
        listed.returncode == 0 and sorted(line.split("\t")[0] for line in listed.stdout.splitlines() if line)
        == sorted(GRAMMAR_REFERENCE_FAMILIES))

    shutil.rmtree(scratch, ignore_errors=True)
    failed = [name for name, ok in results if not ok]
    for name, ok in results:
        print(f"  {'ok  ' if ok else 'FAIL'} {name}")
    print(f"DERIVED-BLOCKS-SELF-TEST: pass={len(results) - len(failed)} fail={len(failed)}")
    return 1 if failed else 0


def main(argv):
    try:
        if not argv:
            return preprocess(sys.stdin, sys.stdout)
        verb, rest = argv[0], argv[1:]
        if verb == "supports":
            return 0
        if verb == "--self-test":
            return self_test()
        if verb == "list":
            list_writers()
            return 0
        if verb == "expand" and len(rest) == 1:
            text, failed = expand_text(read_page(rest[0]), rest[0])
            for writer, reason in failed:
                print(f"derived-blocks: {'ERROR' if writer.required() else 'WARNING'}: {rest[0]}: {reason}",
                      file=sys.stderr)
            sys.stdout.write(text)
            return 1 if any(w.required() for w, _r in failed) else 0
        if verb == "strip" and rest:
            for page in rest:
                text, emptied = strip_text(read_page(page), page)
                if emptied:
                    (ROOT / page).write_text(text, encoding="utf-8")
                print(f"derived-blocks: {page}: {emptied} block body(ies) emptied")
            return 0
        if verb == "check":
            do_render = "--render" in rest
            code, summary = check([p for p in rest if p != "--render"], do_render)
            print(summary)
            return code
    except Refusal as error:
        print(f"derived-blocks: REFUSED: {error}", file=sys.stderr)
        return 2
    print(f"derived-blocks: REFUSED: unknown verb or arguments: {' '.join(argv)} (see the module docstring)",
          file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
