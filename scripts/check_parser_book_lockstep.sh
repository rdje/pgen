#!/usr/bin/env bash
# PARSER-BOOK-LOCKSTEP — every per-parser book carries a Grammar Reference that describes its grammar AS IT IS. Since
# REPO-HYGIENE.3 item 9 (PGEN-REPO-HYGIENE-0071) the chapter's block is rendered from the grammar's raw AST each time
# the book is built, so a built book cannot describe another grammar; what each book's `--check` holds is the block,
# empty in the page's source, the book running the preprocessor that renders it, and the render itself wherever
# rust/target/debug/ast_pipeline exists (NOT EVALUATED, said, where it does not). The producer is
# scripts/report_grammar_reference.sh; this enforcer runs it over the CLOSED population (`--list`, every
# docs/*_parser_book, which the producer's self-test holds equal to the tree).
#
# Provenance: the director, 2026-11-04 — "make sure sv pp specific mdbook is synced, in lockstep with svpp parser's
# EBNF to help any downstream consumer fully understand all the capabilities svpp has to offer. This is true for all
# PGEN parsers." Measured that day: only the json and rtl_const_expr books named every rule; the SystemVerilog book left
# 708 of 1,721 unnamed; the svpp book said release 1.0.8, schema 6 and "the only profile" two releases after its grammar
# gained four profiles. The svpp schema sentence had been HAND-remediated once already (PGEN-BOOK-DRIFT-0001,
# 2026-06-11) and rotted again: a prose fix holds one cycle, an instrument holds.
#
# ⛔ A family without its page FAILS — there is no pending class. ⛔ The producer must still be able to refuse: an
# unknown family must come back 2 before any verdict here is trusted (a check that cannot fail is not a check).
#
# Exit: 0 = every book holds its block as the build renders it; 1 = a body in a page, a book that does not run the
# preprocessor, a failed render, a missing page; 2 = the instrument cannot evaluate.
set -uo pipefail
# the root is this script's own repository (its path), so a copy of the tree with no .git of its own is read as itself
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2
TAG="parser-book-lockstep"
R=scripts/report_grammar_reference.sh
[ -f "$R" ] || { echo "$TAG: REFUSED (2) — $R is missing, so no book was checked" >&2; exit 2; }
bash "$R" no_such_family --check >/dev/null 2>&1; probe=$?
[ "$probe" -eq 2 ] || { echo "$TAG: REFUSED (2) — the producer did not refuse an unknown family (rc $probe), so its verdicts cannot be trusted" >&2; exit 2; }
fams="$(bash "$R" --list | cut -f1)"
[ -n "$fams" ] || { echo "$TAG: REFUSED (2) — the producer listed no family" >&2; exit 2; }
worst=0; n=0
for f in $fams; do
  n=$((n + 1))
  bash "$R" "$f" --check; rc=$?
  [ "$rc" -gt "$worst" ] && worst=$rc
done
# TIER 3 (PARSER-BOOK-LOCKSTEP.4): every worked example's JSON, replayed on the release probe, for each family whose
# probe embeds the generated parser on disk (a stale probe's family is NOT EVALUATED, by name — never a pass, never a
# false failure); no probe at all is NOT EVALUATED too. A block that DIFFERS shows a tree the parser no longer emits.
ex_line=""; ex_breach=0
# the replay's own readings (the pattern reading of an elided tree, the printf decoder), each passing and failing: no probe needed
if ! python3 -I scripts/replay_book_examples.py --self-test >/dev/null 2>&1; then
  echo "$TAG: BREACHED (1) — the example replay's self-test fails: python3 scripts/replay_book_examples.py --self-test" >&2
  worst=1
fi
if [ -x rust/target/release/parseability_probe ]; then
  ex_out="$(python3 -I scripts/replay_book_examples.py --require-current-probe 2>&1)"; ex_rc=$?
  ex_line="$(printf '%s\n' "$ex_out" | grep -E '^REPLAY-EXAMPLES' | tail -1)"
  if [ "$ex_rc" -eq 1 ]; then
    printf '%s\n' "$ex_out" | grep -E 'DIFFERS' >&2
    echo "$TAG: BREACHED (1) — a worked example shows a tree the parser no longer emits (above): re-take it from the probe" >&2
    ex_breach=1
  elif [ "$ex_rc" -ne 0 ]; then
    ex_line="worked examples NOT EVALUATED (replay rc $ex_rc)"
  fi
else
  ex_line="worked examples NOT EVALUATED (no rust/target/release/parseability_probe)"
fi
# the verdict: each failing tier names its own cause (the examples tier printed its own line above)
if [ "$worst" -eq 0 ] && [ "$ex_breach" -eq 0 ]; then
  echo "$TAG: OK — all $n per-parser books carry their Grammar Reference block, empty in the page and rendered by the book from the grammar; $ex_line"
  exit 0
fi
if [ "$worst" -eq 1 ]; then
  echo "$TAG: BREACHED (1) — a book's Grammar Reference block is not as the book builds it (above)" >&2
elif [ "$worst" -ge 2 ]; then
  echo "$TAG: FAILED (2 → 1) — a book has no Grammar Reference page or block (above)" >&2
fi
exit 1
