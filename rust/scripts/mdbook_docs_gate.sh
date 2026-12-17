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

# REGEX-PCRE2-FIDELITY ROUTED-IN-7 (ledger REGEX-0168): the Rust that a book shows is a region of a source that a test target compiles
# and runs. A Rust block typed by hand, a marker without its region and a region that stands on no page each fail.
echo "==> book_snippets" | tee -a "${SUMMARY_TXT}"
if python3 -I "${ROOT_DIR}/scripts/book_snippets.py" --self-test >>"${SUMMARY_TXT}" 2>&1 \
   && python3 -I "${ROOT_DIR}/scripts/book_snippets.py" check >>"${SUMMARY_TXT}" 2>&1; then
  echo "pass: book_snippets ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-200))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: book_snippets — a book shows Rust that no test runs (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

# BOOK-PARAGRAPH-SHAPE.3: the preprocessor that gives a link out of a book its address on the site or in the repository: its own
# self-test (a dead link must stop a build), then every book registers it and no link of any chapter leads nowhere.
echo "==> out_links" | tee -a "${SUMMARY_TXT}"
if python3 -I "${ROOT_DIR}/scripts/mdbook_out_links.py" --self-test >>"${SUMMARY_TXT}" 2>&1 \
   && python3 -I "${ROOT_DIR}/scripts/mdbook_out_links.py" check >>"${SUMMARY_TXT}" 2>&1; then
  echo "pass: out_links ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-200))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: out_links — a link of a book leads nowhere (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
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
# BOOK-PARAGRAPH-SHAPE.3: every book is built by now (the parser books' gates are this target's prerequisites), so each link of each
# built page can be asked for its page and its anchor, across the books too. The render is the oracle: an anchor exists nowhere else.
echo "==> rendered_links" | tee -a "${SUMMARY_TXT}"
if python3 -I "${ROOT_DIR}/scripts/mdbook_out_links.py" rendered >>"${SUMMARY_TXT}" 2>&1; then
  echo "pass: rendered_links ($(tail -n 1 "${SUMMARY_TXT}" | cut -c1-200))" | tee -a "${SUMMARY_TXT}"
else
  echo "fail: rendered_links — a link of a built page leads to no page or to no anchor (see ${SUMMARY_TXT})" | tee -a "${SUMMARY_TXT}" >&2
  tail -n 20 "${SUMMARY_TXT}" >&2 || true
  exit 1
fi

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
