//! `SVPP-EXPANSION.9.3` — the expander over the `systemverilog_preprocessor` grammar's AST: ONE
//! reader of the directives (the generated svpp parser, by the profile's edition) in front of the
//! macro ENGINE the stage already has (`super::preprocessor`: the macro table, the expansion, the
//! events, the source map, the refusals). Selected by `SvPreprocessorConfig::expander`
//! (`Expander::Tree`; the stage option `expander=tree`, the typed API's `PreprocessContext::engine`,
//! the probe's `--expander tree`); the stage's line loop stays the default until `.9.3`(d)'s
//! acceptance harness is green.
//!
//! Sub-slice (a), 2026-10-21 — what this module reads: `define`, `undef`, `non_directive_line`,
//! `blank_line`, and the passthrough directives (`timescale`, `default_nettype`, `celldefine`,
//! `endcelldefine`, `resetall`, `undefineall`, `unconnected_drive`, `nounconnected_drive`, a
//! `pragma` that opens no protected envelope). Sub-slice (b) — `conditional` ([`conditions`]: the
//! groups, the three condition shapes, a `malformed_directive` inside a group, liveness on every
//! event). Sub-slice (c) — `include` (the provider, the stage's resolver, the file entered at
//! `depth + 1` by the configured reader) and `line` (the override every expansion site reads).
//! Sub-slice (d) part 1 — keyword regions (the stage's pass renders them after the walk),
//! protected envelopes (walk state), every pragma, and the stage's clause on a top-level line the
//! grammar rejects. No item kind is refused by name any more.
//!
//! How the items are read, and why (measured 2026-10-21, `SVPP-EXPANSION.9.3`(a)):
//! - A rule with a return annotation yields a node whose content is the SHAPED value and whose
//!   children are gone, so the root's `items` carry no spans. The items are therefore parsed one at
//!   a time by driving the generated `parse_pp_item` directly: each node returned carries its own
//!   `span`, and the item's bytes are `content[span]` — the exact text the stage's loop would have
//!   seen as its raw line(s), terminator included.
//! - The shaped `body` is read for the WORDS the engine needs (the macro name, the fragment
//!   kinds); the TEXT the engine consumes is taken from the span, because the shaped value drops
//!   its terminators and the trivia on bodiless fragments ([`fragments`] renders what the carrier
//!   holds and the measurement harness counts where that falls short of the bytes).
//!
//! ⛔ A reading that differs from the stage's is a MEASURED divergence to adjudicate against the
//! clause (the `.5`(w) – (ac) leaves), never a tweak to make the two agree by construction.

use super::preprocessor::{PreprocessorState, Refusal, RefusalKind};
use anyhow::Result;
use std::path::Path;

pub mod fragments;

#[cfg(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
mod conditions;
#[cfg(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
mod tree;

#[cfg(all(test, feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
mod harness;
#[cfg(all(test, feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
mod refusal_citations;

/// A refusal at a site of THIS reader — typed at the site, as `.9.2` placed every one.
pub(super) fn refusal(
    kind: RefusalKind,
    file: Option<&Path>,
    line: Option<usize>,
    message: String,
) -> anyhow::Error {
    anyhow::Error::new(Refusal::new(kind, file, line, message))
}

/// The seam the stage calls (`preprocess_file_internal`, `Expander::Tree`): expand `content` —
/// the file's decoded bytes, or an EXPANSION re-entered with `line_base = Some(use_line)` — into
/// `state`, exactly as the stage's `preprocess_text_internal` would.
pub(super) fn expand_text(
    content: &str,
    file_path: &Path,
    state: &mut PreprocessorState,
    depth: usize,
    line_base: Option<usize>,
) -> Result<()> {
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
    {
        tree::expand_text(content, file_path, state, depth, line_base)
    }
    #[cfg(not(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser)))]
    {
        let _ = (content, depth, line_base, &state.config);
        Err(refusal(
            RefusalKind::InvalidContext,
            Some(file_path),
            None,
            "expander=tree reads the systemverilog_preprocessor grammar's AST, and this binary was \
             built without that parser (feature `generated_parsers` with the generated artifact \
             present); expander=stage is the line-oriented reader this binary carries"
                .to_string(),
        ))
    }
}

/// A 1800-2023 condition (§22.6's `ifdef_macro_expression`) as the older reader takes it from the parser: its value, its
/// text, and what follows it on the line.
pub(super) struct ConditionRead<'a> {
    pub(super) value: bool,
    pub(super) written: &'a str,
    pub(super) remainder: &'a str,
}

/// `SV-CORPUS-GRAD.13c.2v.72` (ledger `SVPP-0073`): the argument of `` `ifdef ``, `` `ifndef `` or `` `elsif `` as the parser's
/// rule `if_condition` reads it, for the older reader, which has no grammar of conditions. `None`: a name or a macro
/// usage, which that reader reads itself. A text the rule does not read is refused with the clause the grammar names.
/// Through service 1.1.12 the older reader took such a text for the name of a macro that is not defined. `site` is where
/// an expansion on the line says it is. A binary without the preprocessor's parser reads names alone, as before.
pub(super) fn condition_on_a_line<'a>(
    directive: &str,
    rest: &'a str,
    state: &mut PreprocessorState,
    file_path: &Path,
    line_no: usize,
    site: (&Path, usize),
) -> Result<Option<ConditionRead<'a>>> {
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser))]
    {
        conditions::condition_on_a_line(directive, rest, state, file_path, line_no, site)
    }
    #[cfg(not(all(feature = "generated_parsers", has_generated_systemverilog_preprocessor_parser)))]
    {
        let _ = (directive, rest, state, file_path, line_no, site);
        Ok(None)
    }
}
