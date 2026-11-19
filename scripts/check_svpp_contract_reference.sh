#!/usr/bin/env bash
# scripts/check_svpp_contract_reference.sh — doctrine SVPP-CONTRACT-REFERENCE (SV-CORPUS-GRAD.13c.2v.31, 2026-11-11).
#
# The svpp parser contract and the svpp book say what the grammar in the tree says. The checks, their founding measurement
# and the verbs (`block`, which the books' preprocessor runs; `restamp`, which records a reading of the prose) are in the
# header of scripts/svpp_contract_reference.py.
# The instrument's own self-test runs first: a checker that cannot fail proves nothing (SV-CEREMONY-INSTRUMENTS).
#
# Exit: 0 = the self-test passed and every check holds; 1 = a check failed; 2 = an input could not be read.
set -uo pipefail
cd "$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PYBIN="${PYTHON:-python3}"
"$PYBIN" scripts/svpp_contract_reference.py --self-test || exit 1
"$PYBIN" scripts/svpp_contract_reference.py --check
