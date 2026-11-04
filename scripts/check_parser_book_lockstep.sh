#!/usr/bin/env bash
# PARSER-BOOK-LOCKSTEP — every per-parser book carries a Grammar Reference that describes its grammar AS IT IS: the
# grammar bytes the chapter names equal the file's (tier 1, no binary), and a fresh derivation from the raw AST equals
# what is published (tier 2, when rust/target/debug/ast_pipeline exists). The producer is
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
# Exit: 0 = every book current; 1 = a book stale / different / missing its page; 2 = the instrument cannot evaluate.
set -uo pipefail
cd "$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)" || exit 2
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
if [ "$worst" -eq 0 ]; then
  echo "$TAG: OK — all $n per-parser books carry a Grammar Reference describing their grammar's current bytes"
elif [ "$worst" -eq 1 ]; then
  echo "$TAG: BREACHED (1) — a book does not describe its grammar (above); re-derive with: bash $R FAMILY --write" >&2
else
  echo "$TAG: FAILED (2 → 1) — a book has no Grammar Reference page or block (above)" >&2
  worst=1
fi
exit "$worst"
