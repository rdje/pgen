"""Arm 12b's perturbation: a baseline registered plain `adopted` whose own identity block says `unconfirmed`.

The arm's property: calling an unconfirmed baseline plain `adopted` would restore slice 1's false claim, so the register and
the artifact are held to agree, and the verifier must go RED with "ARE UNCONFIRMED".

⛔ Rewritten 2026-11-19 (REPO-HYGIENE.3). The first form flipped the union contract's REGISTER row to `adopted`, which
worked only while that contract was unconfirmed. PGEN-SV-CORPUS-GRAD-0269 (2026-08-21) confirmed it and its row became
`adopted`, so the flip changed nothing, the verifier rightly passed, and the arm read RED for three months with nothing
running the probe. This form builds its own case: it rewrites the ARTIFACT's block to `unconfirmed` (with the reason and
the owning leaf the schema requires, so the block is well-formed and the refusal is the one under test) and leaves the
row `adopted`. The caller backs the artifact up first and restores it after.

It lives in its own file rather than in a heredoc inside probe.sh: an inner `<<'PY'` heredoc inside a generator that itself
uses `<<'PY'` silently terminates the outer one (that once ran `cp -f "" ""` against the tracked register).
"""
import json
import sys

path = sys.argv[1]
with open(path, encoding="utf-8") as fh:
    doc = json.load(fh)
ident = doc.get("identity")
if not isinstance(ident, dict):
    raise SystemExit("unconfirm_adopted_block.py: %s carries no identity block to perturb" % path)
ident["expectations"] = "unconfirmed"
ident.pop("confirmed_by", None)
ident["unconfirmed_reason"] = "probe arm 12b: an adopted row whose artifact says its numbers are unconfirmed"
ident["owner_leaf"] = "SV-CORPUS-GRAD.13c.2x"
with open(path, "w", encoding="utf-8") as fh:
    json.dump(doc, fh, indent=2, ensure_ascii=False)
    fh.write("\n")
