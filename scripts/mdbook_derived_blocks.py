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
FENCE = re.compile(r"^\s{0,3}(`{3,}|~{3,})")
PREPROCESSOR_TABLE = "[preprocessor.derived-blocks]"
PREPROCESSOR_COMMAND = 'command = "python3 -I ../../scripts/mdbook_derived_blocks.py"'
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
    """

    def __init__(self, key, marker, argv, needs, pages, end=END_LINE):
        if needs not in CLASSES:
            raise ValueError(f"writer {key}: needs must be one of {CLASSES}, not {needs!r}")
        if not END_RE.match(end):
            raise ValueError(f"writer {key}: {end!r} is not an END DERIVED line")
        self.key, self.marker, self.end = key, marker, end
        self.argv, self.needs, self.pages = tuple(argv), needs, tuple(pages)

    def command(self):
        return " ".join(self.argv)

    def required(self, environ=None):
        """True when a failure to render this writer's block fails the build: always for `tree`, for `build` only when
        PGEN_DERIVED_BLOCKS_REQUIRE_BUILD=1, never for `host`."""
        env = os.environ if environ is None else environ
        return self.needs == "tree" or (self.needs == "build" and env.get(REQUIRE_BUILD) == "1")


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
        opened = FENCE.match(line)
        if fence is not None:
            if opened and opened.group(1)[0] == fence[0] and len(opened.group(1)) >= len(fence):
                fence = None
            i += 1
            continue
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
        if marker == writer.marker:
            return writer
    return None


def render(writer, root=None):
    """(ok, text): the writer's block, or why it could not render. The text must be a block for the writer's marker."""
    try:
        done = subprocess.run(writer.argv, cwd=root or ROOT, capture_output=True, text=True, timeout=RENDER_TIMEOUT_S)
    except (OSError, subprocess.TimeoutExpired) as error:
        return False, f"`{writer.command()}` did not complete: {error}"
    out = done.stdout.rstrip("\n")
    if done.returncode != 0:
        said = (done.stderr.strip().splitlines() or ["(nothing on stderr)"])[-1]
        return False, f"`{writer.command()}` exited {done.returncode}: {said}"
    lines = out.split("\n")
    if lines[0] != writer.marker or lines[-1] != writer.end or len(lines) < 3:
        return False, (f"`{writer.command()}` printed no block for its marker (first line {lines[0][:80]!r}, "
                       f"last line {lines[-1][:80]!r}, {len(lines)} lines)")
    return True, out


def notice(writer, reason):
    """What a built page shows where a `host` block could not render: visible, and naming the command."""
    return "\n".join((
        writer.marker,
        "",
        f"> ⚠️ **Not rendered in this build.** This section is derived by `{writer.command()}` when the book is built, "
        f"and that command could not run here: {reason}. Build the book where its inputs exist.",
        "",
        writer.end,
    ))


def expand_text(text, where="page", writers=None, root=None, environ=None):
    """(text, failures): TEXT with every registered block rendered. A failure is (writer, reason); a block whose class is
    not required is replaced by its notice, a required one that failed is left empty and reported."""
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
        ok, rendered = render(writer, root)
        if not ok:
            failures.append((writer, rendered))
            if writer.required(environ):
                continue
            rendered = notice(writer, rendered)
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


def book_of(page):
    """The book directory a page belongs to (`docs/<book>/src/...` -> `docs/<book>`), or None for a page outside one."""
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
    section = text.split(PREPROCESSOR_TABLE, 1)[1].split("\n[", 1)[0]
    return PREPROCESSOR_COMMAND in section.split("\n")


# --- the mdBook protocol ------------------------------------------------------------------------------------------------

def preprocess(stream_in, stream_out, writers=None, root=None, environ=None):
    context, book = json.load(stream_in)
    del context  # the repository root comes from this script's own path, so a copy of the tree is read as itself
    failures = []

    def walk(items):
        for item in items:
            chapter = item.get("Chapter") if isinstance(item, dict) else None
            if not chapter:
                continue
            where = chapter.get("source_path") or chapter.get("path") or chapter.get("name", "chapter")
            content, failed = expand_text(chapter.get("content") or "", where, writers, root, environ)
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
                failures.append(f"{page}: holds no block of {writer.key} (its marker: {writer.marker})")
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
                ok, said = render(writer, root)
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
                            f"{PREPROCESSOR_COMMAND}): the built book would show an empty block")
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
        f'[book]\ntitle = "b"\n\n{PREPROCESSOR_TABLE}\n{PREPROCESSOR_COMMAND}\n', encoding="utf-8")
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
    arm("book_of reads only docs/<book>/src/...",
        book_of("docs/book/src/a.md") == Path("docs/book") and book_of("docs/contracts/X.md") is None
        and book_of("docs/book/a.md") is None)
    arm("every real writer's marker is a BEGIN line and every declared page is under a book's src/",
        all(w.marker.startswith(BEGIN_PREFIX) and w.marker.endswith("-->") and all(book_of(p) for p in w.pages)
            for w in WRITERS))
    arm("the real registry has no duplicate marker or key",
        len({w.marker for w in WRITERS}) == len(WRITERS) == len({w.key for w in WRITERS}))
    listed = subprocess.run(["bash", "scripts/report_grammar_reference.sh", "--list"], cwd=ROOT, capture_output=True,
                            text=True)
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
