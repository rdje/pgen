#!/usr/bin/env python3
"""Reject generated artifacts from staged additions or the complete Git index.

The director's rule of 2026-11-18 (docs/decisions/project_generated_artifacts_stay_out_of_git.md): a file a command
writes again is never Git tracked or committed, and previous tracking exempts nothing. Leaf REPO-HYGIENE.3.

The mechanism is the director's reusable one, copied from his policy repository (fsmgen, scripts/check_generated_artifacts.py
as of its commit 1cd61c576, 2026-11-18): the staged check reads Git INDEX BLOBS, so an ignore rule or a working-tree
substitution cannot hide a forced addition; --all-tracked reads the whole index and also reports unchanged legacy paths.
What is this repository's own: OUTPUT_PATTERNS, the --self-test, and the count line of --all-tracked.

  check_generated_artifacts.py               the staged additions and changes (a deletion passes): the pre-commit doctrine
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

# Authored policy declarations, not an inventory generated from today's tree.
# Existing files in these output namespaces are migration debt, not exceptions.
# `*` crosses a `/` (fnmatch). A directory that also holds hand-adjudicated tables (stimuli/sv/characterization/) is
# declared file by file: its other files are classed by the leaf's inventory, not by a blanket pattern.
OUTPUT_PATTERNS = (
    'generated/*', 'target/*', 'rust/target/*', '*/__pycache__/*', '*/node_modules/*',
    'KNOWLEDGE_MAP.md',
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
OUTPUT_HEADER = re.compile(
    r'^\s*(?:#|//|--|/\*|\*|<!--)\s*(?:\*\*)?'
    r'(?:AUTO[- ]GENERATED\b|GENERATED FILE\b|(?:This file (?:is|was) )?generated by\b)',
    re.IGNORECASE,
)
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
    path = ROOT / BUNDLE_DECLARATION
    if not path.is_file():
        return set(), ()
    return bundle_declared(path.read_text(encoding='utf-8'))


try:
    BUNDLE_FILES, BUNDLE_DIRECTORIES = read_bundle_declaration()
except DeclarationError as error:
    print(f'generated-artifacts: REFUSED: {error}', file=sys.stderr)
    sys.exit(2)


# A NEW data file in an evidence bundle is READ WHEN IT IS ADDED (REPO-HYGIENE.3, PGEN-REPO-HYGIENE-0038). The 1,178
# saved outputs that left Git in 2026-11 had been committed beside their scripts for months, and nothing asked what
# each was until a person read them one by one. A staged ADDITION under the bundles with a data suffix is refused
# unless the inventory names its path: a file a person keeps (a register, a note, an input) is named there with what
# it is, in the same commit; a saved output is declared in the bundles' ignore file, and then it cannot be staged.
# The inventory is read as text, from the index (so the line added in this commit counts); it is not imported, since
# the inventory imports this hook.
BUNDLE_DATA_SUFFIXES = ('.txt', '.tsv', '.csv', '.json', '.jsonl', '.log', '.out', '.sha256', '.dat', '.dump', '.trace')
INVENTORY = 'scripts/tracked_inventory.py'
UNNAMED_BUNDLE_DATA = ('a new data file in an evidence bundle that the inventory does not name: a saved output is declared in '
                       + BUNDLE_DECLARATION + ' and not staged; a file a person keeps is named in ' + INVENTORY
                       + ' (bundle-register, bundle-note, bundle-input) with what it is')


def unnamed_new_bundle_data(added, inventory_text):
    """The added paths under the bundles that are data by their suffix and that the inventory's text names nowhere."""
    return sorted(path for path in added
                  if path.startswith(BUNDLE_ROOT + '/') and path.endswith(BUNDLE_DATA_SUFFIXES)
                  and '"' + path + '"' not in inventory_text)


def staged_additions():
    return [path for path in git('diff', '--cached', '--name-only', '--diff-filter=A', '-z').decode().split('\0') if path]


def staged_inventory_text():
    try:
        return git('show', ':' + INVENTORY).decode('utf-8', errors='replace')
    except subprocess.CalledProcessError:
        return ''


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
    for line in text.splitlines()[:12]:
        stripped = line.strip()
        if not stripped or stripped.startswith('#!'):
            continue
        if OUTPUT_HEADER.match(line):
            return 'generated-file header'
        if not stripped.startswith(('#', '//', '--', '/*', '*', '<!--', '>')):
            break  # Do not misclassify a generator's embedded output template.
    if text.lstrip().startswith('{'):
        keys = set(re.findall(r'"([a-z_]+)"\s*:', text))
        if 'producer' in keys and len(keys & {'stdout', 'stderr', 'sources', 'products', 'head', 'command', 'exit'}) >= 2:
            return 'diagnostic capture envelope'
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
                remaining = size - len(header)
                while remaining:
                    chunk = reader.stdout.read(min(remaining, 65536))
                    if not chunk:
                        raise ValueError('truncated staged blob: ' + path)
                    remaining -= len(chunk)
                if reader.stdout.read(1) != b'\n':
                    raise ValueError('invalid staged blob framing: ' + path)
                reason = classify(path, header)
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
        'rust/test_data/grammar_quality/generated_reproducibility_v0.json': b'',
        'notes/a_run.log': b'',
        'src/renamed.rs': b'// AUTO-GENERATED -- DO NOT EDIT\n',
        'notes/renamed.data': b'PACK' + b'\0' * 16,
        'inputs/renamed.bin': b'\xcf\xfa\xed\xfe' + b'\0' * 16,
        'renamed.json': b'{"producer":"tool", "command":[], "exit":0, "stdout":"ok"}',
    }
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
    # a new data file in a bundle: refused unless the inventory names its path; a page, a script and a test text are not asked
    inventory = 'RULES = (("bundle-register", "authored", ("docs/tasks/artifacts/t/kept_register.tsv",), "a register"),)\n'
    added = ['docs/tasks/artifacts/t/kept_register.tsv', 'docs/tasks/artifacts/t/new_table.tsv', 'docs/tasks/artifacts/t/run.log',
             'docs/tasks/artifacts/t/README.md', 'docs/tasks/artifacts/t/probe.sh', 'docs/tasks/artifacts/t/case.sv',
             'docs/tasks/artifacts/.gitignore', 'stimuli/sv/a_table.tsv', 'docs/tasks/artifacts/t/kept_register.tsv.txt']
    declaration_cases += 1
    got = unnamed_new_bundle_data(added, inventory)
    if got != ['docs/tasks/artifacts/t/kept_register.tsv.txt', 'docs/tasks/artifacts/t/new_table.tsv', 'docs/tasks/artifacts/t/run.log']:
        print(f'self-test: FAIL: the new-bundle-data rule read {got}', file=sys.stderr); failed += 1
    declaration_cases += 1
    if unnamed_new_bundle_data(added, '') != sorted(p for p in added if p.startswith('docs/tasks/artifacts/t/') and p.endswith(('.tsv', '.log', '.txt'))):
        print('self-test: FAIL: with an empty inventory every new bundle data file is unnamed', file=sys.stderr); failed += 1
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

        cases = (
            ('an ignored file added by force', None, b'negative fixture: a generated output must be refused\n', 'generated destination/type'),
            ('a generated header under an authored name', 'notes/renamed_source.rs', b'// AUTO-GENERATED -- DO NOT EDIT\n', 'generated-file header'),
            ('a book render', 'docs/systemverilog_preprocessor_parser_book-html/forced.html', b'<html></html>\n', 'generated destination/type: docs/*-html/*'),
            ('the Knowledge Map', 'KNOWLEDGE_MAP.md', b'# Knowledge Map\n', 'generated destination/type: KNOWLEDGE_MAP.md'),
            ('a readings file', 'docs/tasks/artifacts/sv_corpus_grad/x/readings_forced.txt', b'TOTAL\n', 'generated destination/type'),
            ("a bundle's declared saved output", 'docs/tasks/artifacts/k3_constants/bench_base_r1.txt', b'# Regex parse perf probe\n', 'a saved output its bundle declares'),
            ('a new table in a bundle that the inventory does not name', 'docs/tasks/artifacts/k3_constants/a_new_table_nobody_classed.tsv', b'rule\tentries\n', 'a new data file in an evidence bundle that the inventory does not name'),
        )
        alt('read-tree', 'HEAD')
        clean = staged()
        if clean.returncode != 0:
            print('self-test: FAIL: an index equal to HEAD is refused as a staged set: ' + clean.stderr[:200], file=sys.stderr); failed += 1
        for label, path, data, want in cases:
            alt('read-tree', 'HEAD')
            if path is None:
                forced = directory / 'forced-output.log'
                forced.write_bytes(data)
                path = forced.relative_to(ROOT).as_posix()
                if subprocess.run(['git', 'check-ignore', '-q', '--', path], cwd=ROOT).returncode != 0:
                    print('self-test: FAIL: the fixture path is not ignored: ' + path, file=sys.stderr); failed += 1
                alt('add', '-f', '--', path)
            else:
                oid = alt('hash-object', '-w', '--stdin', data=data).decode().strip()
                alt('update-index', '--add', '--cacheinfo', '100644,' + oid + ',' + path)
            result = staged()
            if result.returncode != 1 or path not in result.stderr or want not in result.stderr:
                print(f'self-test: FAIL: {label}: rc={result.returncode} {result.stderr[:200]}', file=sys.stderr); failed += 1
        # a deletion of a tracked output passes: the migration removes tracking through this same hook
        alt('read-tree', 'HEAD')
        tracked = [p for p in alt('ls-files', '-z').decode().split('\0') if p and classify(p) is not None]
        if tracked:
            alt('update-index', '--force-remove', '--', tracked[0])
            result = staged()
            if result.returncode != 0:
                print('self-test: FAIL: removing the tracking of an output is refused: ' + result.stderr[:200], file=sys.stderr); failed += 1
    if hashlib.sha256(index_path.read_bytes()).hexdigest() != before:
        print('self-test: FAIL: the real index changed', file=sys.stderr); failed += 1
    cases_run = len(authored) + len(outputs) + declaration_cases + 1 + 7 + (1 if tracked else 0) + 1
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
        if not args.all_tracked:
            already = {path for path, _reason in rejected}
            rejected += [(path, UNNAMED_BUNDLE_DATA)
                         for path in unnamed_new_bundle_data(staged_additions(), staged_inventory_text()) if path not in already]
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print('generated-artifacts: ERROR: ' + str(error), file=sys.stderr)
        return 2
    if rejected:
        scope = 'complete index' if args.all_tracked else 'staged additions/changes'
        print(f'generated-artifacts: FAIL: {len(rejected)} prohibited or unclassified output path(s) in {scope}', file=sys.stderr)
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
    scope = 'complete index' if args.all_tracked else 'staged additions/changes only; legacy full-index compliance is a separate check'
    print('generated-artifacts: OK: ' + scope)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
