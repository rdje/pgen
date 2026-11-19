#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
ROOT_DIR="$(cd "${RUST_DIR}/.." && pwd)"
REPORT_DIR="${PGEN_SEMANTIC_ANNOTATION_PARSER_BOOK_GATE_REPORT_DIR:-${RUST_DIR}/target/semantic_annotation_parser_book_gate}"
SUMMARY_TXT="${REPORT_DIR}/summary.txt"
BUILD_LOG="${REPORT_DIR}/mdbook_build.log"
BOOK_ROOT="${ROOT_DIR}/docs/semantic_annotation_parser_book"

mkdir -p "${REPORT_DIR}"

fail() {
  echo "error: $*" >&2
  exit 1
}

require_tool() {
  local tool="$1"
  command -v "$tool" >/dev/null 2>&1 || fail "required tool not found on PATH: $tool"
}

: >"${SUMMARY_TXT}"
echo "PGEN Semantic-Annotation Parser Book Gate" >>"${SUMMARY_TXT}"
echo "report_dir: ${REPORT_DIR}" >>"${SUMMARY_TXT}"
echo "book_root: ${BOOK_ROOT}" >>"${SUMMARY_TXT}"
echo >>"${SUMMARY_TXT}"

require_tool mdbook

for repo_file in \
  "${BOOK_ROOT}/book.toml" \
  "${BOOK_ROOT}/src/SUMMARY.md" \
  "${BOOK_ROOT}/src/welcome.md" \
  "${BOOK_ROOT}/src/build-recipe.md" \
  "${BOOK_ROOT}/src/grammar-and-scope.md" \
  "${BOOK_ROOT}/src/values-and-references.md" \
  "${BOOK_ROOT}/src/steering-directives.md" \
  "${BOOK_ROOT}/src/semantic-store.md" \
  "${BOOK_ROOT}/src/ast-envelope.md" \
  "${BOOK_ROOT}/src/backends.md" \
  "${BOOK_ROOT}/src/public-api.md" \
  "${BOOK_ROOT}/src/schema-and-versioning.md" \
  "${BOOK_ROOT}/src/grammar-reference.md" \
  "${BOOK_ROOT}/src/glossary.md"; do
  [[ -f "${repo_file}" ]] || fail "required semantic_annotation parser book surface missing: ${repo_file}"
done

# PARSER-BOOK-LOCKSTEP.2 (2026-11-04, the director: every parser book in lockstep with its EBNF): the Grammar
# Reference chapter is a DERIVATION of grammars/semantic_annotation.ebnf, rendered when the book is built
# (REPO-HYGIENE.3 item 9): the check holds the block empty in the page, the book running the preprocessor, and the
# render where the debug ast_pipeline exists.
echo "==> grammar_reference_lockstep" | tee -a "${SUMMARY_TXT}"
if bash "${ROOT_DIR}/scripts/report_grammar_reference.sh" semantic_annotation --check 2>>"${SUMMARY_TXT}"; then
  echo "pass: grammar_reference_lockstep ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-160))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: grammar_reference_lockstep — the Grammar Reference block of grammars/semantic_annotation.ebnf is not as the book builds it (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

echo "==> mdbook_build" | tee -a "${SUMMARY_TXT}"
if (
  cd "${ROOT_DIR}"
  mdbook build docs/semantic_annotation_parser_book
) >"${BUILD_LOG}" 2>&1; then
  echo "pass: mdbook_build (${BUILD_LOG})" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: mdbook_build (${BUILD_LOG})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 120 "${BUILD_LOG}" >&2 || true
  exit 1
fi

# The rendered HTML at docs/semantic_annotation_parser_book-html/ is a build output and is not in Git (generated artifacts stay out
# of Git, REPO-HYGIENE.3). Verify the canonical landing pages are present after the build above.
HTML_ROOT="${ROOT_DIR}/docs/semantic_annotation_parser_book-html"
echo "==> html_output_check" | tee -a "${SUMMARY_TXT}"
for landing in \
  "${HTML_ROOT}/index.html" \
  "${HTML_ROOT}/welcome.html" \
  "${HTML_ROOT}/steering-directives.html"; do
  if [[ ! -f "${landing}" ]]; then
    echo "fail: html_output_check (missing ${landing})" | tee -a "${SUMMARY_TXT}" >&2
    exit 1
  fi
done
echo "pass: html_output_check (HTML output present at ${HTML_ROOT})" | tee -a "${SUMMARY_TXT}"

echo >>"${SUMMARY_TXT}"
echo "✅ semantic_annotation parser book gate passed." | tee -a "${SUMMARY_TXT}"
