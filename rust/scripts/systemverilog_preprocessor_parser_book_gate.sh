#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
ROOT_DIR="$(cd "${RUST_DIR}/.." && pwd)"
REPORT_DIR="${PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_BOOK_GATE_REPORT_DIR:-${RUST_DIR}/target/systemverilog_preprocessor_parser_book_gate}"
SUMMARY_TXT="${REPORT_DIR}/summary.txt"
BUILD_LOG="${REPORT_DIR}/mdbook_build.log"
BOOK_ROOT="${ROOT_DIR}/docs/systemverilog_preprocessor_parser_book"

mkdir -p "${REPORT_DIR}"

fail() { echo "error: $*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool not found on PATH: $1"; }

: >"${SUMMARY_TXT}"
echo "PGEN systemverilog_preprocessor Parser Book Gate" >>"${SUMMARY_TXT}"
echo "report_dir: ${REPORT_DIR}" >>"${SUMMARY_TXT}"
echo "book_root: ${BOOK_ROOT}" >>"${SUMMARY_TXT}"
echo >>"${SUMMARY_TXT}"

require_tool mdbook

for repo_file in \
  "${BOOK_ROOT}/book.toml" \
  "${BOOK_ROOT}/src/SUMMARY.md" \
  "${BOOK_ROOT}/src/welcome.md" \
  "${BOOK_ROOT}/src/quickstart.md" \
  "${BOOK_ROOT}/src/build-recipe.md" \
  "${BOOK_ROOT}/src/public-api.md" \
  "${BOOK_ROOT}/src/ast-envelope.md" \
  "${BOOK_ROOT}/src/json-carrier.md" \
  "${BOOK_ROOT}/src/walking-the-ast.md" \
  "${BOOK_ROOT}/src/rules-top-level.md" \
  "${BOOK_ROOT}/src/grammar-reference.md" \
  "${BOOK_ROOT}/src/examples-single-define.md" \
  "${BOOK_ROOT}/src/examples-conditional.md" \
  "${BOOK_ROOT}/src/schema-versioning.md" \
  "${BOOK_ROOT}/src/glossary.md" \
  "${BOOK_ROOT}/src/changelog-index.md"; do
  [[ -f "${repo_file}" ]] || fail "required systemverilog_preprocessor parser book surface missing: ${repo_file}"
done

# PARSER-BOOK-LOCKSTEP.1 (2026-11-04, the director: the book in lockstep with the parser's EBNF, every capability
# documented): the Grammar Reference chapter is a DERIVATION of grammars/systemverilog_preprocessor.ebnf, rendered
# when the book is built (REPO-HYGIENE.3 item 9): the check holds the block empty in the page, the book running the
# preprocessor, and the render where the debug ast_pipeline exists.
echo "==> grammar_reference_lockstep" | tee -a "${SUMMARY_TXT}"
if bash "${ROOT_DIR}/scripts/report_grammar_reference.sh" systemverilog_preprocessor --check 2>>"${SUMMARY_TXT}"; then
  echo "pass: grammar_reference_lockstep ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-160))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: grammar_reference_lockstep — the Grammar Reference block of grammars/systemverilog_preprocessor.ebnf is not as the book builds it (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

echo "==> mdbook_build" | tee -a "${SUMMARY_TXT}"
if (cd "${ROOT_DIR}" && mdbook build docs/systemverilog_preprocessor_parser_book) >"${BUILD_LOG}" 2>&1; then
  echo "pass: mdbook_build (${BUILD_LOG})" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: mdbook_build (${BUILD_LOG})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 120 "${BUILD_LOG}" >&2 || true
  exit 1
fi

HTML_ROOT="${ROOT_DIR}/docs/systemverilog_preprocessor_parser_book-html"
echo "==> html_output_check" | tee -a "${SUMMARY_TXT}"
for landing in "${HTML_ROOT}/index.html" "${HTML_ROOT}/welcome.html" "${HTML_ROOT}/ast-envelope.html"; do
  if [[ ! -f "${landing}" ]]; then
    echo "fail: html_output_check (missing ${landing})" | tee -a "${SUMMARY_TXT}" >&2
    exit 1
  fi
done
echo "pass: html_output_check (HTML output present at ${HTML_ROOT})" | tee -a "${SUMMARY_TXT}"

# SV-CORPUS-GRAD.13c.2v.57: a code span that cannot hold its content (a backtick inside a span of one backtick, the paste
# token inside a span of two) leaves a delimiter without a partner, and the page prints it. The rendered page is the oracle.
echo "==> rendered_code_spans" | tee -a "${SUMMARY_TXT}"
if python3 "${ROOT_DIR}/scripts/book_stray_backticks.py" --book "${HTML_ROOT}" >>"${SUMMARY_TXT}" 2>&1; then
  echo "pass: rendered_code_spans ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-200))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: rendered_code_spans — a page prints a backtick outside code: a code span could not hold its content (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

echo >>"${SUMMARY_TXT}"
echo "✅ systemverilog_preprocessor parser book gate passed." | tee -a "${SUMMARY_TXT}"
