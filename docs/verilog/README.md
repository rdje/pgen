# Verilog LRM Workspace

This folder stores versioned conversion artifacts for Verilog LRM processing.

Source PDF:
- `/Users/richarddje/Documents/github/Verilog-LRM-IEEE-1364-2005.pdf`

## Directory layout
- `2005/txt/`: section-based plain-text slices extracted from the IEEE 1364-2005 PDF
- `2005/md/`: section-based markdown derived from `2005/txt/`
- `../../grammars/verilog_2005_lrm_extracted.ebnf`: the extracted Verilog 2005 grammar, promoted once from the clean extract and maintained by hand since (it adds a file-level entry rule; 6 of its lines differ from a fresh extract)

### What is in Git, and what is a local output (since 2026-11-19)

In Git: the section text under `2005/txt/` and `2005/md/` (an input: it was converted from the IEEE document, which is
not in Git) and this page. **Not in Git: the grammar extracts.** Tracked tools derive them from the tracked section text,
so they are generated artifacts and are written again on demand (ignored by this directory's `.gitignore`):

```bash
python3 tools/extract_grammar.py     --md-dir docs/verilog/2005/md --output docs/verilog/2005/grammar_catalog.txt
python3 tools/extract_grammar_v2.py  --catalog docs/verilog/2005/grammar_catalog.txt \
    --output-ebnf docs/verilog/2005/grammar_normalized.ebnf --output-json docs/verilog/2005/grammar_report.json
python3 tools/create_clean_grammar.py --input-ebnf docs/verilog/2005/grammar_normalized.ebnf \
    --output-ebnf docs/verilog/2005/grammar_clean.ebnf
```

- `2005/grammar_catalog.txt`: raw extracted grammar catalog (943 rules)
- `2005/grammar_normalized.ebnf`: normalized grammar (508 rules)
- `2005/grammar_clean.ebnf`: cleaned full extracted EBNF
- `2005/grammar_report.json`: extraction report (counts, diagnostics)

Checked on 2026-11-19: the normalized grammar, the clean grammar and the report these commands write are byte-equal to
the copies Git held until that day, and the catalog is equal apart from trailing spaces on three lines. Both tools now
write the `@entry: true` line every PGEN grammar opens with; it had been added by hand to the two tracked copies.

Until 2026-11-19 Git also held top-level copies of the four extracts, and two sections and a manifest left under
top-level `md/` and `txt/` by the first conversion run, which had not split the document (its "section 2" was 1.2 MB).
The versioned text under `2005/` replaced them long ago.

## Current promotion note
- The extracted IEEE 1364-2005 grammar snapshot is now tracked in `grammars/verilog_2005_lrm_extracted.ebnf`.
- The current extracted surface is now materially stronger:
  - `rules_extracted=943`
  - `rule_count=508`
  - `0` remaining `(From A.x.y)` placeholders in the normalized/clean grammar outputs
  - both `2005/grammar_normalized.ebnf` and `2005/grammar_clean.ebnf` pass the normal `EBNF -> JSON` frontend path unchanged (they open with `@entry: true`, which the two tools write)
- An active `grammars/verilog.ebnf` has still not been promoted yet because the remaining blocker has shifted from syntax-annex placeholders to unresolved bare terminals/lexical shorthand in the extracted LRM surface. Current frontend-derived unresolved-reference count is `339`, led by Verilog keywords like `module`, `endmodule`, `input`, `output`, `reg`, `signed`, `config`, and lexical-class fragments like `a`, `zA`, `Z0`, and `_`.

## Quick start
```bash
python3 tools/ieee_lrm_converter.py \
  --pdf /Users/richarddje/Documents/github/Verilog-LRM-IEEE-1364-2005.pdf \
  --out-root docs/verilog/2005 \
  --document "Verilog Hardware Description Language Reference Manual" \
  --standard "IEEE 1364-2005" \
  --domain "Verilog" \
  --clause-depth 1 \
  --toc-max-level 6 \
  --include-annex \
  --extract-grammar
```

Tip:
- Increase `--clause-depth` for subsection-level markdown granularity.
