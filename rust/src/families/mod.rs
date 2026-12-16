//! `ENGINE-UNIVERSAL-SERVICES.112` slice 2 — the per-family HOOK modules.
//!
//! The engine serves every generated parser through ONE template (`parser_registry`), and the
//! template never names a language. What is genuinely a fact about one family — the SystemVerilog
//! standard-library bundle a parse is preloaded with, the regex parser's nesting ceiling and its
//! PCRE2 compile contract — lives here, one module per family, each naming ONLY its own family
//! (the `ENGINE-NEUTRALITY` register classes every file under this directory `per-family`), and is
//! reached by the template through [`FamilyHooks`] keyed on the artifact's own `GRAMMAR_NAME`.
//!
//! A family with no module gets [`FamilyHooks::NONE`]: no pre-check, no dedicated stack, no
//! pre-parse, no post-parse — which is exactly what every family other than the two above had in
//! the hand-copied helpers this template replaced.
//!
//! `ENGINE-UNIVERSAL-SERVICES.113`: a family module is a COMPONENT — `families/<name>.rs` or a
//! directory `families/<name>/` with its own submodules (the SystemVerilog preprocessor and its
//! keyword tables live in the latter) — discovered by `build.rs`, compiled unconditionally, and
//! listed in the derived [`components`] table. A family with a preprocessor declares it as
//! [`FamilyHooks::preprocessing`], the engine's neutral stage.

/// What a family hook may touch on a parser before the parse begins — the surface every
/// generated parser exposes, behind a trait so a hook needs neither the parser's type nor a
/// downcast (a parser borrows its input and its arena, so it can never be type-erased as `Any`).
pub trait ParseTarget {
    fn semantic_runtime_state_mut(&mut self) -> &mut crate::ast_pipeline::SemanticRuntimeState;
}

/// One family's downstream contract identity (defined by the embedding API, which derives it from here).
pub use crate::embedding_api::FamilyContract;

/// The hook points a family may fill. Every field defaults to a no-op; the template calls them in
/// this order around a parse: `pre_check(sample)` → (`stack_need(sample)` decides where the
/// parse runs) → `pre_parse(&mut parser, resolved_profile)` → the parse →
/// `post_parse(sample, resolved_profile)`.
#[derive(Clone, Copy)]
pub struct FamilyHooks {
    /// Refuse an input BEFORE any parser is built (the regex nesting ceiling): `Err(message)` is
    /// the parse's error, positioned by the family's own text.
    pub pre_check: fn(&str) -> Result<(), String>,
    /// The stack this input's parse needs: it runs on the caller's thread when that much is left there, on a
    /// thread of its own otherwise ([`StackNeed`]).
    pub stack_need: fn(&str) -> StackNeed,
    /// Touch the parser before the parse begins (the SV stdlib preload), through [`ParseTarget`];
    /// the template calls a family's hook only on that family's own rows.
    pub pre_parse: fn(&mut dyn ParseTarget, Option<&str>) -> Result<(), String>,
    /// Judge the input after a SUCCESSFUL parse (the PCRE2 compile contract): `Err(message)` turns
    /// the accepted parse into a failure with the family's own message. It receives the profile the
    /// parse ran under, resolved as for `pre_parse`: a family whose profiles read one text in two
    /// ways judges it as the grammar read it.
    pub post_parse: fn(&str, Option<&str>) -> Result<(), String>,
    /// The family's published downstream contract identity, when it ships one.
    pub contract: fn() -> Option<FamilyContract>,
    /// `.113`: the family's preprocessing stage, when it has one — reached by the operator CLIs
    /// through [`crate::preprocessing_stage::stage_for`], never by name.
    pub preprocessing: Option<&'static crate::preprocessing_stage::PreprocessingStage>,
}

/// Where a parse may run, the reading of its tree included (`ENGINE-UNIVERSAL-SERVICES.152`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackNeed {
    /// The bytes the work may use at most on the caller's thread. `None`: it always takes a thread of its own.
    pub on_the_caller: Option<usize>,
    /// The stack of that thread, where the caller's does not suffice.
    pub reservation: usize,
}

fn no_pre_check(_: &str) -> Result<(), String> {
    Ok(())
}
/// The NEUTRAL default: every parse runs on a dedicated thread whose stack is the host-derived
/// reservation (`dedicated_parse_stack`) — the Stack-Robustness Contract the embedding API
/// publishes, now for every registry caller; a family whose inputs are small and many may name a
/// need instead, and stays on the caller's thread where that is left (regex).
fn host_dedicated(_: &str) -> StackNeed {
    StackNeed { on_the_caller: None, reservation: crate::dedicated_parse_stack::dedicated_parse_stack_bytes() }
}
fn no_contract() -> Option<FamilyContract> {
    None
}
fn no_pre_parse(_: &mut dyn ParseTarget, _: Option<&str>) -> Result<(), String> {
    Ok(())
}
fn no_post_parse(_: &str, _: Option<&str>) -> Result<(), String> {
    Ok(())
}

impl FamilyHooks {
    /// The hooks of a family that declares none.
    pub const NONE: FamilyHooks = FamilyHooks {
        pre_check: no_pre_check,
        stack_need: host_dedicated,
        pre_parse: no_pre_parse,
        post_parse: no_post_parse,
        contract: no_contract,
        preprocessing: None,
    };
}

/// The component of a family, by name (`None` when the family ships no module).
pub fn component(family: &str) -> Option<&'static FamilyHooks> {
    components().iter().find(|(name, _)| *name == family).map(|(_, hooks)| *hooks)
}

/// A family contract document's Contract Identity block, for the tests that hold a family's published
/// constants equal to it: `(contract version, parser release, AST-dump schema)`. Each value is the first
/// backticked token on the line after `- Contract version:`, `- Parser release version:` and the line that
/// ends `AST-dump schema version:`.
#[cfg(test)]
pub(crate) fn contract_identity_of(document: &str) -> (String, String, u32) {
    fn backticked(line: &str) -> Option<String> {
        let start = line.find('`')? + 1;
        let end = start + line[start..].find('`')?;
        Some(line[start..end].trim().to_string())
    }
    let (mut contract, mut release, mut schema) = (None, None, None);
    let mut lines = document.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        let slot = if line == "- Contract version:" {
            &mut contract
        } else if line == "- Parser release version:" {
            &mut release
        } else if line.starts_with("- ") && line.ends_with("AST-dump schema version:") {
            &mut schema
        } else {
            continue;
        };
        if slot.is_none() {
            *slot = lines.next().and_then(backticked);
        }
    }
    (
        contract.expect("the document declares `- Contract version:` and a backticked value on the next line"),
        release.expect("the document declares `- Parser release version:` and a backticked value on the next line"),
        schema
            .expect("the document declares a line ending `AST-dump schema version:` and a backticked value on the next line")
            .parse()
            .expect("the AST-dump schema version is an integer"),
    )
}

// The family modules and the `components()` table, DERIVED by build.rs from `src/families`
// (unconditional: a component is a source-tree fact). The registry's build-derived row table
// (`$OUT_DIR/generated_parser_table.rs`) names a module's `HOOKS` only for the families that have
// one; every other row carries `FamilyHooks::NONE`.
include!(concat!(env!("OUT_DIR"), "/family_hook_modules.rs"));
