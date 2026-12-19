#!/usr/bin/env python3
"""Every tracked file in one class, by an ordered rule that names its evidence: the inventory of REPO-HYGIENE.3 item 2.

The director's rule of 2026-11-18 (docs/decisions/project_generated_artifacts_stay_out_of_git.md): a file a command writes
again is never tracked. Removing the tracking that remains needs to know, for every tracked file, what it is. This script
answers that from rules that each state their evidence, and it says what it has NOT read instead of guessing. One
population no rule can tell apart: among an evidence bundle's data files, a note, an input or a register a person keeps
looks like a saved output. There a person reads the file and writes one row of docs/tasks/artifacts/HAND_KEPT.tsv
(path, kind, what it is); this script classes the file by that row, and the commit hook reads the same rows.

  tracked_inventory.py                 the counts per class and rule; the full table to rust/target/tracked_inventory/
  tracked_inventory.py --list CLASS    the files of one class (or rule name), one per line
  tracked_inventory.py --self-test     every rule on literal paths, including the order between them, and the rows of a
                                       hand-kept declaration written in the test itself

The one question, per file: DOES A TRACKED COMMAND WRITE ITS BYTES? The evidence is the write site, read in the script.
Bytes a hand typed or pasted are authored, whichever tool printed them first: the hand owns the claim and no command writes
it again. A command a person runs for the sole purpose of adopting a value into a policy file (a ceiling lowered by
`--rebaseline`, an allow-list refreshed by `make differential_refresh_baseline`, the pinned sample drawn once by `--select`)
acts as that person's hand: the adoption is the decision. A command a gate or a chain runs is not a hand.

The classes:
  generated   a command writes the WHOLE file. Every such file is declared in scripts/check_generated_artifacts.py
              (OUTPUT_PATTERNS, or a header / signature it reads), which is this inventory's first rule: the commit hook and
              the inventory can never disagree about one, and `--all-tracked` there counts the same files
  mixed       a hand wrote the file and a command writes a BLOCK inside it: a `<!-- BEGIN DERIVED` block in a page, an
              `identity` block a gate stamps into a contract. Not yet compliant: REPO-HYGIENE.3 item 9 takes the block out
  input       a test or reference input, a vendored third-party file, a standard's text: kept, never regenerated here
  authored    code, grammars, scripts, documents, contracts and tables written by hand
  unread      a class this inventory has not read file by file yet; each such rule names the leaf item that reads it
  unclassified  no rule matches: the remainder the inventory must take to zero

The table is a LOCAL output (rust/target/, ignored): what Git keeps is the counts the leaf records, and this script.
"""
import argparse
import collections
import fnmatch
import functools
import os
import re
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from check_generated_artifacts import (  # noqa: E402
    HAND_KEPT, HAND_KEPT_KINDS, HEADER_BYTES, DeclarationError, classify as classify_generated, hand_kept)
import mdbook_derived_blocks  # noqa: E402

OUT_DIR = ROOT / "rust" / "target" / "tracked_inventory"
CLASSES = ("authored", "input", "generated", "mixed", "unread", "unclassified")

# The command that writes a generated destination: the evidence this inventory adds to the hook's reason. First match wins.
PRODUCERS = (
    ("stimuli/sv/characterization/adjudication_manifest*.tsv",
     "stimuli/sv/adjudicate_external_corpus.py, whole (--out-manifest, --out-manifest-sv2023, --out-manifest-v2005), from the "
     "lane's dumps, the suites' own keys and the rulings pinned in its source; it reads no manifest back"),
    ("stimuli/sv/characterization/adjudication_summary*.md", "stimuli/sv/adjudicate_external_corpus.py (--out-summary*)"),
    ("stimuli/sv/characterization/v2005_lane_files.tsv", "stimuli/sv/adjudicate_external_corpus.py (--out-lane-list)"),
    ("stimuli/sv/characterization/pipeline_readjudication.*", "stimuli/sv/pipeline_readjudication.py (--out, --out-tsv)"),
    ("stimuli/sv/characterization/clause_coverage.*", "stimuli/sv/corpus_clause_coverage.py (--out-prefix)"),
    ("stimuli/sv/characterization/rule_coverage_*", "stimuli/sv/corpus_rule_coverage.py (--out-prefix)"),
    ("stimuli/sv/characterization/rule_fire_partition_*", "stimuli/sv/rule_fire_partition.py (--out)"),
    ("stimuli/sv/characterization/pipeline_characterization.md", "stimuli/sv/pipeline_vs_raw.py"),
    ("stimuli/sv/characterization/store_gate_cache.tsv", "stimuli/sv/adjudicate_external_corpus.py (its memo)"),
    ("stimuli/sv/characterization/characterization*.md", "stimuli/run_external_corpus.sh sv | sv2005 | sv2023"),
    ("stimuli/vhdl/characterization/characterization*.md", "stimuli/run_external_corpus.sh vhdl"),
    ("stimuli/sv/pipeline_context*.tsv",
     "stimuli/sv/pipeline_context.py --write, from the corpus trees; its hand-curated rows are constants of the script"),
    ("regex_corpus_bundle/corpus/*",
     "regex_corpus_bundle/scripts/fetch_regex_corpora.py (the inventories) and normalize_pcre2_compile_oracle.py (the "
     "compile-oracle cases, skips and summary), from the vendored upstream testdata"),
    ("stability_test_results/*",
     "tests/experimental/run_stability_tests.pl: the directory is its output directory. It writes each grammar and input "
     "from text held in the script (`open my $fh, '>', \"$test_dir/…\"`, 13 times), a generated sample, and its report"),
    ("docs/verilog/grammar_*",
     "tools/extract_grammar.py, extract_grammar_v2.py and create_clean_grammar.py, from the tracked section text; "
     "regenerated byte-equal on 2026-11-19 (the catalog apart from trailing spaces)"),
    ("docs/verilog/md/*", "tools/ieee_lrm_converter.py, the first conversion run (two sections; superseded by docs/verilog/2005/)"),
    ("docs/verilog/txt/*", "tools/ieee_lrm_converter.py, the first conversion run (two sections; superseded by docs/verilog/2005/)"),
    ("docs/systemverilog/profiled_generation_report.json", "tools/extract_systemverilog_lrm_profiles.py (--output-report)"),
    ("json_corpus_bundle/results/json_corpus_results.tsv", "json_corpus_bundle/scripts/run_json_corpus.sh --tsv, over the vendored JSONTestSuite"),
    # the Perl prototype's test tree (PGEN-REPO-HYGIENE-0053): no emitter below is in the tree, so none can be replayed
    ("tests/artifacts/*", "the template legacy/tools/ast_transform.pl filled (the template and ebnf_to_json.pl are not in the tree)"),
    ("tests/experimental/*", "yapg, the first Perl generator (not in the tree)"),
    ("tests/inputs/*", "a seeded input generator that is not in the tree (the file's first line names the seed)"),
    ("tests/*.txt", "tests/generate_test_input*.pl (the banner they print, their `-o FILE` form, their identifier list)"),
    ("test/grammars/*.json", "ebnf_to_json.pl (not in the tree; the file names it and the time of its run)"),
    ("docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/*",
     "stimuli/sv/corpus_verdict_coverage.py (the chain step verdict_coverage; scripts/check_sv_corpus_denominator.sh writes an "
     "absent one from the derivation it runs anyway)"),
    ("docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/family_share.json",
     "stimuli/sv/corpus_parse_cost.py --rederive-family-share (make -C rust sv_parse_cost_family_share), a full-corpus census"),
    ("docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/*",
     "stimuli/sv/corpus_parse_cost.py measures; PGEN_PARSE_COST_REBASELINE=1 scripts/check_parse_cost_ratchet.sh adopts (make -C rust "
     "sv_parse_cost_rebaseline) and appends the adoption to adopted_baselines.tsv; a re-measure of an unmoved tree writes an absent one"),
    ("docs/tasks/artifacts/corpus_key_audit/census.md", "docs/tasks/artifacts/corpus_key_audit/key_contradiction_census.py (--md)"),
    ("docs/tasks/artifacts/sv_corpus_grad/answer_key_intended_invalid/after/census.md", "docs/tasks/artifacts/sv_corpus_grad/answer_key_intended_invalid/census.py"),
    ("docs/tasks/artifacts/sv_corpus_grad/ivtest_extension_flags/census.md", "docs/tasks/artifacts/sv_corpus_grad/ivtest_extension_flags/census.py (--md)"),
    ("docs/tasks/artifacts/sv_corpus_grad/lrm_annex_a_gap/census.md", "stimuli/sv/lrm_annex_a_gap_census.py --write"),
    ("docs/tasks/artifacts/sv_corpus_grad/lrm_keyword_enumeration/census.md", "stimuli/sv/lrm_keyword_enumeration_census.py --write"),
    ("docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.md", "docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py"),
    ("docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.tsv", "docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py (its --check writes an absent one)"),
    ("docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/census_*_96MiB.txt", "docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/per_frame_census.sh, measured 2026-08-30 and 2026-08-31; a re-measure is a deliberate act the doctrine prices in a note (REPO-HYGIENE.3 item 9 owns the removal, with the stamped record that names them)"),
    ("docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/*", "stimuli/sv/audit_explained_svpp.py, run once on 2026-08-10; no chain step runs it yet (SV-CORPUS-GRAD.61 owns that, and the removal after it)"),
    ("docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/adjudication.*", "stimuli/sv/adjudicate_dark_worklist.py (the chain step dark_worklist)"),
    ("docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/*", "stimuli/sv/audit_dark_chained_only.py (the chain step dark_chained)"),
    ("docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_tolerant_lane/census.tsv", "docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py --other sv_2023_tolerant (its --check writes an absent one)"),
    ("docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_tolerant_lane/census.md", "docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py --other sv_2023_tolerant"),
    ("docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.md", "docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.py"),
    ("docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.md", "docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.py"),
    ("docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.tsv", "docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.py (its --check writes an absent one)"),
    ("docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/parity.*", "docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/production_parity.py --write (its --check writes an absent one; the adjudicator reads parity.tsv)"),
    ("docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census*.md", "docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py"),
    ("docs/tasks/artifacts/sv_corpus_grad/v2005_keyword_faithfulness/census.md", "stimuli/sv/v2005_keyword_faithfulness_census.py --write"),
    ("docs/tasks/artifacts/sv_corpus_grad/v2005_rejects_valid/census.md", "stimuli/sv/v2005_rejects_valid_census.py"),
    ("docs/tasks/artifacts/*/readings_*.txt", "the bundle's runner on a probe"),
    ("docs/*-html/*", "mdbook build"),
    ("KNOWLEDGE_MAP.md", "knowledge-map/scripts/gen_knowledge_map.sh"),
    ("knowledge-map/generated/*", "knowledge-map/scripts/gen_knowledge_map.sh"),
    ("generated/*", "make -C rust regenerate_generated_parsers"),
    ("rust/test_data/grammar_quality/generated_reproducibility_v0.json", "scripts/check_generated_reproducibility.sh --rebaseline"),
)

class DerivedBody:
    """A marker in the shape of a compiled pattern (`search`), read by the books' own block reader
    (scripts/mdbook_derived_blocks.py): true when a page holds a `<!-- BEGIN DERIVED` block WITH a body. A block the book
    renders when it is built is empty in the tracked page (REPO-HYGIENE.3 item 9) and does not make the page mixed. A
    page whose blocks the reader refuses is counted mixed: a page the build cannot read is never classed compliant."""

    @staticmethod
    def search(data):
        try:
            return any(block.body for block in mdbook_derived_blocks.find_blocks(data.decode("utf-8", errors="replace")))
        except mdbook_derived_blocks.Refusal:
            return True


# A block a command writes inside a file a hand wrote. (rule, path patterns, the block's own marker, evidence.)
MIXED_MARKERS = (
    ("derived-block-page", ("*.md",), DerivedBody,
     "an authored page holding a block, with its body, that a script writes between `<!-- BEGIN DERIVED` and `<!-- END "
     "DERIVED` (report_grammar_certification.sh); a doctrine holds the block equal to its derivation. A writer that "
     "scripts/mdbook_derived_blocks.py registers leaves its block empty and the book renders it: report_doctrines.sh "
     "(PGEN-REPO-HYGIENE-0069), svpp_ceremony_durations.py (-0070), report_grammar_reference.sh (-0071), "
     "svpp_contract_reference.py (-0072), report_family_status.sh (-0073)"),
    ("stamped-contract", ("rust/test_data/*.json", "docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/census_identity.json"),
     re.compile(rb"re-stamp with --stamp, never hand-edit"),
     "a contract whose expectations a hand wrote and whose `identity` block scripts/check_baseline_identity.sh --stamp writes; "
     "three gates call it by themselves on a green run (sv_cert_recognized_union_gate.sh, sv_syntax_closure_gate.sh, "
     "verilog_2005_conformance_gate.sh). The per-frame census's record is one too: read 2026-11-19, the only file of the "
     "bundles that carries the marker"),
)

# What a person keeps among an evidence bundle's data files is declared row by row in docs/tasks/artifacts/HAND_KEPT.tsv
# (the commit hook owns its reader). The KIND a row declares gives the class and the rule's name; the row's own words
# are the evidence. Asked after the generated rule and the block markers, before every path rule: a row names one
# file, and a person read that file. (PGEN-REPO-HYGIENE-0041; the rows were twenty paths in three rules of this source.)
KEPT_KINDS = {
    "register": ("authored", "bundle-register"),
    "note": ("authored", "bundle-note"),
    "input": ("input", "bundle-input"),
    "patch": ("authored", "bundle-patch"),
    # one line per event (a release chain, an adoption, a re-derivation), appended by the command that makes the event:
    # the concise outcome the policy asks to record. No command can write a past line again, and the last line is what
    # a later copy of the files it names is held to
    "record": ("authored", "run-record"),
}

# Ordered after the generated rule. (name, class, patterns, evidence). `*` crosses `/` (fnmatch).
RULES = (
    ("bundle-declaration", "authored",
     ("docs/tasks/artifacts/README.md", "docs/tasks/artifacts/.gitignore", HAND_KEPT),
     "the page that says what an evidence bundle holds and where a saved output is found, and the bundles' two "
     "declarations, each kept by hand: the saved outputs, one line per file (Git, the commit hook and this inventory read "
     "it), and what a person keeps among the data files, one row per file (the commit hook and this inventory read it)"),
    ("analysis-page", "authored",
     ("docs/tasks/artifacts/sv_corpus_grad/directive_census/census.md",
      "docs/tasks/artifacts/sv_corpus_grad/dpi_result_census/census.md",
      "docs/tasks/artifacts/sv_corpus_grad/tf_body_census/census.md",
      "docs/tasks/artifacts/sv_corpus_grad/partial_typing_residue/census.md"),
     "a page a person wrote: the report of a census run at a past release (its population, its instrument, its findings, "
     "in prose). Read 2026-11-19: no script of its bundle writes a census.md (classify.py and raw_envelope_census.py write "
     "tables to a path they are given). The hook's pattern `*/census*.md` had called these four generated"),
    ("bundle-page", "authored",
     ("docs/tasks/artifacts/*.md",),
     "a page of an evidence bundle that a person wrote: a README, a pre-registration, a design, a result, an analysis. The "
     "200 pages were read on 2026-11-19 (REPO-HYGIENE.3, PGEN-REPO-HYGIENE-0051) by two tests that agreed on every page: a "
     "tracked script names the page where it writes, or the page's own first lines say a command writes it; and at least "
     "half of the page's sentences are printed by tracked code, or it is mostly table rows. 21 pages met them and left "
     "Git; a page here met neither. The commit hook refuses a page that states its generator"),
    ("bundle-manifest", "input",
     ("regex_corpus_bundle/manifests/upstreams.lock.json",),
     "the upstream lock fetch_regex_corpora.py reads"),
    ("adopted-record", "authored",
     ("regex_corpus_bundle/manifests/pcre2_default_option_verdicts.tsv",
      "regex_corpus_bundle/manifests/pcre2_thirty_inputs_verdicts.tsv"),
     "PCRE2's compile verdicts on the patterns of its own pinned test files, as one release of PCRE2 gave them: under default "
     "options where that is not the expected output's verdict, and on each of the thirty inputs where a mode refuses the text. "
     "Each is written whole by a command a person runs to adopt a measurement (normalize_pcre2_compile_oracle.py "
     "--adopt-default-options, pcre2_thirty_inputs.py adopt; both need a pcre2test that reproduces the expected output) and that "
     "no gate or chain runs; the oracle gate's stages verify, which compares and writes nothing"),
    ("vendored-third-party", "input",
     ("json_corpus_bundle/third_party/*", "regex_corpus_bundle/third_party/*", "stimuli/sv/uvm/*"),
     "a third-party corpus or library, vendored as published"),
    ("standard-text", "input",
     ("docs/systemverilog/*", "docs/verilog/*", "docs/vhdl/*"),
     "a standard's text converted to Markdown (IEEE 1800-2017/2023, 1364-2005, 1076): the reference the LRM rule reads"),
    ("dependency-lock", "input",
     ("rust/Cargo.lock", "rtl_const_expr/Cargo.lock", "rtl_frontend/Cargo.lock", "tools/generators/Cargo.lock",
      "test_parsers/json_test/Cargo.lock"),
     "Cargo's resolution of the dependencies a tracked manifest declares: the pinned build input. Cargo writes it, and "
     "no command writes THIS one again: tomorrow's resolution is another file (2026-11-19: 81 of the main crate's 137 "
     "locked packages had a newer compatible version). Tracked since PGEN-REPO-HYGIENE-0058; each agreed with its "
     "manifest that day (`cargo tree --locked`)"),
    ("code", "authored",
     ("rust/src/*", "rust/build.rs", "rust/Cargo.toml", "rust/Makefile", "rust/benches/*", "Makefile",
      "grammars/*.ebnf", "scripts/*", "rust/scripts/*", ".githooks/*", ".github/*", "knowledge-map/*", "tools/*",
      "*.rs", "*.py", "*.sh", "*.pl", "*.pm", "*.zig", "*.c", "*.h", "*.awk", "*.sed",
      "*.go", "*.jl", "regex_corpus_bundle/manifests/licenses.json", "regex_corpus_bundle/schemas/*.json",
      ".claude/*", ".cursorrules", ".windsurfrules", "rust/config/*"),
     "source code, a grammar, a script, a hook, an agent or policy configuration, or a hand-kept manifest or schema"),
    ("record", "authored",
     ("docs/contracts/*.tsv", "*.NOTE"),
     "a record kept by hand, one row per event (the grammar revision register), or a note"),
    ("hand-table", "authored",
     ("stimuli/sv/adjudication_repros/MANIFEST.tsv", "stimuli/sv/adjudication_repros/RESIDUAL_ROWS.tsv",
      "stimuli/sv/characterization/refuted_dispositions.tsv"),
     "a table kept by hand, one row per decision with its basis; run_adjudication_repros.py, adjudicate_dark_worklist.py and "
     "pipeline_readjudication.py read them and no tracked script opens one for writing"),
    ("pinned-selection", "authored",
     ("stimuli/sv/parse_cost_sample.tsv",),
     "the pinned parse-cost sample: drawn once by corpus_parse_cost.py --select and adopted; its header forbids "
     "re-derivation per run, no gate or chain writes it, and a census of today's parser would not draw the same rows"),
    ("documents", "authored",
     ("*.md", "LICENSE", "NOTICE", ".gitignore", ".gitattributes", ".gitmodules", "*.toml", "*.css", "*.js", "*.hbs"),
     "a document or a configuration file written by hand (a page may hold a derived block; the page itself is authored)"),
    ("test-text", "input",
     ("*.sv", "*.svh", "*.v", "*.vh", "*.vhd", "*.vhdl", "*.ebnf", "*.phpt", "*.re", "*.regex", "*.rx", "*.rgx",
      "*.pattern", "*.spec", "*.gen", "*.fragment", "tests/*.txt", "test/*.txt", "test/*.json", "rust/perf/*"),
     "a text a parser, a test or an evidence bundle reads: an input, kept. Each was searched for a tracked writer by "
     "2026-11-19 (REPO-HYGIENE.3: the 655 of the evidence bundles in PGEN-REPO-HYGIENE-0052, the other 1,719 in -0053) and "
     "none writes one again. Twenty reproducers of stimuli/sv/adjudication_repros were written ONCE by "
     "stimuli/sv/v2005_punctuation_adjudication.py --emit-repros: it writes a reproducer for an over-acceptance it "
     "confirms, and the seventeen it confirmed are fixed"),
    ("bundle-data-unread", "unread",
     ("docs/tasks/artifacts/*.txt", "docs/tasks/artifacts/*.tsv", "docs/tasks/artifacts/*.json",
      "docs/tasks/artifacts/*.jsonl", "docs/tasks/artifacts/*.csv", "docs/tasks/artifacts/*.out",
      "docs/tasks/artifacts/*.sha256", "docs/tasks/artifacts/*.patch", "docs/tasks/artifacts/*.diff"),
     "an evidence bundle's data file with no row in the hand-kept declaration and no declaration as a saved output. Every "
     "one was read by 2026-11-19 (REPO-HYGIENE.3); since PGEN-REPO-HYGIENE-0050 the commit hook refuses an index that holds one"),
    ("build-input", "input",
     ("parser_libs/*",),
     "the facts of the IEEE 1800 std package for each profile (mailbox, process, semaphore as built-in classes), written "
     "by a person as a data slice (SV-EXH-PROOF.3.3.4.b.6.2.37.1, 2026-05-25) and embedded at build time by "
     "rust/src/families/systemverilog/mod.rs (`include_str!`). Read 2026-11-19: no tracked script writes one"),
    ("test-cases", "input",
     ("rust/test_data/return_annotation/*.json", "rust/test_data/return_annotations/*.json",
      "rust/test_data/semantic_annotation/*.json", "rust/test_data/regex/*.json",
      "rust/test_data/parse_harness/curated/*.json",
      "rust/test_data/grammar_quality/*_contract_cases.json",
      "rust/test_data/grammar_quality/*_realistic_corpus_v0.json",
      "rust/test_data/grammar_quality/*_external_corpus_triage_v0.json",
      "rust/test_data/grammar_quality/systemverilog_preprocessor_curated_differential_corpus.json",
      "rust/test_data/grammar_quality/systemverilog_preprocessor_curated/*.expected.diag.json",
      "rust/test_data/json_conformance/*.tsv", "rust/test_data/sv_port_kinds/*.json"),
     "a list of cases a gate feeds to a parser, each with the expectation a hand wrote for it; the gates read them "
     "(test_runner, the family quality and triage gates, sv_preprocessor_curated_differential_gate.sh) and none has a mode "
     "that writes one. The last two since 2026-12-19: the texts of RFC 8259 / ECMA-404 / RFC 4627 with each standard's "
     "verdict (rust/src/families/json.rs and json_conformance_gate.sh read it) and the examples of 1800-2017 23.2.2.3 with "
     "each port's reading (rust/src/families/systemverilog/port_kinds.rs reads it), both written by hand"),
    ("contract", "authored",
     ("rust/test_data/ast_shape_contract/*.json", "rust/test_data/differential_baseline/*.json",
      "rust/test_data/grammar_quality/*.json", "rust/test_data/grammar_quality/*.env",
      "rust/test_data/grammar_quality/*.tsv", "rust/test_data/parse_harness/*.json"),
     "a contract, register or policy file a gate reads, edited by hand: budgets, ceilings, dispositions, expected totals "
     "with the note of each change (the one table, the regex oracle's divergences case by case, loses a row by hand in the "
     "commit that closes it). Three have an adoption command, which writes a decision and runs in no gate: "
     "check_engine_neutrality.sh --rebaseline (ceilings that fell), make differential_refresh_baseline (the allow-list), "
     "and the AST-shape manifests' inventory, pasted from dump_declared_annotation_inventory"),
)


def tracked_files():
    """(mode, path) for every index entry; mode 160000 is a submodule pointer (a gitlink), not a file."""
    out = subprocess.run(["git", "-C", str(ROOT), "ls-files", "-s", "-z"], capture_output=True, check=True).stdout
    rows = []
    for entry in out.decode("utf-8", errors="surrogateescape").split("\0"):
        if entry:
            meta, path = entry.split("\t", 1)
            rows.append((meta.split()[0], path))
    return rows


def header_of(path):
    try:
        with open(ROOT / path, "rb") as fh:
            return fh.read(HEADER_BYTES)
    except (OSError, IsADirectoryError):
        return b""


def body_of(path):
    """The whole working-tree file, for the paths a MIXED_MARKERS rule may match; b"" for every other path."""
    if not any(fnmatch.fnmatchcase(path, pattern) for _, patterns, _, _ in MIXED_MARKERS for pattern in patterns):
        return b""
    try:
        return (ROOT / path).read_bytes()
    except (OSError, IsADirectoryError):
        return b""


def producer_of(path):
    return next((who for pattern, who in PRODUCERS if fnmatch.fnmatchcase(path, pattern)), None)


@functools.lru_cache(maxsize=None)
def declared_kept():
    """The hand-kept declaration as the working tree holds it (the tree this inventory reads every header from)."""
    path = ROOT / HAND_KEPT
    return hand_kept(path.read_text(encoding="utf-8")) if path.is_file() else {}


def classify(path, header, mode="100644", body=None, kept=None):
    """(class, rule, evidence) for one tracked path. `body` is the whole file where a block marker is looked for.

    `kept` is the hand-kept declaration's rows ({path: (kind, what)}); None reads the working tree's file.
    """
    if mode == "160000":
        return "input", "submodule", "a submodule pointer (gitlink): a vendored corpus, fetched by `git submodule update`"
    reason = classify_generated(path, header)
    if reason:
        who = producer_of(path)
        return "generated", "generated-artifacts", reason + ("; written by " + who if who else "")
    for name, patterns, marker, evidence in MIXED_MARKERS:
        if any(fnmatch.fnmatchcase(path, pattern) for pattern in patterns) and marker.search(header if body is None else body):
            return "mixed", name, evidence
    row = (declared_kept() if kept is None else kept).get(path)
    if row:
        return KEPT_KINDS[row[0]] + (f"a {row[0]} a person keeps, by its row in {HAND_KEPT}: {row[1]}",)
    for name, cls, patterns, evidence in RULES:
        if any(fnmatch.fnmatchcase(path, pattern) for pattern in patterns):
            return cls, name, evidence
    return "unclassified", "-", "no rule matches"


def inventory():
    return [(path,) + classify(path, header_of(path), mode, body_of(path)) for mode, path in tracked_files()]


def report(rows):
    by_class = collections.Counter(r[1] for r in rows)
    by_rule = collections.Counter((r[1], r[2]) for r in rows)
    print(f"TRACKED-INVENTORY: files={len(rows)} " + " ".join(f"{c}={by_class[c]}" for c in CLASSES))
    for (cls, rule), n in sorted(by_rule.items(), key=lambda kv: (kv[0][0], -kv[1])):
        print(f"  {cls:12} {rule:22} {n:6}")
    # A rule that matches no tracked file describes nothing: say so, so that no sentence is written about a file Git lacks.
    idle = [name for name, _, _, _ in RULES if (name not in {rule for _, rule in by_rule})]
    if idle:
        print("  rules matching no tracked file: " + ", ".join(idle))
    stale = sorted(set(declared_kept()) - {r[0] for r in rows})
    if stale:
        print(f"  rows of {HAND_KEPT} naming no tracked file (the commit hook refuses them): " + ", ".join(stale))
    unc = [r[0] for r in rows if r[1] == "unclassified"]
    if unc:
        ext = collections.Counter(os.path.splitext(p)[1] or "(none)" for p in unc)
        top = collections.Counter("/".join(p.split("/")[:2]) for p in unc)
        print("  unclassified by extension: " + ", ".join(f"{e} {n}" for e, n in ext.most_common(8)))
        print("  unclassified by area:      " + ", ".join(f"{a} {n}" for a, n in top.most_common(8)))
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    table = OUT_DIR / "inventory.tsv"
    with open(table, "w", encoding="utf-8") as fh:
        fh.write("path\tclass\trule\tevidence\n")
        for r in rows:
            fh.write("\t".join(r) + "\n")
    print(f"  table: {table.relative_to(ROOT)} (a local output, ignored)")


def self_test():
    """Every rule on literal paths, and the order between the rules. (path, header or whole text, wanted class, wanted rule.)"""
    derived = b"# Status\n\nprose\n\n<!-- BEGIN DERIVED: scripts/report_family_status.sh x --markdown -->\n| a |\n<!-- END DERIVED -->\n"
    stamped = b'{"identity": {"_verifier": "... DERIVED \xe2\x80\x94 re-stamp with --stamp, never hand-edit."}, "version": 3}'
    # the hand-kept declaration of this test: the working tree's file is not read here
    bundles = "docs/tasks/artifacts/"
    kept = {bundles + path: (kind, "what it is") for path, kind in (
        ("sv_corpus_grad/svpp_corpus_census/bank/MANIFEST.tsv", "register"),
        ("sv_corpus_grad/verdict_coverage/permanent_deferral_ceilings.json", "register"),
        ("engine_universal_services/parse_cost_ratchet/accepted_rises.tsv", "register"),
        ("engine_universal_services/guard_ab_structural.txt", "note"),
        ("spine_bench/probe_provenance.txt", "note"),
        ("grammar_wellformed/arrow_value_reach/arrow_probe_corpus.txt", "input"),
        ("engine_universal_services/l5_speculative_entry/declarations_0213.json", "input"),
        ("x/fix_the_guard.patch", "patch"),
        ("sv_corpus_grad/svpp_release_readings.tsv", "record"),
        ("engine_universal_services/parse_cost_ratchet/adopted_baselines.tsv", "record"),
        # rows that lose: the generated rule and a block marker are asked first
        ("x/readings_2.txt", "note"),
        ("engine_universal_services/eus79a_per_frame_census/census_identity.json", "register"),
        # a row wins over every path rule: a page and a test text a person declared a note and an input
        ("x/kept_page.md", "note"),
        ("x/kept_case.sv", "input"),
    )}
    cases = (
        ("generated/json_parser.rs", b"", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/x/readings_1.txt", b"", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.md", b"", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/parity.tsv", b"suite\trelpath\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.tsv", b"cell\trows\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/dark_chained_only/worklist.tsv", b"suite\trelpath\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/after/audit.tsv", b"class\tsuite\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/explained_svpp_audit/README.md", b"# audit\n", "authored", "bundle-page"),
        ("docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/census_debug_96MiB.txt", b"FAMILY PROFILE\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/per_frame_census.sh", b"#!/bin/bash\n", "authored", "code"),
        ("docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/census_identity.json", b'{"identity": {"_verifier": "DERIVED - re-stamp with --stamp, never hand-edit."}}', "mixed", "stamped-contract"),
        ("docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/other_record.json", b'{"identity": {"_verifier": "DERIVED - re-stamp with --stamp, never hand-edit."}}', "unread", "bundle-data-unread"),
        ("docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py", b"#!/usr/bin/env python3\n", "authored", "code"),
        ("docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/production_parity.py", b"#!/usr/bin/env python3\n", "authored", "code"),
        ("docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census_sv_2023.md", b"", "generated", "generated-artifacts"),
        # a census page is generated when a script writes it, never because of its name
        ("docs/tasks/artifacts/sv_corpus_grad/tf_body_census/census.md", b"# Function and task bodies\n", "authored", "analysis-page"),
        ("docs/tasks/artifacts/x/census.md", b"# a census a person reports\n", "authored", "bundle-page"),
        ("docs/tasks/artifacts/x/notes.md", b"# notes\n", "authored", "bundle-page"),
        ("docs/tasks/artifacts/x/README.md", b"# what this bundle holds\n", "authored", "bundle-page"),
        ("docs/tasks/artifacts/x/run.sh", b"#!/bin/bash\n", "authored", "code"),
        ("docs/tasks/artifacts/x/t01.sv", b"module m; endmodule\n", "input", "test-text"),
        ("docs/tasks/artifacts/x/results.txt", b"rows=3\n", "unread", "bundle-data-unread"),
        ("docs/tasks/artifacts/x/probe.sha256", b"ab", "unread", "bundle-data-unread"),
        ("json_corpus_bundle/third_party/a/b.json", b"{}", "input", "vendored-third-party"),
        ("stimuli/sv/uvm/uvm-core/src/x.svh", b"// x\n", "input", "vendored-third-party"),
        ("docs/systemverilog/2017/md/section-1.md", b"# 1\n", "input", "standard-text"),
        ("docs/verilog/2005/txt/sections_manifest.json", b"{}", "input", "standard-text"),
        # what a tracked tool derives from that text is generated, in the same directories
        ("docs/verilog/grammar_clean.ebnf", b"# Clean grammar generated by create_clean_grammar.py\n", "generated", "generated-artifacts"),
        ("docs/systemverilog/profiled_generation_report.json", b"{}", "generated", "generated-artifacts"),
        # a vendored upstream file is an input whatever its bytes say
        ("regex_corpus_bundle/third_party/upstream/x/testdata/in.gz", b"\x1f\x8b\x08", "input", "vendored-third-party"),
        ("stimuli/sv/uvm/uvm-core/src/gen.svh", b"// AUTO-GENERATED by upstream\n", "input", "vendored-third-party"),
        ("rust/src/lib.rs", b"//! x\n", "authored", "code"),
        ("grammars/json.ebnf", b"# json\n", "authored", "code"),
        ("rust/Cargo.lock", b"# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n", "input", "dependency-lock"),
        ("rtl_frontend/Cargo.lock", b"# This file is automatically @generated by Cargo.\nversion = 4\n", "input", "dependency-lock"),
        ("parser_libs/sv_2023_std/package/std.facts.json", b'{"format_version": 1}', "input", "build-input"),
        ("json_corpus_bundle/results/json_corpus_results.tsv", b"i_x.json\ti\treject\t1\n", "generated", "generated-artifacts"),
        ("json_corpus_bundle/results/characterization.md", b"# JSON corpus characterization\n", "authored", "documents"),
        ("some/unknown.bin", b"\x00\x01", "unclassified", "-"),
        ("regex_corpus_bundle/corpus/pcre2/canonical/cases.jsonl", b"{}", "generated", "generated-artifacts"),
        ("regex_corpus_bundle/manifests/upstreams.lock.json", b"{}", "input", "bundle-manifest"),
        # an adopted measurement and a hand-kept table of dispositions are authored, whatever tool printed them first
        ("regex_corpus_bundle/manifests/pcre2_default_option_verdicts.tsv", b"# adopted\n", "authored", "adopted-record"),
        ("regex_corpus_bundle/manifests/pcre2_thirty_inputs_verdicts.tsv", b"# adopted\n", "authored", "adopted-record"),
        ("rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv", b"line\tkind\n", "authored", "contract"),
        ("tests/experimental/x.pl", b"#!/usr/bin/perl\n", "authored", "code"),
        # a grammar a test script writes into its output directory is an output, whatever its extension says
        ("stability_test_results/arithmetic.ebnf", b"expr := term\n", "generated", "generated-artifacts"),
        ("tests/fixtures/arithmetic.ebnf", b"expr := term\n", "input", "test-text"),
        # the Perl prototype's tree: a parser a retired generator emitted is generated whatever its suffix says; a test
        # a person wrote beside it and a hand-written input are not
        ("tests/experimental/simple_parser_fixed.pl", b"package yapg::GeneratedParser;\nuse strict;\n", "generated", "generated-artifacts"),
        ("tests/artifacts/TestReturns.pm", b"package TestReturns; # Placeholder, will be replaced by tools/ast_transform.pl\n", "generated", "generated-artifacts"),
        ("tests/generated_input.txt", b'(item "07DEiVsQrqnh6")\n---\n(value 207)\n', "generated", "generated-artifacts"),
        ("tests/artifacts/simple_lr_test.pl", b"#!/usr/bin/perl\nuse strict;\nuse TestLRFixed;\n", "authored", "code"),
        ("tests/quoted_test.txt", b'(hello "test string" world)\n', "input", "test-text"),
        ("docs/book/src/a-chapter.md", b"# A chapter\n\nprose\n", "authored", "documents"),
        # the lanes: a table a script writes whole is generated, a table of decisions kept by hand is not
        ("stimuli/sv/characterization/adjudication_manifest_sv2023.tsv", b"suite\trelpath\n", "generated", "generated-artifacts"),
        ("stimuli/sv/characterization/adjudication_summary.md", b"# summary\n", "generated", "generated-artifacts"),
        ("stimuli/sv/characterization/rule_fire_partition_sv_2017.json", b"{}", "generated", "generated-artifacts"),
        ("stimuli/sv/pipeline_context_units.tsv", b"suite\trelpath\n", "generated", "generated-artifacts"),
        ("stimuli/vhdl/characterization/characterization.md", b"# vhdl\n", "generated", "generated-artifacts"),
        ("stimuli/sv/characterization/refuted_dispositions.tsv", b"suite\trelpath\n", "authored", "hand-table"),
        ("stimuli/sv/adjudication_repros/MANIFEST.tsv", b"id\texpect\n", "authored", "hand-table"),
        ("stimuli/sv/parse_cost_sample.tsv", b"# PINNED\n", "authored", "pinned-selection"),
        ("docs/tasks/artifacts/sv_corpus_grad/svpp_release_readings.tsv", b"release\trecorded\treadings\n", "authored", "run-record"),
        ("docs/tasks/artifacts/sv_corpus_grad/some_other_table.tsv", b"a\tb\n", "unread", "bundle-data-unread"),
        ("docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/bank/MANIFEST.tsv", b"# file\texpect\n", "authored", "bundle-register"),
        ("docs/tasks/artifacts/README.md", b"# What an evidence bundle holds\n", "authored", "bundle-declaration"),
        ("docs/tasks/artifacts/engine_universal_services/guard_ab_structural.txt", b"memory-guard: started pid=1\n", "authored", "bundle-note"),
        ("docs/tasks/artifacts/spine_bench/probe_provenance.txt", b"cand=d12513c0 base=4bbfb4e9\n", "authored", "bundle-note"),
        ("docs/tasks/artifacts/grammar_wellformed/arrow_value_reach/arrow_probe_corpus.txt", b'@x: { "s" => 1 }\n', "input", "bundle-input"),
        ("docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/declarations_0213.json", b'{"change": "x"}', "input", "bundle-input"),
        ("docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/declarations_0214.json", b'{"change": "x"}', "unread", "bundle-data-unread"),
        ("docs/tasks/artifacts/x/fix_the_guard.patch", b"--- a/x\n+++ b/x\n", "authored", "bundle-patch"),
        ("docs/tasks/artifacts/x/another.patch", b"--- a/x\n+++ b/x\n", "unread", "bundle-data-unread"),
        ("docs/tasks/artifacts/x/readings_2.txt", b"TOTAL\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/x/kept_page.md", b"# a note\n", "authored", "bundle-note"),
        ("docs/tasks/artifacts/x/kept_case.sv", b"module m; endmodule\n", "input", "bundle-input"),
        ("docs/tasks/artifacts/.gitignore", b"# the saved outputs\n/k3_constants/a.txt\n", "authored", "bundle-declaration"),
        ("docs/tasks/artifacts/HAND_KEPT.tsv", b"path\tkind\twhat\n", "authored", "bundle-declaration"),
        ("docs/tasks/artifacts/k3_constants/step0_analysis.md", b"# K3 step 0\n", "authored", "bundle-page"),
        ("docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/coverage.tsv", b"class\trows\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/permanent_deferral_ceilings.json", b"{}", "authored", "bundle-register"),
        ("docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/entries.tsv", b"sub_corpus\ttier\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/adopted_baselines.tsv", b"adopted\tentries\n", "authored", "run-record"),
        ("docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/accepted_rises.tsv", b"# a register\n", "authored", "bundle-register"),
        ("docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/reached_subsets/X.1/manifest.tsv", b"path\n", "unread", "bundle-data-unread"),
        # the baselines: cases, contracts, and a contract a gate stamps
        ("rust/test_data/semantic_annotation/sc01_contract.json", b"[]", "input", "test-cases"),
        ("rust/test_data/grammar_quality/systemverilog_preprocessor_curated/a.expected.diag.json", b"[]", "input", "test-cases"),
        ("rust/test_data/grammar_quality/systemverilog_width_compatibility_contract_cases.json", b"{}", "input", "test-cases"),
        ("rust/test_data/grammar_quality/x_v0.json", b"{}", "authored", "contract"),
        ("rust/test_data/grammar_quality/x_lightweight_v0.env", b"A=1\n", "authored", "contract"),
        ("rust/test_data/ast_shape_contract/x_v1.json", b"{}", "authored", "contract"),
        ("rust/test_data/grammar_quality/x_closure_contract.json", stamped, "mixed", "stamped-contract"),
        # a block a script writes inside a page a hand wrote
        ("docs/book/src/a-status-page.md", derived, "mixed", "derived-block-page"),
        ("docs/tasks/X.md", b"prose that quotes `<!-- BEGIN DERIVED` inside a line\n", "authored", "documents"),
        # REPO-HYGIENE.3 item 9: a block the book renders at build time is empty in the page, which is then authored
        ("docs/book/src/a-moved-page.md", b"# P\n\n<!-- BEGIN DERIVED: scripts/report_doctrines.sh --markdown -->\n"
         b"<!-- END DERIVED -->\n", "authored", "documents"),
        ("docs/book/src/a-page-in-a-fence.md", b"# P\n\n```text\n<!-- BEGIN DERIVED: x -->\nshown\n<!-- END DERIVED -->\n```\n",
         "authored", "documents"),
        ("docs/book/src/an-open-block.md", b"# P\n\n<!-- BEGIN DERIVED: x -->\nnever closed\n", "mixed", "derived-block-page"),
        # the order: a generated header wins over every path rule, the generated rule over `*.md` and over a block marker
        ("docs/tasks/artifacts/x/table.md", b"<!-- generated by tool.py -->\n", "generated", "generated-artifacts"),
        ("scripts/emitted.py", b"# AUTO-GENERATED by x\n", "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census_a.md", derived, "generated", "generated-artifacts"),
        ("docs/tasks/artifacts/x/page.md", derived, "mixed", "derived-block-page"),
    )
    failed = 0
    if classify("stimuli/sv/subs/x", b"", "160000", kept=kept)[0] != "input":
        failed += 1
        print("  FAIL  a submodule pointer (mode 160000) is not an input")
    for path, text, want_class, want_rule in cases:
        got = classify(path, text[:HEADER_BYTES], body=text, kept=kept)[:2]
        if got != (want_class, want_rule):
            failed += 1
            print(f"  FAIL  {path}: {got[0]} / {got[1]} (wanted {want_class} / {want_rule})")
    # without its row a kept file is one more unread data file: the class comes from the declaration, not from this source
    if classify(bundles + "spine_bench/probe_provenance.txt", b"cand=d12513c0\n", kept={})[:2] != ("unread", "bundle-data-unread"):
        failed += 1
        print("  FAIL  a file with no row in the declaration is classed as if it had one")
    # the evidence of a kept file is its own row's words
    if "the texts an experiment parses" not in classify(bundles + "x/in.txt", b"a+b!\n", kept={bundles + "x/in.txt": ("input", "the texts an experiment parses")})[2]:
        failed += 1
        print("  FAIL  a kept file's evidence does not quote its row")
    # every kind the commit hook's reader accepts has a class here, and no other
    if set(KEPT_KINDS) != set(HAND_KEPT_KINDS):
        failed += 1
        print(f"  FAIL  the kinds classed here {sorted(KEPT_KINDS)} are not the declaration's {sorted(HAND_KEPT_KINDS)}")
    # every generated destination the hook declares names its producer, or says it has none
    lane = classify("stimuli/sv/pipeline_context.tsv", b"", kept=kept)[2]
    if "pipeline_context.py --write" not in lane:
        failed += 1
        print(f"  FAIL  a generated lane table does not name its producer: {lane}")
    total = len(cases) + 5
    # the line a gate reads (scripts/check_sv_ceremony_instruments.sh holds this self-test to a floor)
    print(f"TRACKED-INVENTORY-SELF-TEST: pass={total - failed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", metavar="CLASS_OR_RULE")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    try:
        rows = inventory()
    except DeclarationError as error:
        print(f"tracked-inventory: REFUSED: {error}", file=sys.stderr)
        return 2
    if args.list:
        for r in rows:
            if args.list in (r[1], r[2]):
                print(r[0])
        return 0
    report(rows)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
