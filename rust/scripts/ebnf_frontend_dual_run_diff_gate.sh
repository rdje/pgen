#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
TOOLS_DIR="$ROOT_DIR/tools"
GRAMMARS_DIR="$ROOT_DIR/grammars"
STATE_DIR="${PGEN_EBNF_DUAL_RUN_STATE_DIR:-$RUST_DIR/target/ebnf_frontend_dual_run_gate}"
LOG_DIR="$STATE_DIR/logs"
WORK_DIR="$STATE_DIR/work"
SUMMARY_CSV="$STATE_DIR/summary.csv"
SUMMARY_TXT="$STATE_DIR/summary.txt"
SUMMARY_JSON="$STATE_DIR/summary.json"

STRICT="${PGEN_EBNF_DUAL_RUN_STRICT:-0}"

# LANG-CAPABILITY-AUDIT.10.6 part 2 — widened from ("ebnf" "json" "regex") to every tracked
# grammar the generated meta-parser fully consumes. Measured before widening: all 14 already
# passed the verdict assertions this gate has always made, and the whole 14-grammar envelope
# differential costs 3.8 s. Covering 3 of 14 was leaving measurement on the table.
# ⚠️ The three `*_lrm_extracted` grammars are deliberately absent: the hand-written frontend
# (arm 1) rejects them, so there is no pair to diff.
GRAMMARS=(
    "builtin_return_annotation"
    "builtin_semantic_annotation"
    "ebnf"
    "json"
    "regex"
    "return_annotation"
    "rtl_const_expr"
    "rtl_frontend"
    "semantic_annotation"
    "systemverilog"
    "systemverilog_lrm_profiled_generated"
    "systemverilog_lrm_profiled_wrapper"
    "systemverilog_preprocessor"
    "vhdl"
)

# LANG-CAPABILITY-AUDIT.10.6 part 2 — the ENVELOPE RATCHET.
#
# The differential's first run found real, located divergences between the hand-written
# frontend and the parser generated from `grammars/ebnf.ebnf`. They are defects in
# `ebnf.ebnf`, they are ROUTED to their own leaves, and they are NOT this gate's to fix — but
# they must not be allowed to grow, and the six grammars that ARE envelope-equivalent must not
# be allowed to lose it.
#
# So each grammar carries a labelled ceiling instead of a blanket pass. A count ABOVE the
# ceiling fails the gate; a count BELOW it fails too, with a message to lower the ceiling —
# a floor that can only be met and never tightened is the exact failure `.10.9` had to
# replace, and it is not being reintroduced here.
#
# ⛔ A ceiling is LOWERED as the owning leaf lands its fix. It is never RAISED to land a change.
envelope_divergence_ceiling() {
    case "$1" in
        # ✅ ENVELOPE-EQUIVALENT — the meta-parser reproduces the hand-written frontend's
        # envelope exactly. `ebnf` itself is in this set: the meta-grammar is self-hosting at
        # OUTPUT level, not merely at verdict level.
        builtin_return_annotation) echo 0 ;;
        builtin_semantic_annotation) echo 0 ;;
        ebnf) echo 0 ;;
        rtl_const_expr) echo 0 ;;
        rtl_frontend) echo 0 ;;
        vhdl) echo 0 ;;
        # LANG-CAPABILITY-AUDIT.10.13 — `regex_flags := /([gimsuyx]*)/` matches ACROSS trivia
        # and eats the leading `[gimsuyx]` run of the next token (`members` → `embers`).
        json) echo 2 ;;
        semantic_annotation) echo 6 ;;
        # .10.13 plus LANG-CAPABILITY-AUDIT.10.14 — a leading `@annotation` binds to the
        # PREVIOUS rule's expression instead of the rule it precedes.
        # GRAMMAR-WELLFORMED.H.20.3 (2026-09-24, PGEN-GRAMMAR-WELLFORMED-0185) — 6 -> 5, LOWERED: the
        # sixth row left with the FRONTEND, not the grammar. Under the HEAD binary the grammar reads 5
        # at HEAD, at `c8b11f3ac` (its last edit) and at `3cb4b95b3` (the vintage this ceiling was set
        # on) alike — the same five sites each time, all .10.14 pairs: extraction_target /
        # positive_integer, number_literal / float, integer. The gate had read `5 < 6` as a stale
        # ceiling since the frontend fix landed and nobody lowered it; measured red on the 1.0.245
        # ceremony (s377) beside the systemverilog row.
        return_annotation) echo 5 ;;
        # REGEX-PCRE2-FIDELITY ROUTED-IN-5, part 3 (PGEN-REGEX-PCRE2-0063, regex 1.1.112) — 38 -> 37, LOWERED. The entry at
        # `hex_escape` left: its `@type` line followed `simple_escape_letter_relaxed`, a rule with no return annotation,
        # and was read as part of that rule (a .10.14 site). The rules of `N` stand between the two now, and the last of
        # them ends in a return annotation. `ebnf.ebnf` is not repaired by this: the count went down by the grammar's
        # shape.
        # 37 -> 59 by REGEX-PCRE2-FIDELITY ROUTED-IN-5, part 3, eleventh slice (PGEN-REGEX-PCRE2-0083, regex release 1.1.117, 2026-12-14),
        # read in that release's pre-flight and ATTRIBUTED (`ebnf_dual_run_diff --envelope-differential` under
        # PGEN_ENVELOPE_DUMP_ALL=1, the 1.1.116 grammar and the release's, one tool build, every row of both full dumps
        # classed). Every row of both dumps is the .10.14 class: a rule-level directive line that arm 2 binds to the tail
        # of the rule before it, or reads as the annotated rule's own first token. No row of any other class. The
        # envelope reads 354 rules in the 1.1.116 grammar and 538 in the release's, which writes the options x and xx
        # in the grammar (facts, scopes, predicates, an ordered choice) and declares 21 witnesses (`@witness`,
        # ENGINE-UNIVERSAL-SERVICES.148), 6 of them on a line that arm 2 misreads. Rows by directive, 1.1.116 -> 1.1.117:
        # `@witness` 0 -> 12, `@predicate` 4 -> 8, `@emit_fact` 2 -> 6, `@open_scope` 2 -> 6, `@branch_policy` 0 -> 2,
        # `@generate` 10 -> 6; `@profiles` 6, `@transform` 6, `@type` 3, `@gen_predicate` 2 and `@sample` 2 as before.
        # The defect is arm 2's (`ebnf.ebnf`, LANG-CAPABILITY-AUDIT.10.14), whose repair lowers this ceiling.
        # Still 59 after the maintenance update of 2026-12-14 (PGEN-REGEX-PCRE2-0084, leaf REGEX-PCRE2-FIDELITY.4.8.1,
        # release 1.1.117 kept): 540 rules, two of them new, three witnesses and four generation-side gates added. Each
        # of the four directive groups stands after a rule that ends in a return annotation, so arm 2 binds it to its
        # own rule; a first placement, two groups after rules with no annotation, read 63 and was moved.
        # 59 -> 57, LOWERED, by the speed repair of regex release 1.1.117 (PGEN-REGEX-PCRE2-0085, 2026-12-15, the release's
        # second maintenance update; 541 rules). The two rows that left are a `@witness` site: `raw_control_char` lists
        # its 28 characters, the sample generator writes them, and the rule's declaration is gone (`@witness` 12 -> 10;
        # every other directive's rows as before: `@predicate` 8, `@emit_fact` 6, `@open_scope` 6, `@transform` 6,
        # `@generate` 6, `@profiles` 6, `@type` 3, `@branch_policy` 2, `@gen_predicate` 2, `@sample` 2). A first placement
        # of the repair's new rule `modifier_spec_ahead`, which has no return annotation, right before the
        # `@predicate_def` group of `branch_reset_open` read 61 (two rows of that same class) and was moved, not counted.
        # Both dumps read with one tool build under PGEN_ENVELOPE_DUMP_ALL=1. `ebnf.ebnf` is not repaired by this.
        # Still 57 at regex release 1.1.118 (PGEN-REGEX-PCRE2-0096, 2026-12-15; 578 rules, 37 witnesses). A first placement of
        # three directive groups after rules with no return annotation read 63 and was moved, not counted. Rows by
        # directive: `@witness` 10, `@predicate` 8, `@emit_fact` 6, `@open_scope` 6, `@profiles` 6, `@generate` 6, `@type` 5,
        # `@transform` 4, `@branch_policy` 2, `@gen_predicate` 2, `@sample` 2. No row of any other class.
        # Still 57 at regex release 1.1.119 (PGEN-REGEX-PCRE2-0098, 2026-12-15; 595 rules, 42 witnesses). A first placement of
        # the option n's rules read 60 and was moved, not counted. Rows by directive, all 57 read under
        # PGEN_ENVELOPE_DUMP_ALL=1: 1.1.118's, directive for directive. No row of any other class.
        regex) echo 57 ;;
        # SV-CORPUS-GRAD.13c.2i — 150 -> 151, and the extra divergence is NAMED rather than bumped.
        # The ceiling was set at 150/13 880 tokens on 2026-07-31; `019e1739` (2026-08-09,
        # SV-CORPUS-GRAD.3.20) then added `use_clause_param_override_sv_only` carrying an INLINE
        # `@probe_sample:`, and arm 1 emits `semantic_annotation_inline` where arm 2's projection
        # emits `semantic_annotation` — the SAME blind spot already named on the svpp row below,
        # whose population here is 37. ⇒ one more instance of an accepted asymmetry, not a new
        # fidelity loss. ⛔ It was invisible for ~2.5 weeks because the report's divergence list is
        # capped at 40 and this one sits past it; `PGEN_ENVELOPE_DUMP_ALL=1` now lifts that cap,
        # which is how the row above was identified at all.
        #
        # GRAMMAR-WELLFORMED.H.20 — 151 -> 155, and all FOUR extra divergences are NAMED,
        # ATTRIBUTED to an exact commit, and each MECHANISM proven by a surgical one-edit control.
        # Nothing is being landed by this raise: all ten commits that touched
        # `grammars/systemverilog.ebnf` between 2026-08-18 and 2026-08-21 shipped under their own
        # leaves and their own gates, and this is the ADJUDICATION of already-shipped work — the
        # same shape as the .13c.2i entry above. The rows, from a per-vintage census run with the
        # binary PINNED (so arm 2 could not vary):
        #
        #   `4a2703cf` (.13c.2o) 151 -> 152  covergroup_declaration_sv_2023
        #        return_scalar -> return_object. ⛔ NOT a projection asymmetry — a LIVE frontend
        #        defect: `rust/src/ebnf_frontend.rs:713` extract_inline_return_annotation_payload
        #        TRACKS an in-body comment (so a `|` inside one cannot terminate the payload) but
        #        never TRIMS it, so the comment lands inside the payload text and
        #        classify_return_annotation (:1472) reads a string that starts `{` and does not end
        #        `}`. It ships verbatim in generated/systemverilog_return_annotations.json.
        #        Owned by GRAMMAR-WELLFORMED.H.20.1, which LOWERS this ceiling when it lands.
        #   `222f7ddb` (.13c.2v) 152 -> 153  primary_dollar_sv_only
        #        semantic_annotation -> rule_reference — LANG-CAPABILITY-AUDIT.10.14.
        #   `958fcc24` (.13c.2y) 153 -> 155  kw_implements_e133e2cb + kw_implies_470cec58
        #        <absent> -> semantic_annotation AND semantic_annotation -> rule_reference. These
        #        two rows are ONE .10.14 defect: deleting the single `@profiles:` line above
        #        kw_implies_470cec58 removes BOTH and nothing else.
        #
        # ⇒ NO new divergence CLASS was created and NO site was lost; the three moved classes went
        # 56->58, 46->47 and 5->6. ⛔ The argument for raising rather than leaving it red: a gate
        # that is red for a KNOWN reason cannot report an UNKNOWN one, so while this row sat red an
        # envelope regression on any of the other thirteen grammars was invisible behind it.
        #
        # GRAMMAR-WELLFORMED.H.20.3 — 155 -> 211 (2026-09-24, PGEN-GRAMMAR-WELLFORMED-0185): every row
        # NAMED, attributed to an exact commit by a per-vintage census with the binary PINNED at HEAD
        # over all 51 `grammars/systemverilog.ebnf` commits since `958fcc24`, the mechanism re-proven
        # by a surgical one-edit control. Nothing is landed by this raise: the 22 vintages that moved a
        # site all shipped under their own SV leaves and their own ceremonies (the other 29 moved none).
        #   ⭐ Under the pinned binary the ceiling vintage `958fcc24` itself reads 150, not 155: the six
        #   `return_scalar -> return_object` rows — H.20.1's live frontend defect — are GONE, fixed by
        #   EBNF-FRONTEND-SILENT-TRUNCATION.6 (`e042b3e8a`, 2026-09-03: line comments excluded from
        #   inline return-annotation payloads; 0 of 3 801 generated return annotations carry a `#`),
        #   and the one row that defect MASKED (scoped_or_hierarchical_tf_identifier, H.20's C4
        #   prediction) surfaced as semantic_annotation_inline -> semantic_annotation. So the
        #   grammar-attributable delta is +61 net over 150: +83 / -22 sites along the 22 moving vintages
        #   (+74 / -13 as a base-vs-HEAD multiset; nine sites were removed and re-added on the way).
        #   All 211 at HEAD fall in the TWO classes already named on this row and nowhere else:
        #   LANG-CAPABILITY-AUDIT.10.14 (arm 2 binds a rule's leading `@annotation` to the PREVIOUS
        #   rule) — 69 `<absent> -> semantic_annotation` rows, EVERY one paired with a
        #   `semantic_annotation -> <first body token>` row at rule i+1 (rule_reference 91, group_open 4,
        #   semantic_annotation 2, regex 1, operator 1) = 168; and arm 2's inline / rule-level
        #   annotation blind spot (the svpp row's class) — semantic_annotation_inline ->
        #   semantic_annotation 41, -> return_object 2 = 43. The +83 are `@profiles:` / `@sample:` /
        #   `@predicate:` / `@emit_fact:` / `@probe_sample:` lines the SV leaves wrote above or inside
        #   rules (largest: `5a792c0b6` .3.39 +18, `ac2aa0126` .13e.7 +14, `0fcd8f5fa` .27 +9,
        #   `8e8435db9` .3.42 +8, `ab7b00fdf` .3.66 +6); the -22 are rules deleted or re-homed
        #   (`e7dc5c2da` .3.45 -8: cast, clocking_event_sv_2023, net_type_*, nettype_identifier*,
        #   property_declaration; `3bb309d93` .3.67 -4; `58ab2e93e` .13c.2m -3; `8076505a8` .3.65 -2;
        #   `8e8435db9` -2; `fd325703e`, `6c1a02913`, `ab7b00fdf` -1 each). The full table:
        #   docs/tasks/GRAMMAR-WELLFORMED.md `H.20.3`.
        #   C5 (scratch copy, ONE edit: the `@profiles:` line above lrm_directive_name_sv_only deleted):
        #   211 -> 210 — exactly its semantic_annotation -> rule_reference row and
        #   lrm_directive_name_shared's `<absent> -> semantic_annotation` row go, and the NEXT rule's
        #   leading `@sample:` (opaque_directive_line) rebinds onto lrm_directive_name_sv_only as a
        #   new `<absent> -> semantic_annotation` row: the pairing and H.20's masking lesson in one run.
        # ⇒ the SV grammar is not wrong at any of the 211 (annotation COUNTS match in both arms; arm 1,
        # the shipping frontend, routes every one to its rule). This ceiling comes DOWN when .10.14
        # lands in grammars/ebnf.ebnf (expected: the 168 go), never up to land a grammar change.
        # 211 -> 208 (2026-09-28, PGEN-ENGINE-UNIVERSAL-SERVICES-0163, release 1.0.246 — a FALL locked
        # in, not a raise): the release's grammar edit (ENGINE-UNIVERSAL-SERVICES.111 ungated the
        # class_type escape arm and split scoped_block_type_identifier's prefix; SV-CORPUS-GRAD.33
        # deleted the dead method_call_receiver_qualifier arm) moved nine rows, six gone / three new,
        # every one in the two classes named above and read from the full dump
        # (`ebnf_dual_run_diff --envelope-differential` under PGEN_ENVELOPE_DUMP_ALL=1, HEAD grammar
        # vs the release grammar, one binary). .10.14 class 168 -> 166: gone — the deleted rule's
        # `<absent> -> semantic_annotation` row and its paired `semantic_annotation -> probe_sample`
        # row at method_call_receiver_sv_2017, wildcard_escape_class_type_head's `@profiles ->
        # rule_reference` row, scoped_block_type_identifier's row (re-homed onto the new prefix name);
        # new — scoped_block_type_scope_prefix's leading `@profiles -> rule_reference class_scope_plain`
        # row and scoped_block_type_identifier's re-homed row. Inline blind-spot class 43 -> 42: gone —
        # class_type's `@predicate` inline row (its next token is now the ungated escape arm) and
        # method_call_receiver_sv_2017's `probe_sample -> return_object` row; new — that site's
        # `probe_sample -> semantic_annotation` row (the same blind spot, one row where two were).
        # 166 + 42 = 208. Nothing else moved; the other thirteen grammars' rows are unchanged.
        # 208 -> 196 (2026-10-02, PGEN-SV-CORPUS-GRAD-0425, release 1.0.248 — a FALL locked in, not a
        # raise): SV-CORPUS-GRAD.39 removed the fifteen declarative separator `@sample`s that
        # ENGINE-UNIVERSAL-SERVICES.98 made redundant (the fourteen `` `name `` directive keywords, the
        # `" / "` on timeunit_separator_slash, the `` `FOO\n `` on opaque_directive_line), and the
        # envelope differential (`ebnf_dual_run_diff --envelope-differential` under
        # PGEN_ENVELOPE_DUMP_ALL=1, the 1.0.247 grammar vs this one, one binary) read 14 rows GONE and
        # 2 NEW: gone — the .10.14 annotation-placement pairs the samples produced, one per token
        # (`semantic_annotation(sample) -> rule_reference trivia` at token 1 of opaque_directive_line and
        # of each kw_dir_* that carried one, and the `<absent> -> semantic_annotation(sample)` half at
        # the previous token's end: kw_dir_resetall, kw_dir_undef, kw_dir_timescale,
        # kw_dir_default_nettype, kw_dir_unconnected_drive, kw_dir_nounconnected_drive,
        # kw_dir_celldefine, kw_dir_endcelldefine, kw_dir_pragma, kw_dir_line, kw_dir_begin_keywords,
        # kw_dir_end_keywords, kw_dir_undefineall, opaque_directive_line); new — the SAME blind spot
        # re-homed onto the one annotation left at that site, the `@profiles: ["sv_2017", "sv_2023"]`
        # of the SV-only `undefineall` token: kw_dir_end_keywords `<absent> -> semantic_annotation
        # (profiles)` at token 3 and kw_dir_undefineall `semantic_annotation(profiles) -> rule_reference
        # trivia` at token 1 (on 1.0.247 the sample rows stood there). The timeunit_separator_slash
        # sample had no row. .10.14 class 166 -> 154, inline blind-spot class 42 unchanged: 154 + 42 =
        # 196. The grammar's own arm (the `local ::` prefix on split_callable_receiver_scope) moved no
        # row; the other thirteen grammars' rows are unchanged.
        # ⛔ RAISED 196 -> 200 by SV-CORPUS-GRAD.43 (release 1.0.249, the opt-in tolerance profile), ATTRIBUTED
        # the same way (the 1.0.248 grammar vs this one, one binary, PGEN_ENVELOPE_DUMP_ALL=1, the annotation
        # payloads normalised because every `@profiles` list naming sv_2023 now also names sv_2023_tolerant and
        # re-spells 173 existing rows without adding one): exactly FOUR rows NEW, zero gone — the inline
        # blind-spot pair `semantic_annotation_inline(sample) -> semantic_annotation(sample …)` at token 0 of
        # tolerated_method_prototype_with_lifetime, tolerated_constraint_set_with_solve,
        # tolerated_cross_item_hierarchical and tolerated_foreach_selected_array, the four rules that carry a
        # rule-head `@sample:` so the certificate's generator can witness past their lookaheads. Inline
        # blind-spot class 42 -> 46, .10.14 class 154 unchanged: 154 + 46 = 200. A rule-level `@sample` line
        # would have cost two .10.14 rows per rule instead. The profile's ten gated rules and seven host
        # alternatives moved no other row.
        # 200 -> 201 by SV-CORPUS-GRAD.45 (release 1.0.250, the tolerant profile's fifth member), ATTRIBUTED the
        # same way (`ebnf_dual_run_diff --envelope-differential` under PGEN_ENVELOPE_DUMP_ALL=1, the 1.0.249
        # grammar against the release's, one tool build): 200 rows -> 201, exactly ONE row new and zero gone —
        # the inline blind-spot pair (`semantic_annotation_inline` vs `semantic_annotation`, payload `sample`)
        # at the rule-head `@sample: "a.b.c"` of tolerated_bins_expression_hierarchical, the same class as its
        # sibling tolerated_cross_item_hierarchical; that class 17 -> 18, every other class count unchanged.
        # 201 -> 203 by SV-CORPUS-GRAD.47 (release 1.0.251, the size token split by edition), ATTRIBUTED the same
        # way (the 1.0.250 grammar against the release's, one tool build, rows compared modulo rule_index since a
        # rule was inserted): exactly TWO rows new and zero gone, both the .10.14 class on a @profiles directive
        # whose rule body is a bare regex terminal — arm 2 binds the `@profiles: [sv_2023, sv_2023_tolerant]` line
        # of the new twin integral_number_leading_zero_size_sv_2023 to the TAIL of integral_number (token 6,
        # arm1 null vs arm2 semantic_annotation) and reads the twin's own first token as that annotation where
        # arm 1 reads the regex (token 1, semantic_annotation vs regex). The `profiles` class 51 -> 52 and one
        # `semantic_annotation -> regex` row; every other class count unchanged.
        systemverilog) echo 203 ;;
        systemverilog_lrm_profiled_generated) echo 317 ;;
        # .10.14 plus the two documented arm-2 blind spots: `[> …]` lexical annotations (which
        # arm 2 misparses as character classes) and arm 1's inline/rule-level annotation
        # distinction, which arm 2 does not represent.
        # 15 -> 80 by SV-CORPUS-GRAD.13c.2v.20 (release 1.0.9), ATTRIBUTED (`ebnf_dual_run_diff --envelope-differential`
        # under PGEN_ENVELOPE_DUMP_ALL=1, the 1.0.8 grammar and the release's, one tool build): ⚠️ the 1.0.8 grammar
        # already read 26 (23 `[> …]` rows — 1.0.8's eleven new directive keywords each carry `[>! /\w/]` — and 3
        # `@sample` rows), past this ceiling and unseen, because this gate runs at a push and none fell inside the
        # release. The release's 80, every row classed: 32 `[> …]` lines read as character classes (the twenty
        # directive keywords, `kw_line_word`, and eleven generation-side boundaries of .13c.2v.16 — the escaped
        # identifiers, the slashes, the line comments, the object-like macro name); 46 the .10.14 class, a rule-level
        # directive bound to the PREVIOUS rule — 44 `@profiles` rows (the release's edition-gated rules) and 2
        # `@quantified_separator` (pp_group_item); 2 the .10.13 class, arm 2's `regex_flags` eating the leading `m` of
        # `macro_argument_in_square` / `_in_curly` after `/\[/` and `/\{/`. No row of any other class.
        # 80 -> 143 by GRAMMAR-WELLFORMED.H.20.4 (svpp release 1.0.19, 2026-11-12), ATTRIBUTED the same way
        # (`ebnf_dual_run_diff --envelope-differential` under PGEN_ENVELOPE_DUMP_ALL=1, the 1.0.18 grammar and the
        # release's, one tool build). ⚠️ The row had read `fail` since release 1.0.10 (81, then 90, 137, 134, 135, 138,
        # 142) and nine release chains passed over it: the target they ran is the report form, which exits 0. The
        # 1.0.18 grammar reads 142 and the release's 143, every row classed, and no row of any other class:
        #   105 the .10.14 class, a rule-level directive bound to the PREVIOUS rule: 68 `@profiles` rows (67 in 1.0.18;
        #       the release adds `macro_usage_arguments_line` and `macro_argument_string_lines` and one row), 28
        #       `@refusal` (the refusal rules of releases 1.0.12 and 1.0.13), 8 `@sample`, 1 `@quantified_separator`;
        #    36 `[> …]` lines read as character classes (of the grammar's 38 such lines);
        #     2 the .10.13 class, arm 2's `regex_flags` eating the leading `m` after `/\[/` and `/\{/`.
        # The svpp release ceremony now stops on a red row of this table (scripts/svpp_release_ceremony.sh,
        # phase_mirror), so the next row past this ceiling is read at the release that adds it.
        # 143 -> 154 by SV-CORPUS-GRAD.13c.2v.48 and .13c.2v.49 (svpp release 1.0.20, 2026-11-13), read in that
        # release's pre-flight and ATTRIBUTED the same way (the 1.0.19 grammar and the release's, one tool build, rows
        # compared by rule, token and both arms): 12 rows new and 1 gone, every one the .10.14 class on a `@profiles`
        # line. The release gates ten more rules by edition (the quotation mark read by the edition:
        # macro_argument_string_older, macro_argument_quoted_2023, macro_argument_triple_string,
        # macro_argument_string_2023, triple_quote_ahead, macro_default_piece_line, macro_default_run_line,
        # text_string_2023, text_string_older, and the default's chunk); each line is bound by arm 2 to the tail of
        # the rule before it or read as the gated rule's own first token. `@profiles` rows 68 -> 79; `@refusal` 28,
        # `@sample` 8, `@quantified_separator` 1, `[> …]` lines 36 and `regex_flags` 2 as before. No row of any other class.
        # 154 -> 167 by SV-CORPUS-GRAD.13c.2v.50 and .13c.2v.52 (svpp release 1.0.21, 2026-11-16), read in that
        # release's pre-flight and ATTRIBUTED the same way (the 1.0.20 grammar and the release's, one tool build, every
        # row of both full dumps classed): 13 rows more, every one the .10.14 class on a `@profiles` line. The release
        # adds 21 `@profiles` lines (74 -> 95): the macro string's rules, the 1800-2023 pieces of a macro's text and the
        # token `""" are gated by edition. Each line is bound by arm 2 to the tail of the rule before it or read as
        # the gated rule's own first token. `@profiles` rows 79 -> 92; `@refusal` 28, `@sample` 8,
        # `@quantified_separator` 1, `[> …]` lines 36 and `regex_flags` 2 as before. No row of any other class.
        # 167 -> 168 by the same release's sixth grammar candidate (2026-11-17, after its second chain stopped), read
        # in the pre-flight and ATTRIBUTED the same way (the fifth candidate and the sixth, one tool build, rows
        # compared by rule, token and both arms): 1 row new and none gone, the .10.14 class on the `@profiles` line of
        # the one rule the candidate adds, `macro_string_triple_string` (a triple-quoted string inside a macro string
        # closes on its line), read as that rule's own first token. `@profiles` lines 95 -> 96, rows 92 -> 93.
        # 168 -> 177 by SV-CORPUS-GRAD.13c.2v.54 (svpp release 1.0.22, 2026-11-17), read in that release's pre-flight and
        # ATTRIBUTED the same way (the 1.0.21 grammar and the release's, one tool build, every row of both full dumps
        # classed, rows compared by rule, token and both arms: 13 new and 4 gone). 9 rows more, each of a class
        # already here: 6 the .10.14 class on a `@profiles` line (lines 96 -> 100: macro_string_piece_2017,
        # macro_string_chunk_2017, macro_text_quote_line and macro_text_string_continued_2023 are gated by edition;
        # rows 93 -> 99), 1 the same class on a `@sample` line (macro_text_string_continued, the one string that
        # generation continues over a line; rows 8 -> 9), 2 `[> …]` lines read as character classes (the lines of
        # macro_text_name_ending_in_a_backtick and macro_text_lone_backslash; rows 36 -> 38). `@refusal` 28,
        # `@quantified_separator` 1 and `regex_flags` 2 as before. No row of any other class.
        # 177 -> 178 by SV-CORPUS-GRAD.13c.2v.63 (svpp release 1.0.24, 2026-11-18), measured BEFORE the gates ran and
        # ATTRIBUTED the same way (the 1.0.23 grammar and the release's, one tool build, every row of both full dumps
        # classed, rows compared by both arms: 1 new and none gone). The one row is the `[>! /\S/]` line of the
        # release's one new rule, macro_text_escaped_name (generation writes white space after an escaped name in a
        # macro's text), read as a character class (rows 38 -> 39). `@profiles` 99, `@sample` 9, `@refusal` 28,
        # `@quantified_separator` 1 and `regex_flags` 2 as before. No row of any other class.
        # 178 -> 186 by SV-CORPUS-GRAD.13c.2v.65 (svpp release 1.0.25, 2026-11-20), attributed the same way after the
        # pre-flight's gate read 186 (the 1.0.24 grammar and the release's, one tool build, PGEN_ENVELOPE_DUMP_ALL=1, every
        # row of both full dumps classed and compared by both arms; rust/target/svpp_1025g/dual/). `@profiles` 99 -> 104:
        # the release's new profile-gated rules (macro_string_continuation, macro_string_continued_text,
        # macro_string_continued_run, and the refusal rules refused_define_head_escaped, refused_open_macro_string,
        # refused_open_triple_macro_string, refused_define_triple_open, refused_open_triple_quote), less the three it
        # removed (macro_text_quote_line, macro_text_quote_2023, macro_triple_string_chunk). `@refusal` 28 -> 29: the new
        # macro_text_split_across_string. `@sample` 9 -> 10: macro_text_string_continued's sample rewritten, and the new
        # sample of macro_string_continuation. `regex_flags` 2 -> 3: `/\\\r?\n/ macro_string_continued_text?`, whose `m`
        # the second arm reads as a regex flag. `[> …]` 39 and `@quantified_separator` 1 as before; unmapped 45 as before.
        # No row of any other class.
        # 186 -> 201 by SV-CORPUS-GRAD.13c.2v.68, release 1.0.26 (2026-11-20), attributed the same way after the pre-flight's gate read 201 (the 1.0.25
        # grammar and the release's, one tool build, PGEN_ENVELOPE_DUMP_ALL=1, every row of both full dumps classed and
        # compared by rule, token and both arms: 17 new and 2 gone; rust/target/svpp_1026g/dual/). `@profiles` lines
        # 105 -> 114, rows 104 -> 113: the edition-gated rules of the reading of a define in an ignored group
        # (group_define_comment_ahead, group_define_paste, group_define_macro_string, group_define_triple_macro_string,
        # group_define_macro_string_piece, group_define_triple_macro_string_piece, group_define_string_piece,
        # group_define_string_chars) and macro_reference_escaped_quote_name_2005. `@refusal` lines 30 -> 32, rows
        # 29 -> 32: the new refused_group_define_split_string and refused_group_backtick (4 rows new and 1 gone: the
        # row binding conditional_unterminated's line to the rule before it moved to refused_lone_backtick). `[> …]` rows 39 -> 42:
        # the lines of group_define_line, group_define_line_comment and group_define_escaped_usage (one more row on
        # macro_reference_escaped_text changed its second arm, the rule's new first alternative). `@sample` 10,
        # `@quantified_separator` 1 and `regex_flags` 3 as before. No row of any other class.
        # 201 -> 205 by SV-CORPUS-GRAD.13c.2v.70 and .13c.2v.69, release 1.0.27 (2026-11-21), attributed the same way after the pre-flight's gate read
        # 205 (the 1.0.26 grammar and the release's, one tool build, PGEN_ENVELOPE_DUMP_ALL=1, every row of both full
        # dumps compared by rule, token and both arms: 8 new and 4 gone; rust/target/svpp_1027/dual/). `@profiles` lines
        # 114 -> 118, rows 113 -> 117: the new edition-gated rules text_string_2005, open_string_text_1800 and
        # open_string_text_2005 (each read as its own first token), and the tail of open_string_text, to which arm 2
        # binds the line of open_string_text_1800; the line of macro_text_string_continued (now gated to the 1800
        # editions) adds no row. Four
        # rows rewritten, none of a new class: macro_text_string_continued's `@sample` row and group_define_escaped_usage's
        # `[> …]` row each read the rule's new regex as arm 2; text_quoted's `@profiles` row moved from token 4 to 6
        # (the rule's new third alternative); text_string_older's row reads its new profile list (sv_2017 alone).
        # `@refusal` 32, `@sample` 10, `[> …]` 42, `@quantified_separator` 1 and `regex_flags` 3 as before. No row of
        # any other class.
        systemverilog_preprocessor) echo 205 ;;
        # ⚠️ NOT a defect count — arm 1 RESOLVES `include(…)` and splices in 1398 rules while
        # arm 2 stops at the directive, so the two arms describe different rule sets. This is
        # the one grammar where the token counts cannot be read as parity, and the report's
        # `unresolved_include_directives` field says so on its own.
        systemverilog_lrm_profiled_wrapper) echo 1399 ;;
        *) echo -1 ;;
    esac
}

# Arm-2 constructs the projection has no mapping for. Same ratchet discipline: a NEW unmapped
# construct is a blind spot in the measurement itself, so it must fail rather than pass quietly.
envelope_unmapped_ceiling() {
    case "$1" in
        # The `[> …]` lexical annotations arm 2 reads as character classes: 12 -> 33 by SV-CORPUS-GRAD.13c.2v.20
        # (release 1.0.9; 1.0.8 already read 23), exactly the grammar's 33 `[> …]` lines. A bracket class inside one
        # (`[>! /[^ \t]/]`) ends arm 2's character class early and refuses the grammar, as does a `[> …]` line right
        # after a rule that ends in a return annotation — the grammar spells around both, .13c.2v.20.
        # 33 -> 38 by GRAMMAR-WELLFORMED.H.20.4 (svpp release 1.0.19): still exactly the grammar's `[> …]` lines, 38 of
        # them since release 1.0.18 (`grep -c '^\[>' grammars/systemverilog_preprocessor.ebnf`), and no other construct.
        # 38 -> 39 by svpp release 1.0.20: the grammar's 39 `[> …]` lines, the new one on macro_argument_string_2023
        # (generation writes no quotation mark right after a string, so an empty string and the next string never
        # make three in a row).
        # 39 -> 41 by svpp release 1.0.21: the grammar's 41 `[> …]` lines, the two new ones on macro_text_string and
        # on macro_string_quote_2023 (under 1800-2023 generation writes no quotation mark right after a string of
        # macro text, nor right after a `" token, where the page would read the token `""").
        # 41 -> 44 by svpp release 1.0.22: the grammar's 44 `[> …]` lines, the three new ones on
        # macro_text_string_continued (generation writes no quotation mark right after a string continued over a
        # line), on macro_text_name_ending_in_a_backtick (nothing but white space after an escaped name that ends in
        # a backtick) and on macro_text_lone_backslash (no line end right after it, which would make it a
        # continuation).
        # 44 -> 45 by svpp release 1.0.24: the grammar's 45 `[> …]` lines, the new one on macro_text_escaped_name
        # (white space after an escaped name in a macro's text: the lexeme was an alternative with no name, and a
        # generated sample could write a string literal directly after it, ledger SVPP-0059).
        # 45 -> 48 by svpp release 1.0.26: the grammar's 48 `[> …]` lines, the three new ones on group_define_line
        # (generation writes nothing after a define in an ignored group but its line end), group_define_line_comment
        # (nothing after a line comment there but the line end) and group_define_escaped_usage (white space after an
        # escaped macro usage in such a define).
        # 48 -> 49 by svpp release 1.0.27: the grammar's 49 `[> …]` lines, the new one on text_string_2005 (generation
        # writes no quotation mark right after a 1364-2005 string literal, as after text_string).
        systemverilog_preprocessor) echo 49 ;;
        *) echo 0 ;;
    esac
}

# LANG-CAPABILITY-AUDIT.10.6 — the PERL arm is RETIRED.
#
# This gate was born as a Perl->Rust migration oracle: it diffed `tools/ebnf_to_json.pl`
# against the hand-written Rust frontend. That migration is COMPLETE, and the arm had
# decayed into a liability — measured, it was blind to 25 of regex.ebnf's 276 rules (the
# whole modern `code_*` family) and the gate PASSED that as `perl_under_reports`. It also
# compared `sorted(set(rule_names))` only, so two frontends could tokenize every rule body
# differently and still report `parity`.
#
# The "dual run" is now the duality that actually matters and the name is finally accurate:
#   arm 1 — the hand-written Rust frontend (`ast_pipeline --emit-raw-ast-json`)
#   arm 2 — the parser GENERATED from grammars/ebnf.ebnf (`ebnf_dual_run_diff`)
# Arm 2's verdict is the SELF-HOSTING measurement, and it is what this gate asserts.
#
# ⭐ LANG-CAPABILITY-AUDIT.10.6 PART 2 — the OUTPUT-level comparison is now BUILT.
#
# Retiring the Perl arm had left this gate with only a verdict: arm 1 yields a raw-AST
# envelope and arm 2 yielded `Ok`/`Err`, so nothing compared what the two arms actually
# PRODUCE. `pgen::ebnf_envelope_differential` closes that: it projects arm 2's typed AST into
# arm 1's `raw_ast` token vocabulary and diffs them token by token, in ONE process that runs
# both arms (so the two sides can never be compared across stale artifacts). Every run also
# executes the differential's positive AND negative ground-truth controls first and REFUSES
# to report if either misses.
#
# The `envelope_*` columns below are that measurement. `envelope_equiv` is the real
# frontend-REPLACEMENT verdict — a verdict-level pass says the meta-parser READS a grammar;
# only envelope equivalence says it reads it the SAME WAY.

AST_PIPELINE_BIN="$RUST_DIR/target/debug/ast_pipeline"
RUST_DIFF_BIN="$RUST_DIR/target/debug/ebnf_dual_run_diff"
BOOTSTRAP_EBNF_JSON="$WORK_DIR/bootstrap_ebnf.json"
BOOTSTRAP_EBNF_PARSER_RS="$WORK_DIR/bootstrap_ebnf.rs"

if ! [[ "$STRICT" =~ ^[01]$ ]]; then
    echo "error: PGEN_EBNF_DUAL_RUN_STRICT must be 0 or 1" >&2
    exit 2
fi

mkdir -p "$STATE_DIR" "$LOG_DIR" "$WORK_DIR"

print_log_excerpt_on_failure() {
    local label="$1"
    local log_path="$2"
    local status="$3"
    local max_head_lines="${4:-120}"
    local max_tail_lines="${5:-40}"

    echo "error: ${label} failed with exit code ${status}" >&2
    echo "log: ${log_path}" >&2
    if [[ ! -f "$log_path" ]]; then
        echo "(log file missing)" >&2
        return
    fi
    if [[ ! -s "$log_path" ]]; then
        echo "(log file is empty)" >&2
        return
    fi

    local total_lines
    total_lines=$(wc -l <"$log_path" | tr -d ' ')
    echo "--- begin ${label} log ---" >&2
    if [[ "$total_lines" -le "$max_head_lines" ]]; then
        cat "$log_path" >&2
    else
        sed -n "1,${max_head_lines}p" "$log_path" >&2
        echo "--- log truncated; showing last ${max_tail_lines} lines of ${total_lines} ---" >&2
        tail -n "$max_tail_lines" "$log_path" >&2
    fi
    echo "--- end ${label} log ---" >&2
}

run_logged_or_dump() {
    local label="$1"
    local log_path="$2"
    shift 2

    # `set -e` is active for this script, so an UNGUARDED `"$@" >log 2>&1`
    # aborts the whole script AT the failing command: every line below it —
    # including the failure excerpt the 2026-04-06 CI-observability fix added —
    # would never run, and a failing bootstrap step would surface as a bare
    # `make ... Error 1` with the real stderr still hidden in the log file.
    # Capturing the status with `|| status=$?` keeps errexit from firing here;
    # the real exit code is still returned, so the caller still fails fast.
    local status=0
    "$@" >"$log_path" 2>&1 || status=$?
    if [[ "$status" -eq 0 ]]; then
        return 0
    fi

    print_log_excerpt_on_failure "$label" "$log_path" "$status"
    return "$status"
}

# BIN-BUILD-INTEGRITY.3 — the CANONICAL annotation backend, deliberately.
# This binary does three jobs below: it exports the raw AST of `grammars/ebnf.ebnf`
# (the bootstrap seed), generates a parser from that JSON, and exports each tracked
# grammar's raw AST. Since commit 200cae5b an `ebnf_dual_run`-ONLY binary hard-REFUSES
# the generation job, because without `generated_parsers` annotation parsing would
# silently fall back to the hand-rolled bootstrap subset. Building with BOTH features is
# the right answer rather than opting into that fallback: this is a differential harness,
# so the ONE thing it may vary is the arm under test — a degradable annotation backend
# would be a second, uncontrolled variable, and the fallback's own license only covers
# artifacts that are re-derived canonically before being trusted, which a standing gate
# cannot do. It is also the feature set TOOLBOX.md documents for this shared binary path,
# so running this gate no longer replaces the toolbox's dual-feature `ast_pipeline` with
# a single-feature one.
# ⭐ LANG-CAPABILITY-AUDIT.10.6 — building with `ebnf_dual_run` is ALSO what let the Perl
# bootstrap step retire: this binary can now read `.ebnf` directly, so nothing here needs
# a second frontend implementation just to get started.
echo "==> Building ast_pipeline (generated_parsers + ebnf_dual_run path)"
(cd "$RUST_DIR" && cargo build --features "generated_parsers ebnf_dual_run" --bin ast_pipeline >/dev/null)

if [[ ! -x "$AST_PIPELINE_BIN" ]]; then
    echo "error: ast_pipeline binary missing at '$AST_PIPELINE_BIN'" >&2
    exit 1
fi

echo "==> Regenerating EBNF frontend artifacts for dual-run harness"
# The binary above is built with BOTH features, so it reads `.ebnf` directly and the Perl
# bootstrap step is unnecessary. (Even on a cold clone this holds: the generated-parser
# cross-check is cfg-gated on `has_generated_ebnf_parser`, so `--features ebnf_dual_run`
# compiles and runs with no `generated/ebnf.rs` present — the same chicken-and-egg breaker
# `rust/Makefile`'s own `regex_parser_bootstrap` relies on.)
run_logged_or_dump \
    "bootstrap EBNF raw-AST export (Rust frontend)" \
    "$LOG_DIR/bootstrap_ebnf_raw_ast.log" \
    "$AST_PIPELINE_BIN" "$GRAMMARS_DIR/ebnf.ebnf" --emit-raw-ast-json "$BOOTSTRAP_EBNF_JSON"
run_logged_or_dump \
    "bootstrap EBNF parser generation" \
    "$LOG_DIR/bootstrap_generate_ebnf_parser.log" \
    "$AST_PIPELINE_BIN" "$BOOTSTRAP_EBNF_JSON" --generate-parser --output "$BOOTSTRAP_EBNF_PARSER_RS"

echo "==> Building Rust dual-run report binary"
(cd "$RUST_DIR" && PGEN_EBNF_PARSER_PATH="$BOOTSTRAP_EBNF_PARSER_RS" cargo build --features ebnf_dual_run --bin ebnf_dual_run_diff >/dev/null)

if [[ ! -x "$RUST_DIFF_BIN" ]]; then
    echo "error: Rust dual-run binary missing at '$RUST_DIFF_BIN'" >&2
    exit 1
fi

echo "grammar,rust_parse,rust_parse_full,rust_rule_count,raw_ast_status,parse_end,input_bytes,consumed_pct,envelope_tokens,envelope_agree_pct,envelope_div,envelope_ceiling,envelope_equiv,overall,notes" >"$SUMMARY_CSV"
echo "[]" >"$SUMMARY_JSON"

{
    echo "PGEN EBNF Frontend Dual-Run Differential Summary"
    echo "state_dir: $STATE_DIR"
    echo "strict_mode: $STRICT"
    echo "bootstrap_ebnf_json: $BOOTSTRAP_EBNF_JSON"
    echo "bootstrap_ebnf_parser: $BOOTSTRAP_EBNF_PARSER_RS"
    echo
} >"$SUMMARY_TXT"

failures=0
any_internal_errors=0

for grammar in "${GRAMMARS[@]}"; do
    grammar_file="$GRAMMARS_DIR/${grammar}.ebnf"
    rust_json="$WORK_DIR/${grammar}.rust_parse_report.json"
    rust_raw_ast_json="$WORK_DIR/${grammar}.rust_raw_ast.json"
    envelope_json="$WORK_DIR/${grammar}.envelope_differential.json"
    diff_json="$WORK_DIR/${grammar}.dual_run_diff.json"

    rust_log="$LOG_DIR/${grammar}.rust_parse.log"
    rust_raw_ast_log="$LOG_DIR/${grammar}.rust_raw_ast.log"

    rust_parse="fail"
    rust_parse_full="fail"
    rust_rule_count="-"
    raw_ast_status="skip"
    parse_end="-"
    input_bytes="-"
    consumed_pct="-"
    envelope_tokens="-"
    envelope_agree_pct="-"
    envelope_div="-"
    envelope_equiv="-"
    envelope_ceiling="$(envelope_divergence_ceiling "$grammar")"
    unmapped_ceiling="$(envelope_unmapped_ceiling "$grammar")"
    overall="fail"
    notes="internal error"

    # ⭐ The envelope differential runs in the SAME invocation as the parse report, so both arms
    # come from one process and one input read. `--envelope-differential` exits non-zero if
    # either ground-truth control fails, which is why a control miss aborts the grammar rather
    # than producing an unvalidated number.
    if "$RUST_DIFF_BIN" --input "$grammar_file" --output "$rust_json" \
        --envelope-differential "$envelope_json" >"$rust_log" 2>&1; then
        rust_parse="$(python3 - "$rust_json" <<'PY'
import json,sys
path=sys.argv[1]
data=json.load(open(path))
print("pass" if data.get("parse",{}).get("ok") else "fail")
PY
)"
        rust_parse_full="$(python3 - "$rust_json" <<'PY'
import json,sys
path=sys.argv[1]
data=json.load(open(path))
print("pass" if data.get("parse_full",{}).get("ok") else "fail")
PY
)"
        parse_end="$(python3 - "$rust_json" <<'PY'
import json,sys
path=sys.argv[1]
data=json.load(open(path))
end=data.get("parse",{}).get("span_end")
print(end if end is not None else "-")
PY
)"
        input_bytes="$(python3 - "$rust_json" <<'PY'
import json,sys
path=sys.argv[1]
data=json.load(open(path))
print(data.get("input_bytes","-"))
PY
)"
        consumed_pct="$(python3 - "$rust_json" <<'PY'
import json,sys
path=sys.argv[1]
data=json.load(open(path))
end=data.get("parse",{}).get("span_end")
size=data.get("input_bytes")
if isinstance(end,int) and isinstance(size,int) and size>0:
    print(f"{(end*100.0)/size:.2f}")
else:
    print("-")
PY
)"
    else
        notes="rust parser run failed (see logs/${grammar}.rust_parse.log)"
        any_internal_errors=1
        failures=$((failures + 1))
    fi

    # ⭐ LANG-CAPABILITY-AUDIT.10.6 part 2 — the frontend⟷meta-parser ENVELOPE differential.
    # This is the arm-vs-arm OUTPUT comparison the gate never had; everything above it is a
    # verdict. `envelope_equiv` is the frontend-REPLACEMENT verdict.
    if [[ -f "$envelope_json" ]]; then
        envelope_summary="$(python3 - "$envelope_json" "$envelope_ceiling" "$unmapped_ceiling" <<'ENVELOPE'
import json, sys

report = json.load(open(sys.argv[1]))["envelope_differential"]
divergence_ceiling, unmapped_ceiling = int(sys.argv[2]), int(sys.argv[3])

compared = report["tokens_compared"]
# A not-comparable payload agrees on everything that WAS checked — its kind — so it counts as
# agreement here. The count travels in the report under its own name, so the bound stays visible.
agreed = report["token_matches"] + report["payload_not_comparable"]
percent = (100.0 * agreed / compared) if compared else 0.0
divergences = report["divergence_total"]
unmapped = sum(report["unmapped_arm2_constructs"].values())

problems = []
if divergence_ceiling < 0:
    problems.append("no envelope ceiling is declared for this grammar")
elif divergences > divergence_ceiling:
    problems.append(
        "envelope divergences REGRESSED: %d > ceiling %d" % (divergences, divergence_ceiling)
    )
elif divergences < divergence_ceiling:
    problems.append(
        "envelope divergences IMPROVED to %d (ceiling %d) - lower the ceiling in "
        "envelope_divergence_ceiling() so the gain is locked in"
        % (divergences, divergence_ceiling)
    )
if unmapped > unmapped_ceiling:
    problems.append(
        "the projection met %d arm-2 construct(s) it cannot map (ceiling %d): %s - the "
        "measurement itself has a new blind spot"
        % (unmapped, unmapped_ceiling,
           " ".join(sorted(report["unmapped_arm2_constructs"])))
    )
elif unmapped < unmapped_ceiling:
    problems.append(
        "unmapped arm-2 constructs IMPROVED to %d (ceiling %d) - lower the ceiling in "
        "envelope_unmapped_ceiling()" % (unmapped, unmapped_ceiling)
    )

# `,` is the summary file's separator, so it may never appear in a field.
print("%d|%.2f|%d|%s|%s" % (
    compared,
    percent,
    divergences,
    "yes" if report["is_envelope_equivalent"] else "no",
    "; ".join(problems).replace(",", ";"),
))
ENVELOPE
)"
        IFS='|' read -r envelope_tokens envelope_agree_pct envelope_div envelope_equiv \
            envelope_problems <<<"$envelope_summary"
        if [[ -n "$envelope_problems" ]]; then
            notes="envelope ratchet: ${envelope_problems}"
            failures=$((failures + 1))
        fi
    else
        notes="envelope differential produced no report (see logs/${grammar}.rust_parse.log)"
        any_internal_errors=1
        failures=$((failures + 1))
    fi

    # Arm 1 - the hand-written Rust frontend's raw-AST envelope. With the Perl arm retired
    # there is no second envelope to diff against yet, so this records the rule count as an
    # artifact and asserts only that the export SUCCEEDS. The frontend<->meta-parser envelope
    # differential is the remaining half of LANG-CAPABILITY-AUDIT.10.6.
    if "$AST_PIPELINE_BIN" "$grammar_file" --emit-raw-ast-json "$rust_raw_ast_json" >"$rust_raw_ast_log" 2>&1; then
        rust_rule_count="$(python3 - "$rust_raw_ast_json" <<'RAWAST'
import json,sys
payload = json.load(open(sys.argv[1]))
names = []
for rule in payload.get("raw_ast", []):
    if isinstance(rule, list) and rule:
        head = rule[0]
        if isinstance(head, list) and len(head) >= 2 and head[0] == "rule" and isinstance(head[1], str):
            names.append(head[1])
print(len(names))
RAWAST
)"
        raw_ast_status="exported"
    else
        notes="rust raw_ast export failed (see logs/${grammar}.rust_raw_ast.log)"
        any_internal_errors=1
        failures=$((failures + 1))
    fi

    # The self-hosting assertion: the GENERATED meta-parser must fully consume the grammar,
    # the hand-written frontend must export its envelope, and — since
    # LANG-CAPABILITY-AUDIT.10.6 part 2 — the two arms' ENVELOPES must diff within this
    # grammar's declared ceiling. (Before .10.6 this also required Perl parity, and TOLERATED
    # `perl_under_reports` - a pass that accepted the Perl arm being blind to 25 of
    # regex.ebnf's 276 rules.)
    if [[ "$rust_parse" == "pass" && "$rust_parse_full" == "pass" \
        && "$raw_ast_status" == "exported" && "$notes" != "envelope ratchet: "* ]]; then
        overall="pass"
        if [[ "$envelope_equiv" == "yes" ]]; then
            # ⚠️ No commas in a note: this file is comma-separated and `column -s,` renders it.
            notes="ENVELOPE-EQUIVALENT - ${envelope_tokens} tokens / 0 divergences; the meta-parser reproduces the hand-written frontend exactly (${rust_rule_count} rules)"
        else
            notes="self-hosting verdict pass; envelope ${envelope_agree_pct}% over ${envelope_tokens} tokens; ${envelope_div} divergence(s) at the declared ceiling ${envelope_ceiling} (${rust_rule_count} rules)"
        fi
    else
        if [[ "$notes" == "internal error" ]]; then
            notes="generated meta-parser did not fully consume the grammar"
        fi
        overall="fail"
        # An envelope-ratchet failure has already been counted where it was detected; counting
        # it again here would double-report one problem.
        if [[ "$notes" != "envelope ratchet: "* ]]; then
            failures=$((failures + 1))
        fi
    fi

    python3 - "$grammar" "$rust_parse" "$rust_parse_full" "$overall" "$notes" "$rust_rule_count" "$raw_ast_status" "$parse_end" "$input_bytes" "$consumed_pct" "$rust_json" "$rust_raw_ast_json" "$envelope_json" "$envelope_ceiling" "$diff_json" <<'ENTRY'
import json,sys,os
(
    grammar, rust_parse, rust_parse_full, overall, notes,
    rust_rule_count, raw_ast_status,
    parse_end, input_bytes, consumed_pct,
    rust_json_path, rust_raw_ast_json_path, envelope_json_path, envelope_ceiling, out_path
) = sys.argv[1:]

payload = {
    "grammar": grammar,
    "rust_parse": rust_parse,
    "rust_parse_full": rust_parse_full,
    "overall": overall,
    "notes": notes,
    "rust_rule_count": None if rust_rule_count == "-" else int(rust_rule_count),
    "raw_ast_status": raw_ast_status,
    "rust_parse_end": None if parse_end == "-" else int(parse_end),
    "input_bytes": None if input_bytes == "-" else int(input_bytes),
    "consumed_pct": None if consumed_pct == "-" else float(consumed_pct),
    "envelope_divergence_ceiling": int(envelope_ceiling),
    "artifacts": {
        "rust_json": rust_json_path if os.path.exists(rust_json_path) else None,
        "rust_raw_ast_json": rust_raw_ast_json_path if os.path.exists(rust_raw_ast_json_path) else None,
        "envelope_differential_json": envelope_json_path if os.path.exists(envelope_json_path) else None,
    },
}

# LANG-CAPABILITY-AUDIT.10.6 part 2 - carry the FULL envelope differential, divergence list and
# ground-truth verdicts included, so a failing run is diagnosable straight from the artifact
# instead of needing the gate re-run by hand.
if os.path.exists(envelope_json_path):
    payload["envelope_differential"] = json.load(open(envelope_json_path))

if os.path.exists(rust_json_path):
    payload["rust_report"] = json.load(open(rust_json_path))

with open(out_path, "w") as fh:
    json.dump(payload, fh, indent=2, sort_keys=True)
    fh.write("\n")
ENTRY

    echo "${grammar},${rust_parse},${rust_parse_full},${rust_rule_count},${raw_ast_status},${parse_end},${input_bytes},${consumed_pct},${envelope_tokens},${envelope_agree_pct},${envelope_div},${envelope_ceiling},${envelope_equiv},${overall},${notes}" >>"$SUMMARY_CSV"
done

python3 - "$WORK_DIR" "$SUMMARY_JSON" <<'PY'
import json,glob,os,sys
work_dir, out_json = sys.argv[1], sys.argv[2]
rows = []
for path in sorted(glob.glob(os.path.join(work_dir, "*.dual_run_diff.json"))):
    rows.append(json.load(open(path)))
with open(out_json, "w") as fh:
    json.dump({"entries": rows}, fh, indent=2, sort_keys=True)
    fh.write("\n")
PY

{
    echo "Results:"
    if command -v column >/dev/null 2>&1; then
        column -s, -t "$SUMMARY_CSV"
    else
        cat "$SUMMARY_CSV"
    fi
    echo
    echo "Summary JSON: $SUMMARY_JSON"
    echo "Logs: $LOG_DIR"
    echo "Artifacts: $WORK_DIR"
} >>"$SUMMARY_TXT"

cat "$SUMMARY_TXT"

if [[ "$any_internal_errors" -ne 0 ]]; then
    echo "❌ Internal dual-run harness error(s) detected." >&2
    exit 1
fi

if [[ "$failures" -ne 0 ]]; then
    echo "⚠️  EBNF dual-run differential has $failures failing grammar flow(s)." >&2
    if [[ "$STRICT" -eq 1 ]]; then
        echo "❌ strict mode enabled: failing." >&2
        exit 1
    fi
    echo "ℹ️  strict mode disabled: report-only mode." >&2
else
    echo "✅ EBNF dual-run differential passed for all tracked grammars."
fi
