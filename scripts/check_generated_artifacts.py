#!/usr/bin/env python3
"""Reject generated artifacts from staged additions or the complete Git index.

The director's rule of 2026-11-18 (docs/decisions/project_generated_artifacts_stay_out_of_git.md): a file a command
writes again is never Git tracked or committed, and previous tracking exempts nothing. Leaf REPO-HYGIENE.3.

The mechanism is the director's reusable one, copied from his policy repository (fsmgen, scripts/check_generated_artifacts.py
as of its commit 1cd61c576, 2026-11-18): the staged check reads Git INDEX BLOBS, so an ignore rule or a working-tree
substitution cannot hide a forced addition; --all-tracked reads the whole index and also reports unchanged legacy paths.
What is this repository's own: OUTPUT_PATTERNS, the --self-test, and the count line of --all-tracked.

  check_generated_artifacts.py               the staged additions and changes (a deletion passes), and the evidence
                                             bundles' two declarations held to the whole index: the pre-commit doctrine
  check_generated_artifacts.py --all-tracked the whole index: the migration's census; it FAILS while legacy outputs are tracked
  check_generated_artifacts.py --self-test   the classifier on authored and generated examples, and a forced addition
                                             staged in an alternate index under rust/target/ (the real index is untouched)

Do not describe a staged-only pass as complete compliance: legacy tracking is noncompliance until REPO-HYGIENE.3 removes it.
"""
import argparse
import fnmatch
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
HEADER_BYTES = 8192
sys.path.insert(0, str(ROOT / 'scripts'))
import mdbook_derived_blocks  # noqa: E402  (the block reader the books' preprocessor runs: one reading, never two)
DERIVED_DOCTRINES = '<!-- BEGIN DERIVED: scripts/report_doctrines.sh --markdown -->'  # a registered writer's marker
DERIVED_BODY = ('the body of a derived block, which the book renders when it is built (REPO-HYGIENE.3 item 9); empty it: '
                'python3 scripts/mdbook_derived_blocks.py strip ')

# Authored policy declarations, not an inventory generated from today's tree.
# Existing files in these output namespaces are migration debt, not exceptions.
# `*` crosses a `/` (fnmatch). A directory that also holds hand-adjudicated tables (stimuli/sv/characterization/) is
# declared file by file: its other files are classed by the leaf's inventory, not by a blanket pattern.
OUTPUT_PATTERNS = (
    'generated/*', 'target/*', 'rust/target/*', '*/__pycache__/*', '*/node_modules/*',
    'KNOWLEDGE_MAP.md', 'knowledge-map/generated/*',
    'docs/*-html/*',
    'docs/tasks/artifacts/*/readings_*.txt',
    # The census pages a script writes, bundle by bundle (PGEN-REPO-HYGIENE-0027). ⛔ Never `*/census*.md`: that pattern, in
    # force from PGEN-REPO-HYGIENE-0005, also named four pages a person wrote (directive_census, dpi_result_census,
    # tf_body_census, partial_typing_residue: the prose report of a census run at a past release). A name is not a
    # producer; scripts/tracked_inventory.py names the script beside each of these.
    'docs/tasks/artifacts/corpus_key_audit/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/answer_key_intended_invalid/after/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/ivtest_extension_flags/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/lrm_annex_a_gap/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/lrm_keyword_enumeration/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_tolerant_lane/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census*.md',
    'docs/tasks/artifacts/sv_corpus_grad/v2005_keyword_faithfulness/census.md',
    'docs/tasks/artifacts/sv_corpus_grad/v2005_rejects_valid/census.md',
    # The tables and pages of evidence bundles that a chain step writes, bundle by bundle as each is read (REPO-HYGIENE.3,
    # the bundles step (1)). The registers a person keeps beside them are NOT here (verdict_coverage/
    # permanent_deferral_ceilings.json, svpp_corpus_census/bank/MANIFEST.tsv, store_gate/before_census.json).
    'docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/coverage.md',
    'docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/coverage.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/strata.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/pipeline_coverage.tsv',
    # The per-frame stack-cost census, as per_frame_census.sh measured it on 2026-08-30 (debug) and 2026-08-31 (release).
    # STILL TRACKED: PER-FRAME-CENSUS-CURRENCY derives the published margins from the two captures, and the stamped
    # record beside them names both as inputs; they leave with that record's stamped block (REPO-HYGIENE.3 item 9).
    'docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/census_debug_96MiB.txt',
    'docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/census_release_96MiB.txt',
    # The audit of the explained rows, as stimuli/sv/audit_explained_svpp.py wrote it on 2026-08-10. STILL TRACKED: two
    # instruments read after/audit.tsv and no chain step writes it again; SV-CORPUS-GRAD.61 makes the audit a chain
    # step, and then the four leave. Declared here so that no commit can add to them.
    'docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/after/audit.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/after/summary.md',
    'docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/before/audit.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/before/summary.md',
    # The dark audit's tables and pages: two steps of the release chain write them (audit_dark_chained_only.py,
    # adjudicate_dark_worklist.py). The re-adjudication reads two of them and says NOT EVALUATED without them.
    'docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/audit.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/worklist.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/summary.md',
    'docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/adjudication.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/adjudication.md',
    # The two profile censuses' tables under the pipeline (census.py writes an absent one, as it does their pages).
    'docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_tolerant_lane/census.tsv',
    # The raw two-edition census's table and the production-parity table and page (their tools write an absent one).
    'docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/parity.tsv',
    'docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/parity.md',
    # The parse-cost baseline: what the instrument measures and the rebaseline adopts, and the family share its census
    # derives. What Git holds of a baseline is one line of adopted_baselines.tsv; the registers beside it
    # (accepted_rises.tsv, reach_markers.tsv, corpus_nodump.tsv) are kept by hand. None of those four is here.
    'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/cost.md',
    'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/entries.tsv',
    'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/rule_costs.tsv',
    'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/advisory.json',
    'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/family_share.json',
    'stimuli/sv/characterization/characterization*.md',
    'stimuli/sv/characterization/pipeline_characterization.md',
    'stimuli/sv/characterization/pipeline_readjudication.md',
    'stimuli/sv/characterization/store_gate_cache.tsv',
    'rust/test_data/grammar_quality/generated_reproducibility_v0.json',
    # Declared 2026-11-19 by the inventory's second pass (REPO-HYGIENE.3 item 2): each is written WHOLE by the script that
    # scripts/tracked_inventory.py names beside it (PRODUCERS). The hand-kept tables of the same directories are not here:
    # stimuli/sv/adjudication_repros/{MANIFEST,RESIDUAL_ROWS}.tsv, characterization/refuted_dispositions.tsv, and the
    # pinned stimuli/sv/parse_cost_sample.tsv.
    'stimuli/sv/characterization/adjudication_manifest*.tsv',
    'stimuli/sv/characterization/adjudication_summary*.md',
    'stimuli/sv/characterization/v2005_lane_files.tsv',
    'stimuli/sv/characterization/pipeline_readjudication.tsv',
    'stimuli/sv/characterization/clause_coverage.tsv',
    'stimuli/sv/characterization/clause_coverage.md',
    'stimuli/sv/characterization/rule_coverage_*.tsv',
    'stimuli/sv/characterization/rule_coverage_*.md',
    'stimuli/sv/characterization/rule_fire_partition_*.tsv',
    'stimuli/sv/characterization/rule_fire_partition_*.json',
    'stimuli/sv/pipeline_context.tsv',
    'stimuli/sv/pipeline_context_*.tsv',
    'stimuli/vhdl/characterization/characterization*.md',
    'regex_corpus_bundle/corpus/*.json',
    'regex_corpus_bundle/corpus/*.jsonl',
    'stability_test_results/*',
    # The standards' reference directories (REPO-HYGIENE.3, PGEN-REPO-HYGIENE-0025). The section text under <edition>/md and
    # <edition>/txt is an INPUT (converted from the IEEE document, which is not in Git). What tracked tools derive from
    # that text is not: the grammar extracts (tools/extract_grammar.py, extract_grammar_v2.py, create_clean_grammar.py),
    # the profile synthesis report (tools/extract_systemverilog_lrm_profiles.py), and the two-section leftovers of the
    # first conversion run at the Verilog directory's top level.
    'docs/verilog/grammar_*',
    'docs/verilog/md/*',
    'docs/verilog/txt/*',
    'docs/systemverilog/profiled_generation_report.json',
    # The JSON corpus's per-file results: json_corpus_bundle/scripts/run_json_corpus.sh --tsv writes the table whole
    # (PGEN-REPO-HYGIENE-0052; the inventory had called it "no producer in any tracked script": the bundle's README
    # gives the command). The dated analysis beside it, results/characterization.md, is a person's page.
    'json_corpus_bundle/results/json_corpus_results.tsv',
    # The Perl prototype's test tree (PGEN-REPO-HYGIENE-0053): what its own generators wrote and a commit of 2025-08-30
    # kept. tests/generate_test_input*.pl print the banner that opens final_test.txt and write `-o FILE` with the
    # `---` separator generated_input.txt has (tests/TEST_GUIDE.md gives that command); complex_test.txt and
    # hierarchical_test.txt hold their identifier list and random strings; the two files under tests/inputs/ open
    # with `# Generated with seed:` (the tool that printed it is not in the tree); the JSON names its generator,
    # ebnf_to_json.pl (not in the tree either), and the time of its run.
    'tests/final_test.txt',
    'tests/generated_input.txt',
    'tests/complex_test.txt',
    'tests/hierarchical_test.txt',
    'tests/inputs/generated_test_inputs.txt',
    'tests/inputs/final_test_inputs.txt',
    'test/grammars/advanced_return_annotations_test.json',
    '*.pyc', '*.pyo', '*.gcda', '*.gcno', '*.prof', '*.pack', '*.bundle', '*.log',
)
# Vendored third-party trees, kept as published: an upstream file is an INPUT whatever its first line or its first
# bytes say (a compressed test input, a file its own project generated). Authored declarations; a path here is read by
# no header and no signature rule. An output namespace above still wins: nothing of ours is written inside these trees.
VENDORED_INPUTS = (
    'regex_corpus_bundle/third_party/*',
    'json_corpus_bundle/third_party/*',
    'stimuli/sv/uvm/*',
)
# A parser one of the two retired Perl generators emitted says so in its own first lines (PGEN-REPO-HYGIENE-0053): `yapg`
# opened every output with its package line, and the template legacy/tools/ast_transform.pl filled opens a module, or
# its driver's `use` line, with a placeholder comment. Neither emitter is in the tree, so no path names their outputs:
# the line does. Measured on 2026-11-19 over the 6,151 tracked files: 48 carry one, all under tests/artifacts/ and
# tests/experimental/, and they had been classed as authored code by their suffix.
LEGACY_PARSER_LINE = re.compile(
    r'^(?:package yapg::GeneratedParser;|(?:package|use) \w+; # Placeholder, will be replaced by tools/ast_transform\.pl)\s*$'
)
LEGACY_PARSER_LINES = 8
OUTPUT_HEADER = re.compile(
    r'^\s*(?:#|//|--|/\*|\*|<!--)\s*(?:\*\*)?'
    r'(?:AUTO[- ]GENERATED\b|GENERATED FILE\b|(?:This file (?:is|was) )?generated by\b)',
    re.IGNORECASE,
)
# A PAGE that says, in its own first lines, that a command writes it (PGEN-REPO-HYGIENE-0051). OUTPUT_HEADER reads a
# comment; a Markdown page states it in plain text. Three forms, each the statement of a generator this repository has:
# "Generated by `…`", "DERIVED … do not edit" / "DERIVED. Re-run: …", and "Input: … generator: `…`". Measured before it
# was added: 10 of the 21 script-written pages the evidence bundles held carry one, and no other tracked page does (179
# bundle pages a person wrote, and every page outside the bundles). A page that only DESCRIBES produced material
# ("Produced by `probe.sh` beside this file", with a person's reading under it) does not match. A generator that
# states nothing is not seen here: the leaf's inventory reads the pages for that.
PAGE_STATEMENT = re.compile(
    r'^\s*(?:>\s*)?(?:⛔\s*)?(?:\*\*)?\s*'
    r'(?:Generated by `|DERIVED\b[^A-Za-z]{0,6}(?:do not edit|Re-run\b)|Input: .*\bgenerator: `)',
    re.IGNORECASE,
)
PAGE_STATEMENT_LINES = 14
BINARY_OUTPUTS = {
    b'\x7fELF': 'compiled ELF executable/object',
    b'\xcf\xfa\xed\xfe': 'compiled Mach-O executable/object',
    b'\xfe\xed\xfa\xcf': 'compiled Mach-O executable/object',
    b'PACK': 'Git pack',
    b'\x1f\x8b': 'compressed payload requiring source-provenance classification',
}


# The evidence bundles' SAVED OUTPUTS are declared in one file, docs/tasks/artifacts/.gitignore (REPO-HYGIENE.3, the
# bundles step (3)): what a closed experiment's run wrote beside its scripts and its hand-written pages. Git reads it as
# an ignore file; this hook reads the same lines, so a path Git ignores there is a path this hook refuses when it is
# added by force; and the leaf's inventory takes its first rule from this hook. One declaration, three readers.
# Two shapes of line only, both anchored: `/bundle/file` (that file) and `/bundle/dir/` (everything under it). A
# wildcard, a negation or an unanchored line is REFUSED: this reader would read it otherwise than Git does.
BUNDLE_DECLARATION = 'docs/tasks/artifacts/.gitignore'
BUNDLE_ROOT = 'docs/tasks/artifacts'


class DeclarationError(Exception):
    pass


def bundle_declared(text):
    """(files, directories) of a declaration file's text, as repository-relative paths."""
    files, directories = set(), []
    for number, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith('#'):
            continue
        if not line.startswith('/') or any(c in line for c in '*?[]!\\') or '//' in line or line in ('/', '//'):
            raise DeclarationError(f'{BUNDLE_DECLARATION}:{number}: `{line}` is neither `/bundle/file` nor `/bundle/dir/`')
        if line.endswith('/'):
            directories.append(BUNDLE_ROOT + line)
        else:
            files.add(BUNDLE_ROOT + line)
    return files, tuple(directories)


def read_bundle_declaration():
    """The saved outputs' declaration as the INDEX holds it: the tree the commit will create, as for the hand-kept one.

    Until PGEN-REPO-HYGIENE-0051 this read the WORKING TREE's file while the rows were read from the index. A commit that
    moves a file from "a person keeps it" to "a saved output" then met the new line beside the old row in this hook's
    own self-test, whose alternate index is HEAD's tree, and no such commit could pass. The working tree's file is read
    only where the index has none (a tree with no index entry for it yet).
    """
    shown = subprocess.run(['git', 'show', ':' + BUNDLE_DECLARATION], cwd=ROOT, capture_output=True)
    if shown.returncode == 0:
        return bundle_declared(shown.stdout.decode('utf-8'))
    path = ROOT / BUNDLE_DECLARATION
    if not path.is_file():
        return set(), ()
    return bundle_declared(path.read_text(encoding='utf-8'))


try:
    BUNDLE_FILES, BUNDLE_DIRECTORIES = read_bundle_declaration()
except DeclarationError as error:
    print(f'generated-artifacts: REFUSED: {error}', file=sys.stderr)
    sys.exit(2)


# What a PERSON keeps among a bundle's data files has ONE declaration too: docs/tasks/artifacts/HAND_KEPT.tsv
# (REPO-HYGIENE.3, PGEN-REPO-HYGIENE-0041). A register, a note, an input or a patch looks like a saved output by its
# name and often by its first line (a note with a tool's output pasted in opens with the tool's banner), so what tells
# them apart is a person who read the file and wrote one row: its path, its kind, what it is. A fifth kind since
# PGEN-REPO-HYGIENE-0045, `record`: one line per event, appended by the command that makes the event and never
# rewritten (an adopted baseline, the readings a release left, a re-derivation of a published table). It is what Git
# holds INSTEAD of the files such an event writes, and it is declared here like every other data file a bundle keeps. Two readers: this hook
# (below) and the leaf's inventory, which classes each row's file by its kind. Until this file existed the rows were
# twenty paths inside three rules of the inventory's source.
# The reader is strict, like the reader of the saved outputs' declaration: a line it cannot read is REFUSED, never
# skipped. A header row, then `path<TAB>kind<TAB>what`, the path relative to the bundles' directory and naming one
# file, the rows in ascending order of path (so a file is found by eye, and no path is written twice).
HAND_KEPT = 'docs/tasks/artifacts/HAND_KEPT.tsv'
HAND_KEPT_HEADER = ('path', 'kind', 'what')
HAND_KEPT_KINDS = ('register', 'note', 'input', 'patch', 'record')


def hand_kept(text):
    """{repository-relative path: (kind, what)} of the hand-kept declaration's text."""
    rows, header_seen, previous = {}, False, None
    for number, raw in enumerate(text.splitlines(), 1):
        if not raw.strip() or raw.startswith('#'):
            continue
        where = f'{HAND_KEPT}:{number}'
        cells = tuple(raw.split('\t'))
        if not header_seen:
            if cells != HAND_KEPT_HEADER:
                raise DeclarationError(f'{where}: the first row is not the header `' + '<TAB>'.join(HAND_KEPT_HEADER) + '`')
            header_seen = True
            continue
        if len(cells) != len(HAND_KEPT_HEADER):
            raise DeclarationError(f'{where}: {len(cells)} tab-separated cells, not path, kind and what')
        path, kind, what = cells
        if (not path or path != path.strip() or path.startswith('/') or path.endswith('/') or '//' in path
                or any(c in path for c in '*?[]!\\') or any(part in ('.', '..') for part in path.split('/'))):
            raise DeclarationError(f'{where}: `{path}` does not name one file relative to {BUNDLE_ROOT}/')
        if kind not in HAND_KEPT_KINDS:
            raise DeclarationError(f'{where}: the kind `{kind}` is none of ' + ', '.join(HAND_KEPT_KINDS))
        if not what.strip():
            raise DeclarationError(f'{where}: `{path}` has no words saying what it is')
        if previous is not None and path <= previous:
            raise DeclarationError(f'{where}: `{path}` is not after `{previous}` (the rows ascend by path; none is written twice)')
        previous = path
        rows[BUNDLE_ROOT + '/' + path] = (kind, what.strip())
    if not header_seen:
        raise DeclarationError(f'{HAND_KEPT}: no header row `' + '<TAB>'.join(HAND_KEPT_HEADER) + '`')
    return rows


def staged_hand_kept():
    """The declaration as the INDEX holds it: a row staged with this commit counts, an unstaged one does not.

    None when the index has no such file: a commit that would leave the bundles without the declaration is refused.
    """
    if not git('ls-files', '--', HAND_KEPT):
        return None
    return hand_kept(git('show', ':' + HAND_KEPT).decode('utf-8'))


def hand_kept_breaches(kept, tracked):
    """(path, reason) for each row that cannot be true: this hook calls its file an output, or the index holds no such file."""
    breaches = []
    for path in sorted(kept):
        reason = classify(path)
        if reason:
            breaches.append((path, HAND_KEPT + ' says a person keeps it, and it is ' + reason))
        elif path not in tracked:
            breaches.append((path, HAND_KEPT + ' names it and the index holds no such file: the row goes when the file goes'))
    return breaches


# EVERY tracked data file of an evidence bundle is DECLARED (REPO-HYGIENE.3). The 1,318 saved outputs that left Git in
# 2026-11 had been committed beside their scripts for months, and nothing asked what each was until a person read them
# one by one. First the question was put to a staged ADDITION (PGEN-REPO-HYGIENE-0038); since PGEN-REPO-HYGIENE-0050,
# when the last tracked data file had been read, it is put to the whole index, so that a row cannot be dropped while
# its file stays: a file under the bundles with a data suffix has a row in the hand-kept declaration (a file a person
# keeps, with what it is), or this hook calls it an output by its path (a saved output its bundle declares, which
# cannot be staged; one still tracked is the migration's debt and is counted by --all-tracked).
# A patch is asked too (PGEN-REPO-HYGIENE-0042): of the 18 patch files the bundles held, 17 were a person's code change
# and one was `diff` run over two generated parsers, which is a tool's output under a patch's name.
BUNDLE_DATA_SUFFIXES = ('.txt', '.tsv', '.csv', '.json', '.jsonl', '.log', '.out', '.sha256', '.dat', '.dump', '.trace',
                        '.patch', '.diff')
UNDECLARED_BUNDLE_DATA = ('a data file in an evidence bundle that ' + HAND_KEPT + ' does not name: a saved output is declared in '
                          + BUNDLE_DECLARATION + ' and not tracked; a file a person keeps has a row in ' + HAND_KEPT
                          + ' (its path, its kind: ' + ', '.join(HAND_KEPT_KINDS) + ', and what it is), staged with it')


def undeclared_bundle_data(paths, kept):
    """The paths under the bundles that are data by their suffix, have no row, and are no output by their path."""
    return sorted(path for path in paths
                  if path.startswith(BUNDLE_ROOT + '/') and path.endswith(BUNDLE_DATA_SUFFIXES)
                  and path != HAND_KEPT and path not in kept and classify(path) is None)


# THE OTHER HALF OF THE RULE (REPO-HYGIENE.4, PGEN-REPO-HYGIENE-0059). The director's sentence keeps "dependency
# declarations". A Cargo manifest declares RANGES; the lock file beside it is what says which versions a commit was
# built with. Cargo writes that file, and it is still an input: no command writes the same one again (2026-11-19: a
# fresh resolution of rust/Cargo.toml chose another version for 81 packages). A blanket ignore line hid all five
# lock files of this repository from its first commit. So the index is held to it: a tracked manifest outside the
# vendored trees has its lock tracked beside it. A workspace member, covered by its root's lock, would be refused
# here by name; there is none, and the rule learns the first one when it appears.
UNPINNED_MANIFEST = ('a tracked Cargo.toml with no tracked Cargo.lock beside it: no commit pins its dependency versions. '
                     'Add the lock file (and look for an ignore rule that hides it)')


def unpinned_manifests(paths):
    """The tracked Cargo manifests whose lock file the index does not hold. `paths` is every path of the index."""
    held = set(paths)
    return sorted(path for path in held
                  if path.rsplit('/', 1)[-1] == 'Cargo.toml'
                  and not any(fnmatch.fnmatchcase(path, pattern) for pattern in VENDORED_INPUTS)
                  and path[:-len('Cargo.toml')] + 'Cargo.lock' not in held)


def index_paths():
    return [path for path in git('ls-files', '-z').decode().split('\0') if path]


def tracked_bundle_paths():
    return {path for path in git('ls-files', '-z', '--', BUNDLE_ROOT).decode().split('\0') if path}


def classify(path, header=b''):
    if path in BUNDLE_FILES or any(path.startswith(directory) for directory in BUNDLE_DIRECTORIES):
        return 'a saved output its bundle declares: ' + BUNDLE_DECLARATION
    for pattern in OUTPUT_PATTERNS:
        if fnmatch.fnmatchcase(path, pattern):
            return 'generated destination/type: ' + pattern
    if any(fnmatch.fnmatchcase(path, pattern) for pattern in VENDORED_INPUTS):
        return None
    for magic, reason in BINARY_OUTPUTS.items():
        if header.startswith(magic):
            return reason
    text = header.decode('utf-8', errors='replace')
    if any(LEGACY_PARSER_LINE.match(line) for line in text.splitlines()[:LEGACY_PARSER_LINES]):
        return 'a parser a retired Perl generator emitted (its own first lines say so)'
    for line in text.splitlines()[:12]:
        stripped = line.strip()
        if not stripped or stripped.startswith('#!'):
            continue
        if OUTPUT_HEADER.match(line):
            return 'generated-file header'
        if not stripped.startswith(('#', '//', '--', '/*', '*', '<!--', '>')):
            break  # Do not misclassify a generator's embedded output template.
    if path.endswith('.md') and any(PAGE_STATEMENT.match(line) for line in text.splitlines()[:PAGE_STATEMENT_LINES]):
        return "a page whose own first lines say a command writes it"
    if text.lstrip().startswith('{'):
        keys = set(re.findall(r'"([a-z_]+)"\s*:', text))
        if 'producer' in keys and len(keys & {'stdout', 'stderr', 'sources', 'products', 'head', 'command', 'exit'}) >= 2:
            return 'diagnostic capture envelope'
    return None


def classify_page(path, text):
    """A staged Markdown page, read whole: the body of a registered derived block is generated content. A block the
    books' preprocessor cannot read is refused too, since the build would refuse it the same way."""
    try:
        bodies = mdbook_derived_blocks.registered_bodies(text, path)
    except mdbook_derived_blocks.Refusal as error:
        return 'a derived block the book build cannot read: ' + str(error)
    if bodies:
        return DERIVED_BODY + path + ' (writer: ' + ', '.join(bodies) + ')'
    return None


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT)


def indexed_entries(all_tracked):
    selected = None if all_tracked else set(git('diff', '--cached', '--name-only', '--diff-filter=ACMRT', '-z').decode().split('\0'))
    result = []
    for item in git('ls-files', '--stage', '-z').decode().split('\0'):
        if not item:
            continue
        metadata, path = item.split('\t', 1)
        mode, oid, stage = metadata.split()
        if selected is not None and path not in selected:
            continue
        if stage != '0':
            raise ValueError('unmerged index entry: ' + path)
        if mode == '160000':
            continue  # Read-only submodule integration metadata, never its files.
        result.append((path, oid))
    return result


def check_entries(entries):
    rejected = []
    reader = subprocess.Popen(['git', 'cat-file', '--batch'], cwd=ROOT,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    try:
        for path, oid in entries:
            reason = classify(path)
            if reason is None:
                reader.stdin.write((oid + '\n').encode())
                reader.stdin.flush()
                metadata = reader.stdout.readline().split()
                if len(metadata) != 3 or metadata[1] != b'blob':
                    raise ValueError('unreadable staged blob: ' + path)
                size = int(metadata[2])
                header = reader.stdout.read(min(size, HEADER_BYTES))
                whole = [header] if path.endswith('.md') else None  # a page is read whole: a block may sit anywhere
                remaining = size - len(header)
                while remaining:
                    chunk = reader.stdout.read(min(remaining, 65536))
                    if not chunk:
                        raise ValueError('truncated staged blob: ' + path)
                    if whole is not None:
                        whole.append(chunk)
                    remaining -= len(chunk)
                if reader.stdout.read(1) != b'\n':
                    raise ValueError('invalid staged blob framing: ' + path)
                reason = classify(path, header)
                if reason is None and whole is not None:
                    reason = classify_page(path, b''.join(whole).decode('utf-8', errors='replace'))
            if reason:
                rejected.append((path, reason))
    finally:
        reader.stdin.close()
        reader.stdout.close()
        code = reader.wait()
        if code:
            raise ValueError('Git staged-blob reader failed')
    return rejected


def self_test():
    """The classifier on examples, then a forced addition in an alternate index. Returns the number of failed cases."""
    global BUNDLE_DIRECTORIES
    failed = 0
    authored = {
        'rust/src/families/systemverilog/preprocessor.rs': b'//! The preprocessor.\n',
        'grammars/systemverilog_preprocessor.ebnf': b'# SystemVerilog preprocessor grammar\n',
        'scripts/a_generator.py': b'#!/usr/bin/env python3\nTEMPLATE = """\n# AUTO-GENERATED\n"""\n',
        'docs/tasks/SV-CORPUS-GRAD.md': b'# Task Tree\n',
        'docs/decisions/project_generated_artifacts_stay_out_of_git.md': b'---\nname: x\n---\n',
        'docs/systemverilog_preprocessor_parser_book/src/status-and-distance.md': b'# Status\n',
        'docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/README.md': b'# What a macro string means\n',
        # a person's page that DESCRIBES produced material is a person's page
        'docs/tasks/artifacts/engine_universal_services/es31_label_hoist/price.md': b'# The measured price\n\nProduced by `probe.sh` beside this file (two arms).\n',
        'docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/README.md': b'# The audit\n\nProduced by `stimuli/sv/audit_explained_svpp.py`. Both snapshots are a full census.\n',
        'docs/book/src/a-chapter.md': b'# A chapter\n\nThe table below is derived by a script; do not edit the block by hand.\n',
        'docs/tasks/artifacts/sv_corpus_grad/directive_census/census.md': b'# Compiler-directive lines the corpus writes\n',
        'docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/permanent_deferral_ceilings.json': b'{"register": "x"}\n',
        'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/adopted_baselines.tsv': b'adopted\tentries\n',
        'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/accepted_rises.tsv': b'# a register\n',
        'docs/tasks/artifacts/sv_corpus_grad/a_new_bundle/census.md': b'# a census reported by hand\n',
        'docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/run.sh': b'#!/bin/bash\n',
        'docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/texts/a1.sv': b'`define F(p) p\n',
        'docs/tasks/artifacts/sv_corpus_grad/svpp_ceremony_durations.tsv': b'release\twhole\n',
        'stimuli/sv/characterization/refuted_dispositions.tsv': b'suite\trelpath\tdisposition\tbasis\n',
        'stimuli/sv/adjudication_repros/MANIFEST.tsv': b'id\texpect\tclass\n',
        'stimuli/sv/parse_cost_sample.tsv': b'# the PINNED parse-cost sample\n',
        'stimuli/sv/pipeline_context.py': b'#!/usr/bin/env python3\n',
        # the Perl prototype's tree: a test a person wrote that LOADS a generated parser, a hand-written input, and a
        # script that quotes the generator's line below its first eight lines
        'tests/experimental/final_test.pl': b"#!/usr/bin/perl\nuse strict;\n# Load our generated parser\nrequire './practical_test_fixed_parser.pl';\n",
        'tests/artifacts/simple_lr_test.pl': b"#!/usr/bin/perl\nuse strict;\nuse warnings;\nuse lib '.';\nuse TestLRFixed;\n",
        'tests/quoted_test.txt': b'(hello "test string" world)\n',
        'tests/input/simple.txt': b'(test_data\n (simple_value 123)\n)\n',
        'tools/an_emitter.pl': b'#!/usr/bin/perl\n' + b'# a line\n' * 8 + b'package yapg::GeneratedParser;\n',
        'rust/test_data/grammar_quality/done_bar_family_register_v0.json': b'{"version": 1}\n',
        'Cargo.lock': b'# This file is automatically @generated by Cargo.\nversion = 4\n',
        'regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/testdata/grepinputC.gz': b'\x1f\x8b' + b'\0' * 16,
        'stimuli/sv/uvm/uvm-core/src/x.svh': b'// AUTO-GENERATED by the upstream project\n',
        'docs/verilog/2005/md/section-1-overview.md': b'# 1. Overview\n',
        'docs/verilog/2005/txt/sections_manifest.json': b'{"standard": "IEEE 1364-2005"}\n',
    }
    outputs = {
        'KNOWLEDGE_MAP.md': b'',
        'generated/systemverilog_preprocessor_parser.rs': b'',
        'rust/target/debug/ast_pipeline': b'',
        'docs/systemverilog_preprocessor_parser_book-html/index.html': b'',
        'docs/book-html/print.html': b'',
        'docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/readings_service_1_1_7_sv_2017.txt': b'',
        'docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census_sv_2023.md': b'',
        'docs/tasks/artifacts/sv_corpus_grad/answer_key_intended_invalid/after/census.md': b'',
        'stimuli/sv/characterization/characterization_sv2023.md': b'',
        'stimuli/sv/characterization/store_gate_cache.tsv': b'',
        'stimuli/sv/characterization/adjudication_manifest.tsv': b'',
        'stimuli/sv/characterization/adjudication_manifest_sv2023.tsv': b'',
        'stimuli/sv/characterization/adjudication_summary_v2005.md': b'',
        'stimuli/sv/characterization/rule_fire_partition_sv_2017.json': b'',
        'stimuli/sv/pipeline_context.tsv': b'',
        'stimuli/sv/pipeline_context_fragments.tsv': b'',
        'stimuli/vhdl/characterization/characterization.md': b'',
        'regex_corpus_bundle/corpus/pcre2/canonical/cases.jsonl': b'',
        'stability_test_results/stability_test_report.txt': b'',
        'stability_test_results/arithmetic.ebnf': b'expr := term\n',
        'docs/verilog/grammar_clean.ebnf': b'',
        'docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/coverage.tsv': b'',
        'docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/parity.tsv': b'',
        'docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/adjudication.md': b'',
        'docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_tolerant_lane/census.tsv': b'',
        'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/entries.tsv': b'',
        'docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/family_share.json': b'',
        'docs/verilog/md/section-2-normative-references.md': b'',
        'docs/systemverilog/profiled_generation_report.json': b'',
        'docs/tasks/artifacts/x/measurement.tsv.gz': b'\x1f\x8b' + b'\0' * 16,
        # a page whose own first lines say a command writes it, in the three forms this repository's generators use
        'docs/tasks/artifacts/x/after/characterization.md': b'# SV external corpus\n\nGenerated by `stimuli/run_external_corpus.sh sv 60 8 0` against `parseability_probe`.\n',
        'docs/tasks/artifacts/x/a_table.md': b'# L4 punctuation adjudication\n\n\xe2\x9b\x94 **DERIVED \xe2\x80\x94 do not edit by hand.** Regenerate with\n',
        'docs/tasks/artifacts/x/provenance.md': b'# Answer-key provenance census\n\n> DERIVED. Re-run: `python3 x.py`\n',
        'docs/tasks/artifacts/x/before/summary.md': b'# SV adjudication summary\n\nInput: `results.tsv` (16336 rows); generator: `stimuli/sv/adjudicate_external_corpus.py` (deterministic).\n',
        'rust/test_data/grammar_quality/generated_reproducibility_v0.json': b'',
        'notes/a_run.log': b'',
        'src/renamed.rs': b'// AUTO-GENERATED -- DO NOT EDIT\n',
        # a parser a retired Perl generator emitted, under any name: its first lines are the generator's
        'tests/experimental/simple_parser_fixed.pl': b'package yapg::GeneratedParser;\nuse strict;\nuse warnings;\n',
        'anywhere/renamed_parser.pl': b'package yapg::GeneratedParser;\n',
        'tests/artifacts/TestReturns.pm': b'package TestReturns; # Placeholder, will be replaced by tools/ast_transform.pl\nuse strict;\n',
        'tests/artifacts/TestReturns.pl': b'#!/usr/bin/env perl\nuse strict;\nuse warnings;\nuse FindBin qw($RealBin);\nuse lib $RealBin;\nuse TestReturns; # Placeholder, will be replaced by tools/ast_transform.pl\n',
        'tests/final_test.txt': b'=== Generated Test Inputs ===\n(  test)\n',
        'tests/inputs/generated_test_inputs.txt': b'# Generated with seed: 123\n',
        'test/grammars/advanced_return_annotations_test.json': b'{"grammar_name":"x","metadata":{"generator":"ebnf_to_json.pl"}}',
        'notes/renamed.data': b'PACK' + b'\0' * 16,
        'inputs/renamed.bin': b'\xcf\xfa\xed\xfe' + b'\0' * 16,
        'renamed.json': b'{"producer":"tool", "command":[], "exit":0, "stdout":"ok"}',
    }
    # a manifest and its lock: the function on lists of paths
    lock_cases = (
        ('each manifest has its lock', ['rust/Cargo.toml', 'rust/Cargo.lock', 'a/b/Cargo.toml', 'a/b/Cargo.lock', 'Cargo.toml', 'Cargo.lock'], []),
        ('a manifest alone', ['rust/Cargo.toml', 'rust/Cargo.lock', 'tools/x/Cargo.toml'], ['tools/x/Cargo.toml']),
        ('a lock in another directory does not pin it', ['a/Cargo.toml', 'b/Cargo.lock'], ['a/Cargo.toml']),
        ('the root manifest alone', ['Cargo.toml', 'rust/Cargo.lock'], ['Cargo.toml']),
        ('a vendored tree keeps what its upstream ships', ['regex_corpus_bundle/third_party/upstream/x/Cargo.toml', 'stimuli/sv/uvm/y/Cargo.toml'], []),
        ('a file whose name only ends like a manifest', ['docs/NotCargo.toml', 'x/Cargo.toml.orig'], []),
    )
    for label, paths, want in lock_cases:
        if unpinned_manifests(paths) != want:
            print(f'self-test: FAIL: {label}: {unpinned_manifests(paths)}', file=sys.stderr); failed += 1
    for path, data in authored.items():
        if classify(path, data) is not None:
            print('self-test: FAIL: authored example classed as an output: ' + path, file=sys.stderr); failed += 1
    for path, data in outputs.items():
        if classify(path, data) is None:
            print('self-test: FAIL: output example not classed: ' + path, file=sys.stderr); failed += 1
    # the bundles' declaration: two shapes of line and nothing else; a declared file is an output, its neighbour is not
    declaration_cases = 1
    files, directories = bundle_declared('# a comment\n\n/k3/bench_base_r1.txt\n/k3/logs/\n')
    if files != {'docs/tasks/artifacts/k3/bench_base_r1.txt'} or directories != ('docs/tasks/artifacts/k3/logs/',):
        print(f'self-test: FAIL: the declaration reader read {files} {directories}', file=sys.stderr); failed += 1
    for bad in ('k3/bench.txt', '/k3/*.txt', '!/k3/keep.md', '/k3/[ab].txt', '/k3//x.txt', '/'):
        declaration_cases += 1
        try:
            bundle_declared(bad + '\n')
            print('self-test: FAIL: the declaration reader took the line: ' + bad, file=sys.stderr); failed += 1
        except DeclarationError:
            pass
    saved_files, saved_directories = set(BUNDLE_FILES), BUNDLE_DIRECTORIES
    try:
        BUNDLE_FILES.clear(); BUNDLE_FILES.update(files); BUNDLE_DIRECTORIES = directories
        for path, want in (('docs/tasks/artifacts/k3/bench_base_r1.txt', True), ('docs/tasks/artifacts/k3/logs/run1/a.txt', True),
                           ('docs/tasks/artifacts/k3/step0_analysis.md', False), ('docs/tasks/artifacts/k3/bench_base_r1.txt.md', False),
                           ('docs/tasks/artifacts/k3/logs_of_mine.txt', False)):
            declaration_cases += 1
            if (classify(path, b'') is not None) != want:
                print(f'self-test: FAIL: under the declaration {path} read {classify(path, b"")!r}', file=sys.stderr); failed += 1
    finally:
        BUNDLE_FILES.clear(); BUNDLE_FILES.update(saved_files); BUNDLE_DIRECTORIES = saved_directories
    # the declaration of what a person keeps: a header, then path, kind and what; a line the reader cannot read is refused
    header = '\t'.join(HAND_KEPT_HEADER) + '\n'
    declaration_cases += 1
    kept = hand_kept('# what a person keeps\n\n' + header + 't/in.txt\tinput\ta text the probe parses\n'
                     + 't/kept_register.tsv\tregister\tone row per decision \n')
    if kept != {'docs/tasks/artifacts/t/in.txt': ('input', 'a text the probe parses'),
                'docs/tasks/artifacts/t/kept_register.tsv': ('register', 'one row per decision')}:
        print(f'self-test: FAIL: the hand-kept reader read {kept}', file=sys.stderr); failed += 1
    for label, bad in (('no header row', 't/a.txt\tnote\tx\n'), ('comments and no header', '# what a person keeps\n'),
                       ('two cells', header + 't/a.txt\tnote\n'), ('four cells', header + 't/a.txt\tnote\tx\ty\n'),
                       ('a kind that is none of the five', header + 't/a.txt\toutput\tx\n'), ('no words', header + 't/a.txt\tnote\t \n'),
                       ('an anchored path', header + '/t/a.txt\tnote\tx\n'), ('a path that climbs', header + 't/../a.txt\tnote\tx\n'),
                       ('a pattern', header + 't/*.txt\tnote\tx\n'), ('a directory', header + 't/notes/\tnote\tx\n'),
                       ('rows out of order', header + 't/b.txt\tnote\tx\nt/a.txt\tnote\tx\n'),
                       ('a path written twice', header + 't/a.txt\tnote\tx\nt/a.txt\tinput\tx\n')):
        declaration_cases += 1
        try:
            hand_kept(bad)
            print('self-test: FAIL: the hand-kept reader took ' + label, file=sys.stderr); failed += 1
        except DeclarationError:
            pass
    # a row that cannot be true: its file is an output by this hook's own reading, or the index holds no such file
    declaration_cases += 1
    got = hand_kept_breaches(dict(kept, **{'docs/tasks/artifacts/t/readings_1.txt': ('note', 'x')}), {'docs/tasks/artifacts/t/in.txt'})
    if ([path for path, _reason in got] != ['docs/tasks/artifacts/t/kept_register.tsv', 'docs/tasks/artifacts/t/readings_1.txt']
            or 'the index holds no such file' not in got[0][1] or 'says a person keeps it, and it is generated destination' not in got[1][1]):
        print(f'self-test: FAIL: the hand-kept rows that cannot be true read {got}', file=sys.stderr); failed += 1
    # a data file in a bundle: refused unless the declaration names its path; a page, a script, a test text, the
    # declaration itself and a file this hook calls an output by its path (a log, a readings file) are not asked here
    tracked_now = ['docs/tasks/artifacts/t/kept_register.tsv', 'docs/tasks/artifacts/t/new_table.tsv', 'docs/tasks/artifacts/t/run.log',
                   'docs/tasks/artifacts/t/README.md', 'docs/tasks/artifacts/t/probe.sh', 'docs/tasks/artifacts/t/case.sv',
                   'docs/tasks/artifacts/.gitignore', 'stimuli/sv/a_table.tsv', 'docs/tasks/artifacts/t/kept_register.tsv.txt', HAND_KEPT,
                   'docs/tasks/artifacts/t/emission_before_after.diff', 'docs/tasks/artifacts/t/refused_change.patch', 'rust/a_change.patch',
                   'docs/tasks/artifacts/t/readings_1_0_25.txt']
    declaration_cases += 1
    got = undeclared_bundle_data(tracked_now, dict(kept, **{'docs/tasks/artifacts/t/refused_change.patch': ('patch', 'a refused change')}))
    if got != ['docs/tasks/artifacts/t/emission_before_after.diff', 'docs/tasks/artifacts/t/kept_register.tsv.txt',
               'docs/tasks/artifacts/t/new_table.tsv']:
        print(f'self-test: FAIL: the undeclared-bundle-data rule read {got}', file=sys.stderr); failed += 1
    declaration_cases += 1
    if undeclared_bundle_data(tracked_now, {}) != sorted(p for p in tracked_now if p.startswith('docs/tasks/artifacts/t/')
                                                         and p.endswith(('.tsv', '.tsv.txt', '.diff', '.patch'))):
        print('self-test: FAIL: with nothing declared every bundle data file is undeclared, and the declaration is not asked', file=sys.stderr); failed += 1
    # a forced addition, in an alternate index and object store under ignored rust/target/: the real index is untouched
    parent = ROOT / 'rust/target/generated_artifacts_gate'
    parent.mkdir(parents=True, exist_ok=True)
    index_path = Path(subprocess.check_output(['git', 'rev-parse', '--git-path', 'index'], cwd=ROOT, text=True).strip())
    if not index_path.is_absolute():
        index_path = ROOT / index_path
    before = hashlib.sha256(index_path.read_bytes()).hexdigest()
    objects = subprocess.check_output(['git', 'rev-parse', '--path-format=absolute', '--git-path', 'objects'], cwd=ROOT, text=True).strip()
    with tempfile.TemporaryDirectory(prefix='alt-', dir=parent) as raw:
        directory = Path(raw)
        (directory / 'objects').mkdir()
        env = dict(os.environ, GIT_INDEX_FILE=str(directory / 'index'), GIT_OBJECT_DIRECTORY=str(directory / 'objects'),
                   GIT_ALTERNATE_OBJECT_DIRECTORIES=objects)

        def alt(*args, data=None):
            return subprocess.check_output(['git', *args], cwd=ROOT, env=env, input=data)

        def staged():
            return subprocess.run([sys.executable, '-B', str(Path(__file__).resolve())], cwd=ROOT, env=env, text=True, capture_output=True)

        def stage(path, data):
            oid = alt('hash-object', '-w', '--stdin', data=data).decode().strip()
            alt('update-index', '--add', '--cacheinfo', '100644,' + oid + ',' + path)

        def from_head():
            """The alternate index as HEAD's tree; a HEAD older than the hand-kept declaration gets one with no row."""
            alt('read-tree', 'HEAD')
            if not alt('ls-files', '--', HAND_KEPT):
                stage(HAND_KEPT, header.encode())

        def declaring(rows, without=()):
            """Stage the index's declaration with these rows added and those rows dropped, in order."""
            table = hand_kept(alt('show', ':' + HAND_KEPT).decode('utf-8'))
            table.update({BUNDLE_ROOT + '/' + path: row for path, row in rows.items()})
            for path in without:
                del table[BUNDLE_ROOT + '/' + path]
            stage(HAND_KEPT, (header + ''.join(f'{path[len(BUNDLE_ROOT) + 1:]}\t{kind}\t{what}\n'
                                               for path, (kind, what) in sorted(table.items()))).encode())

        new_table = 'docs/tasks/artifacts/k3_constants/a_new_table_nobody_classed.tsv'
        kept_in_head = 'carrier_core/battery_summary.txt'   # a row and a tracked file of HEAD's tree
        cases = (
            ('an ignored file added by force', None, b'negative fixture: a generated output must be refused\n', 'generated destination/type'),
            ('a generated header under an authored name', 'notes/renamed_source.rs', b'// AUTO-GENERATED -- DO NOT EDIT\n', 'generated-file header'),
            ('a book render', 'docs/systemverilog_preprocessor_parser_book-html/forced.html', b'<html></html>\n', 'generated destination/type: docs/*-html/*'),
            ('the Knowledge Map', 'KNOWLEDGE_MAP.md', b'# Knowledge Map\n', 'generated destination/type: KNOWLEDGE_MAP.md'),
            ('a Knowledge Map topic shard', 'knowledge-map/generated/engine.md', b'# Knowledge Map: `engine`\n', 'generated destination/type: knowledge-map/generated/*'),
            ('a readings file', 'docs/tasks/artifacts/sv_corpus_grad/x/readings_forced.txt', b'TOTAL\n', 'generated destination/type'),
            ("a bundle's declared saved output", 'docs/tasks/artifacts/k3_constants/bench_base_r1.txt', b'# Regex parse perf probe\n', 'a saved output its bundle declares'),
            ('a new table in a bundle that the declaration does not name', new_table, b'rule\tentries\n', 'a data file in an evidence bundle that ' + HAND_KEPT + ' does not name'),
            # Until PGEN-REPO-HYGIENE-0041 the rule searched the inventory's SOURCE TEXT for the quoted path, and that
            # source quotes this very path in its self-test, as its example of a file nobody has read: it was accepted.
            ('a new file whose path the inventory quotes as an unread example',
             'docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/declarations_0214.json', b'{"change": "x"}\n',
             'a data file in an evidence bundle that ' + HAND_KEPT + ' does not name'),
            # REPO-HYGIENE.3 item 9: a rendering pasted back into a page, past the header's 8 KB, is refused by its writer
            ('the body of a registered derived block, far into a page', 'docs/book/src/the-enforced-doctrines.md',
             (b'# The enforced doctrines\n\n' + b'prose\n' * 3000 + DERIVED_DOCTRINES.encode() + b'\n| a row |\n<!-- END DERIVED -->\n'),
             'the body of a derived block'),
            ('a derived block the book build cannot read', 'docs/book/src/an-open-block.md',
             b'# P\n\n' + DERIVED_DOCTRINES.encode() + b'\nnever closed\n', 'a derived block the book build cannot read'),
        )
        from_head()
        clean = staged()
        if clean.returncode != 0:
            print('self-test: FAIL: an index equal to HEAD is refused as a staged set: ' + clean.stderr[:200], file=sys.stderr); failed += 1
        for label, path, data, want in cases:
            from_head()
            if path is None:
                forced = directory / 'forced-output.log'
                forced.write_bytes(data)
                path = forced.relative_to(ROOT).as_posix()
                if subprocess.run(['git', 'check-ignore', '-q', '--', path], cwd=ROOT).returncode != 0:
                    print('self-test: FAIL: the fixture path is not ignored: ' + path, file=sys.stderr); failed += 1
                alt('add', '-f', '--', path)
            else:
                stage(path, data)
            result = staged()
            if result.returncode != 1 or path not in result.stderr or want not in result.stderr:
                print(f'self-test: FAIL: {label}: rc={result.returncode} {result.stderr[:200]}', file=sys.stderr); failed += 1
        # the same page with its block emptied, and an unregistered block that keeps its body, are accepted
        from_head()
        stage('docs/book/src/the-enforced-doctrines.md', (b'# P\n\n' + DERIVED_DOCTRINES.encode() + b'\n<!-- END DERIVED -->\n'
                                                         b'\n<!-- BEGIN DERIVED: a writer item 9 has not moved -->\nbody\n<!-- END DERIVED -->\n'))
        result = staged()
        if result.returncode != 0:
            print(f'self-test: FAIL: an emptied block is refused: rc={result.returncode} {result.stderr[:300]}', file=sys.stderr); failed += 1
        # the declaration, staged: the same new table with its row is accepted; a row that cannot be true is refused; a
        # declaration the reader cannot read stops the commit with exit 2; an index without the declaration is refused
        kept_cases = (
            ('a new table whose row is staged with it', {new_table: b'rule\tentries\n'},
             lambda: declaring({'k3_constants/a_new_table_nobody_classed.tsv': ('register', 'a table of this self-test')}), 0, ''),
            ('a row for a file the index lacks', {},
             lambda: declaring({'k3_constants/zz_a_file_nobody_added.tsv': ('note', 'x')}), 1, 'the index holds no such file'),
            ('a row for a declared saved output', {},
             lambda: declaring({'k3_constants/bench_base_r1.txt': ('note', 'x')}), 1, 'says a person keeps it, and it is a saved output its bundle declares'),
            ('a declaration with a kind that is none of the five', {},
             lambda: stage(HAND_KEPT, (header + 'k3_constants/x.txt\tcapture\tx\n').encode()), 2, 'REFUSED'),
            ('an index without the declaration', {},
             lambda: alt('update-index', '--force-remove', '--', HAND_KEPT), 1, 'is not in the index'),
            # the saved outputs' declaration is read from the index too: a line staged with a forced addition names it
            ('a file its staged ignore line declares, added by force', {new_table: b'rule\tentries\n'},
             lambda: stage(BUNDLE_DECLARATION, alt('show', ':' + BUNDLE_DECLARATION) + b'/k3_constants/a_new_table_nobody_classed.tsv\n'),
             1, new_table + ': a saved output its bundle declares'),
            # ... and a file can move from kept to saved output in ONE commit: its line in, its row and its tracking out
            ('a kept file becomes a saved output in one commit', {},
             lambda: (stage(BUNDLE_DECLARATION, alt('show', ':' + BUNDLE_DECLARATION) + ('/' + kept_in_head + '\n').encode()),
                      declaring({}, without=(kept_in_head,)),
                      alt('update-index', '--force-remove', '--', BUNDLE_ROOT + '/' + kept_in_head)), 0, ''),
            # the whole index is held, not only what a commit adds: a row dropped while its file stays tracked
            ('a row dropped while its file stays', {},
             lambda: declaring({}, without=(kept_in_head,)), 1,
             BUNDLE_ROOT + '/' + kept_in_head + ': a data file in an evidence bundle that ' + HAND_KEPT + ' does not name'),
        )
        for label, files, declare, want_rc, want in kept_cases:
            from_head()
            for path, data in files.items():
                stage(path, data)
            declare()
            result = staged()
            if result.returncode != want_rc or want not in result.stderr:
                print(f'self-test: FAIL: {label}: rc={result.returncode} {result.stderr[:300]}', file=sys.stderr); failed += 1
        # the whole index is held to the lock rule too: HEAD's index with one lock file taken out is refused, by name
        from_head()
        lock_cases_on_index = 0
        manifests = [p for p in alt('ls-files', '-z').decode().split('\0') if p.rsplit('/', 1)[-1] == 'Cargo.toml'
                     and not any(fnmatch.fnmatchcase(p, pattern) for pattern in VENDORED_INPUTS)]
        if manifests:
            lock_cases_on_index = 1
            lock = manifests[0][:-len('Cargo.toml')] + 'Cargo.lock'
            alt('update-index', '--force-remove', '--', lock)
            result = staged()
            if result.returncode != 1 or (manifests[0] + ': a tracked Cargo.toml with no tracked Cargo.lock beside it') not in result.stderr:
                print(f'self-test: FAIL: a manifest whose lock left the index: rc={result.returncode} {result.stderr[:300]}', file=sys.stderr); failed += 1
        # a deletion of a tracked output passes: the migration removes tracking through this same hook
        from_head()
        tracked = [p for p in alt('ls-files', '-z').decode().split('\0') if p and classify(p) is not None]
        if tracked:
            alt('update-index', '--force-remove', '--', tracked[0])
            result = staged()
            if result.returncode != 0:
                print('self-test: FAIL: removing the tracking of an output is refused: ' + result.stderr[:200], file=sys.stderr); failed += 1
    if hashlib.sha256(index_path.read_bytes()).hexdigest() != before:
        print('self-test: FAIL: the real index changed', file=sys.stderr); failed += 1
    cases_run = (len(authored) + len(outputs) + declaration_cases + 1 + len(cases) + 1 + len(kept_cases) + (1 if tracked else 0) + 1
                 + len(lock_cases) + lock_cases_on_index)
    print(f'generated-artifacts: self-test {"OK" if not failed else "FAILED"}: {cases_run} cases, {failed} failed')
    # the line a gate reads (scripts/check_sv_ceremony_instruments.sh holds this self-test to a floor since -0040)
    print(f'GENERATED-ARTIFACTS-SELF-TEST: pass={cases_run - failed} fail={failed}')
    return failed


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--all-tracked', action='store_true',
                        help='check the entire index, including unchanged legacy outputs')
    parser.add_argument('--self-test', action='store_true', help='run the classifier and forced-addition cases')
    parser.add_argument('--list', action='store_true', help='with --all-tracked: print every path, not the first 25')
    args = parser.parse_args()
    if args.self_test:
        return 1 if self_test() else 0
    try:
        rejected = check_entries(indexed_entries(args.all_tracked))
        kept = staged_hand_kept()
        if kept is None:
            rejected.append((HAND_KEPT, 'the declaration of what a person keeps among the bundles\' data files is not in the index'))
            kept = {}
        tracked = tracked_bundle_paths()
        rejected += hand_kept_breaches(kept, tracked)
        rejected += [(path, UNDECLARED_BUNDLE_DATA) for path in undeclared_bundle_data(tracked, kept)]
        rejected += [(path, UNPINNED_MANIFEST) for path in unpinned_manifests(index_paths())]
    except DeclarationError as error:
        print(f'generated-artifacts: REFUSED: {error}', file=sys.stderr)
        return 2
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print('generated-artifacts: ERROR: ' + str(error), file=sys.stderr)
        return 2
    if rejected:
        scope = 'complete index' if args.all_tracked else "staged additions/changes, and the bundles' declarations held to the index"
        print(f'generated-artifacts: FAIL: {len(rejected)} refused path(s) in {scope}', file=sys.stderr)
        limit = len(rejected) if args.list else 25
        for path, reason in rejected[:limit]:
            print(f'  {path}: {reason}', file=sys.stderr)
        if len(rejected) > limit:
            print(f'  {len(rejected) - limit} more path(s): --all-tracked --list prints every one', file=sys.stderr)
        if args.all_tracked:
            by_reason = {}
            for _path, reason in rejected:
                by_reason[reason] = by_reason.get(reason, 0) + 1
            for reason, count in sorted(by_reason.items(), key=lambda item: -item[1]):
                print(f'GENERATED-TRACKED: {count} {reason}', file=sys.stderr)
        return 1
    scope = 'complete index' if args.all_tracked else ("staged additions/changes, and the bundles' declarations held to the index; "
                                                        'legacy full-index compliance is a separate check (--all-tracked)')
    print('generated-artifacts: OK: ' + scope)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
