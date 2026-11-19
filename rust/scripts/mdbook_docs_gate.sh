#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
ROOT_DIR="$(cd "${RUST_DIR}/.." && pwd)"
REPORT_DIR="${PGEN_MDBOOK_DOCS_GATE_REPORT_DIR:-${RUST_DIR}/target/mdbook_docs_gate}"
SUMMARY_TXT="${REPORT_DIR}/summary.txt"
BUILD_LOG="${REPORT_DIR}/mdbook_build.log"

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
echo "PGEN mdBook Docs Gate" >>"${SUMMARY_TXT}"
echo "report_dir: ${REPORT_DIR}" >>"${SUMMARY_TXT}"
echo "book_root: ${ROOT_DIR}/docs/book" >>"${SUMMARY_TXT}"
echo >>"${SUMMARY_TXT}"

require_tool mdbook

for repo_file in \
  "${ROOT_DIR}/docs/book/book.toml" \
  "${ROOT_DIR}/docs/book/src/SUMMARY.md" \
  "${ROOT_DIR}/README.md" \
  "${ROOT_DIR}/PGEN_USER_GUIDE.md"; do
  [[ -f "${repo_file}" ]] || fail "required docs surface missing: ${repo_file}"
done

# REPO-HYGIENE.3 item 9: a `<!-- BEGIN DERIVED` block is rendered when its book is built (the preprocessor every book.toml
# registers); the tracked page holds its two marker lines only. Before any book is built: the preprocessor's own
# self-test, then every registered block is empty in its tracked page, every book registers the preprocessor, and every
# block renders here (a block whose writer needs this host's local outputs is reported where it cannot, never hidden).
echo "==> derived_blocks" | tee -a "${SUMMARY_TXT}"
if python3 -I "${ROOT_DIR}/scripts/mdbook_derived_blocks.py" --self-test >>"${SUMMARY_TXT}" 2>&1 \
   && python3 -I "${ROOT_DIR}/scripts/mdbook_derived_blocks.py" check --render >>"${SUMMARY_TXT}" 2>&1; then
  echo "pass: derived_blocks ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-200))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: derived_blocks — a derived block is not as the books build it (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

echo "==> mdbook_build" | tee -a "${SUMMARY_TXT}"
if (
  cd "${ROOT_DIR}"
  mdbook build docs/book
) >"${BUILD_LOG}" 2>&1; then
  echo "pass: mdbook_build (${BUILD_LOG})" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: mdbook_build (${BUILD_LOG})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 120 "${BUILD_LOG}" >&2 || true
  exit 1
fi

# LIVE-DOC-CONTAINMENT.14 (the arm SV-CORPUS-GRAD.13c.2v.57 gave the svpp book's gate): a code span that cannot hold its
# content (a backtick inside a span of one backtick, a bare directive backtick in prose) leaves a delimiter without a
# partner, and the page prints it. The rendered page is the oracle. docs/book/book.toml sets build-dir = "../book-html".
HTML_ROOT="${ROOT_DIR}/docs/book-html"
echo "==> rendered_code_spans" | tee -a "${SUMMARY_TXT}"
if python3 "${ROOT_DIR}/scripts/book_stray_backticks.py" --book "${HTML_ROOT}" >>"${SUMMARY_TXT}" 2>&1; then
  echo "pass: rendered_code_spans ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-200))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: rendered_code_spans — a page prints a backtick outside code: a code span could not hold its content (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

echo >>"${SUMMARY_TXT}"
echo "✅ mdBook docs gate passed." | tee -a "${SUMMARY_TXT}"
