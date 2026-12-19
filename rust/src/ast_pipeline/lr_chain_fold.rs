//! The left-recursion chain FOLD — the engine's single implementation of
//! "an LR-eliminated rule returns the AST its author declared"
//! (`ENGINE-UNIVERSAL-SERVICES.8`).
//!
//! # Why this module exists
//!
//! PGEN eliminates left recursion for the grammar author (`README.md`'s
//! *EBNF-backed* + *annotation-shaped* doctrines: *"every generated parser
//! returns an AST; return annotations shape that AST"*). The elimination
//! rewrites
//!
//! ```text
//! accessor_base := property_access_expression | array_access_expression | primary
//! property_access_expression := accessor_base "." identifier
//!         -> {type: "property_access", base: $1, property: $3}
//! ```
//!
//! into `accessor_base := accessor_base_lr_base accessor_base_lr_suffix*`, and
//! `rewrite_lr_chain_annotations` (`super::mod`) replaces the rule's declared
//! annotation with a synthetic chain carrying three things: the *seed* value,
//! the per-iteration *suffix* values, and the per-alternative *templates* the
//! author declared.
//!
//! Folding those three back into the author's shape is what this module does.
//! Before `ENGINE-UNIVERSAL-SERVICES.8` **nothing did it**, and the emitted AST
//! for `$1.a.b` was the eliminator's own internal record —
//! `{initial, suffixes, type: "_pgen_lr_chain", wrapper_specs}` — instead of the
//! declared left-nested `{type: "property_access", base: {…}, property: "b"}`.
//!
//! # Why it is ONE function
//!
//! The chain value is built by **three** independent emitters (the protocol
//! graph's [`AstReturnTransformer`](super::ast_return_transform), the fused
//! `cascade_*` graph's direct-value emitter, and the grammar-AST interpreter)
//! and the differential gates only ever prove those three agree *with each
//! other*. Two implementations agreeing is not evidence either one is right —
//! that is precisely how `.8` survived. So the fold is written once, here, and
//! all three call it: they cannot diverge on it by construction, and the thing
//! the gates then check is the property that actually matters (the AST equals
//! the declaration), not mutual agreement.
//!
//! # Shape contract
//!
//! * `initial` — the seed rule's shaped value (already the author's shape).
//! * `suffixes` — a [`PgenValue::Array`] of one object per iteration, each
//!   `{alt_index: Int, captures: Array, type: "_pgen_lr_chain_alt"}`, or
//!   [`PgenValue::Null`] when the quantifier matched zero times.
//! * `specs` — the per-alternative templates, `alt_index`-keyed. `$1` in a
//!   template is the running fold value (the left operand the standard's binary
//!   production names); `$K` for `K >= 2` is `captures[K - 2]`.
//!
//! Everything the fold can encounter is decided at GENERATION time by
//! [`validate_chain_templates`] — a template construct the fold cannot express
//! fails codegen loudly rather than silently emitting a wrong AST at runtime.

use std::sync::{Mutex, OnceLock};

use super::pgen_value::{PgenValue, insert_object_pair};
use super::unified_return_ast::{ChainLevel, ChainLevelEntry, ChainOperator, LrChainWrapperSpec, UnifiedReturnAST};
use super::NodeArena;

/// The `type:` discriminator the eliminator stamps on a chain record.
pub const CHAIN_TYPE_MARKER: &str = "_pgen_lr_chain";

/// The `type:` discriminator the eliminator stamps on one suffix iteration.
pub const CHAIN_ALT_TYPE_MARKER: &str = "_pgen_lr_chain_alt";

/// The prefix every engine-internal `type:` discriminator carries. No grammar
/// author may declare one; the annotation-conformance oracle
/// (`auto_return_annotation_shape_gate`) fails any emitted AST that contains a
/// value carrying it, which is the standing regression guard for this module.
pub const ENGINE_INTERNAL_TYPE_PREFIX: &str = "_pgen_";

/// Parse the codegen-embedded `wrapper_specs` JSON blob.
///
/// The generated parser calls this exactly once per LR-eliminated rule per
/// process (behind its own `OnceLock`), so the per-parse cost is one relaxed
/// atomic load.
pub fn parse_specs(specs_json: &str) -> Vec<LrChainWrapperSpec> {
    serde_json::from_str(specs_json).unwrap_or_else(|err| {
        panic!(
            "ENGINE-UNIVERSAL-SERVICES.8: codegen-embedded LR chain wrapper_specs failed to \
             deserialize ({err}) — the emitting and consuming sides are out of sync: {specs_json}"
        )
    })
}

/// Intern a spec table to `'static` (dedup + one-time leak, bounded by the
/// number of LR-eliminated rules in the grammars a process touches — measured
/// across the 11 shipped grammars: **2**).
///
/// The generated parser does not need this — its table is a `'static` `OnceLock`
/// already — but the grammar-AST interpreter holds its templates behind the
/// gen-AST's lifetime, and [`fold_lr_chain`] borrows template strings directly
/// into the produced [`PgenValue`]s so a fold costs **no** string allocation.
/// This mirrors the interpreter's existing `intern` discipline exactly.
///
/// ⚠️ Dedup is by VALUE over a small registry, deliberately: keying by a
/// serialized form would put a `serde_json::to_string` of the whole table on
/// **every fold**, and keying by the slice's address would be unsound — a freed
/// gen-AST's allocation can be reused by a different table at the same address.
/// The registry holds one entry per distinct table, so the scan is over a
/// single-digit list.
pub fn intern_specs(specs: &[LrChainWrapperSpec]) -> &'static [LrChainWrapperSpec] {
    static INTERN: OnceLock<Mutex<Vec<&'static [LrChainWrapperSpec]>>> = OnceLock::new();
    let registry = INTERN.get_or_init(|| Mutex::new(Vec::new()));
    let mut guard = registry.lock().expect("lr-chain spec intern mutex poisoned");
    if let Some(&existing) = guard.iter().find(|existing| ***existing == *specs) {
        return existing;
    }
    let leaked: &'static [LrChainWrapperSpec] = Box::leak(specs.to_vec().into_boxed_slice());
    guard.push(leaked);
    leaked
}

/// Fold an LR-eliminated rule's chain into the AST its grammar declared.
///
/// Returns `initial` unchanged when there are no suffix iterations — the
/// zero-iteration case is exactly "the seed alternative matched", whose value is
/// already the declared shape.
pub fn fold_lr_chain<'input>(
    arena: &'input NodeArena<'input>,
    initial: PgenValue<'input>,
    suffixes: PgenValue<'input>,
    specs: &'input [LrChainWrapperSpec],
) -> PgenValue<'input> {
    let iterations: &[PgenValue<'input>] = match suffixes {
        PgenValue::Array(items) => items,
        // `Null` is the zero-iteration quantifier result.
        PgenValue::Null => &[],
        other => {
            // Anything else means an emitter handed us something that is not a
            // suffix list — a codegen contract break, not a parse outcome.
            debug_assert!(
                false,
                "ENGINE-UNIVERSAL-SERVICES.8: LR chain `suffixes` must be an Array (or Null for \
                 zero iterations); got {other:?}. An emitter and this fold are out of sync."
            );
            return initial;
        }
    };

    // `ENGINE-UNIVERSAL-SERVICES.168`: steps with declared levels are grouped by them. One step groups the same either way.
    if iterations.len() > 1 && specs.iter().any(|spec| spec.operator.is_some()) {
        return fold_by_levels(arena, initial, iterations, specs);
    }

    let mut running = initial;
    for iteration in iterations {
        // ⛔ The two `else` arms below cannot happen: the suffix record is built
        // by `rewrite_lr_chain_annotations`' own synthetic annotation and its
        // `alt_index` is allocated from the same table that lands in `specs`.
        // They are `debug_assert!`ed rather than silently skipped because a
        // silent skip would DROP a continuation — producing a truncated AST,
        // which is the very defect class this module exists to close.
        let Some((alt_index, captures)) = read_iteration(iteration) else {
            debug_assert!(
                false,
                "ENGINE-UNIVERSAL-SERVICES.8: LR chain suffix is not the \
                 `{{alt_index, captures}}` record this fold consumes: {iteration:?}"
            );
            continue;
        };
        let Some(spec) = specs.iter().find(|spec| spec.alt_index == alt_index) else {
            debug_assert!(
                false,
                "ENGINE-UNIVERSAL-SERVICES.8: LR chain suffix names alt_index {alt_index}, which \
                 is absent from the {} wrapper template(s) codegen embedded.",
                specs.len()
            );
            continue;
        };
        running = substitute(arena, &spec.annotation_template, running, captures);
    }
    running
}

/// A step waiting for its right operand while the fold reads on.
struct PendingStep<'input> {
    spec: &'input LrChainWrapperSpec,
    captures: &'input [PgenValue<'input>],
    level: ChainLevel,
}

/// `ENGINE-UNIVERSAL-SERVICES.168`: the steps of a chain grouped by `@operator_levels`, in one pass with a stack of operands
/// and a stack of steps. A step binds before the next when its level is tighter, or equal and the level groups from the
/// left. A binary step's last capture is its right operand, the operand rule's value; a postfix step applies to the
/// operand before it at once. Each step builds its node with its own template, `$1` the left operand and its last capture
/// the grouped right one, so a grouped tree is made of the same nodes as the left fold makes.
fn fold_by_levels<'input>(
    arena: &'input NodeArena<'input>,
    initial: PgenValue<'input>,
    iterations: &'input [PgenValue<'input>],
    specs: &'input [LrChainWrapperSpec],
) -> PgenValue<'input> {
    let mut operands: Vec<PgenValue<'input>> = Vec::with_capacity(iterations.len() + 1);
    let mut pending: Vec<PendingStep<'input>> = Vec::with_capacity(iterations.len());
    operands.push(initial);
    for iteration in iterations {
        let Some((alt_index, captures)) = read_iteration(iteration) else {
            debug_assert!(false, "ENGINE-UNIVERSAL-SERVICES.168: a chain step is no `{{alt_index, captures}}` record: {iteration:?}");
            continue;
        };
        let Some(spec) = specs.iter().find(|spec| spec.alt_index == alt_index) else {
            debug_assert!(false, "ENGINE-UNIVERSAL-SERVICES.168: a chain step names alt_index {alt_index}, which no spec has");
            continue;
        };
        let level = step_level(spec, captures);
        while let Some(top) = pending.last() {
            if top.level.level < level.level || (top.level.level == level.level && !level.right) {
                reduce_step(arena, &mut operands, &mut pending);
            } else {
                break;
            }
        }
        if spec.operator.as_ref().is_some_and(|operator| operator.binary) {
            operands.push(captures.last().copied().unwrap_or(PgenValue::Null));
            pending.push(PendingStep { spec, captures, level });
        } else {
            let left = operands.pop().unwrap_or(PgenValue::Null);
            operands.push(substitute(arena, &spec.annotation_template, left, captures));
        }
    }
    while !pending.is_empty() {
        reduce_step(arena, &mut operands, &mut pending);
    }
    debug_assert_eq!(operands.len(), 1, "ENGINE-UNIVERSAL-SERVICES.168: a grouped chain leaves one operand");
    operands.pop().unwrap_or(PgenValue::Null)
}

/// The top step takes the two top operands.
fn reduce_step<'input>(
    arena: &'input NodeArena<'input>,
    operands: &mut Vec<PgenValue<'input>>,
    pending: &mut Vec<PendingStep<'input>>,
) {
    let Some(step) = pending.pop() else { return };
    let right = operands.pop().unwrap_or(PgenValue::Null);
    let left = operands.pop().unwrap_or(PgenValue::Null);
    let mut captures: Vec<PgenValue<'input>> = step.captures.to_vec();
    if let Some(last) = captures.last_mut() {
        *last = right;
    }
    operands.push(substitute(arena, &step.spec.annotation_template, left, &captures));
}

/// The level of one step: its own, or the one its operator's `kind` has in the table. A step without one, which the
/// generation-time check does not let through, binds tightest.
fn step_level(spec: &LrChainWrapperSpec, captures: &[PgenValue<'_>]) -> ChainLevel {
    let tightest = ChainLevel { level: 0, right: false };
    let Some(operator) = spec.operator.as_ref() else { return tightest };
    if let Some(fixed) = operator.fixed {
        return fixed;
    }
    let kind = match captures.get(operator.operator_at) {
        Some(PgenValue::Object(pairs)) => match lookup(pairs, "kind") {
            Some(PgenValue::Str(kind)) => kind,
            _ => "",
        },
        _ => "",
    };
    match operator.table.iter().find(|entry| entry.kind == kind) {
        Some(entry) => ChainLevel { level: entry.level, right: entry.right },
        None => {
            debug_assert!(false, "ENGINE-UNIVERSAL-SERVICES.168: the operator kind {kind:?} has no level");
            tightest
        }
    }
}

/// `@operator_levels` of `rule`, as a table: `["left: power", "left: star slash", "right: implies"]`, tightest first.
/// The directive may name another rule instead, `@operator_levels: expression`, whose table it then shares, so that
/// several chains of one language keep one table. `None` where the rule declares none; an error names what is wrong.
pub fn declared_operator_levels(annotations: &super::Annotations, rule: &str) -> Option<Result<Vec<ChainLevelEntry>, String>> {
    let payload = operator_levels_payload(annotations, rule)?;
    let named = payload.trim();
    if !is_rule_name(named) {
        return Some(parse_operator_levels(rule, payload));
    }
    Some(match operator_levels_payload(annotations, named) {
        None => Err(format!(
            "ENGINE-UNIVERSAL-SERVICES.168: `@operator_levels` of rule '{rule}' names rule '{named}', which declares no levels"
        )),
        Some(shared) if is_rule_name(shared.trim()) => Err(format!(
            "ENGINE-UNIVERSAL-SERVICES.168: `@operator_levels` of rule '{rule}' names rule '{named}', whose levels name a rule \
             again; write the list in '{named}'"
        )),
        Some(shared) => parse_operator_levels(named, shared),
    })
}

fn operator_levels_payload<'a>(annotations: &'a super::Annotations, rule: &str) -> Option<&'a str> {
    annotations
        .semantic_annotations
        .get(rule)?
        .iter()
        .find(|entry| entry.name().map(|name| name.trim().eq_ignore_ascii_case("operator_levels")).unwrap_or(false))
        .map(|entry| entry.ast().payload_text())
}

fn is_rule_name(text: &str) -> bool {
    text.chars().next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn parse_operator_levels(rule: &str, payload: &str) -> Result<Vec<ChainLevelEntry>, String> {
    let refuse = |why: String| {
        Err(format!(
            "ENGINE-UNIVERSAL-SERVICES.168: `@operator_levels` of rule '{rule}' {why}. Write a list of levels, tightest first, \
             each `left: kind kind …` or `right: kind …`, such as [\"left: star slash\", \"left: plus minus\", \"right: implies\"]"
        ))
    };
    let Some(levels) = super::semantic_directive_registry::parse_semantic_string_list(payload) else {
        return refuse("is empty".to_string());
    };
    let mut table: Vec<ChainLevelEntry> = Vec::new();
    for (level, text) in levels.iter().enumerate() {
        let Some((side, kinds)) = text.split_once(':') else {
            return refuse(format!("has the level {text:?} without `left:` or `right:`"));
        };
        let right = match side.trim() {
            "left" => false,
            "right" => true,
            other => return refuse(format!("has the side {other:?}")),
        };
        let mut any = false;
        for kind in kinds.split_whitespace() {
            if table.iter().any(|entry| entry.kind == kind) {
                return refuse(format!("names the kind {kind:?} on two levels"));
            }
            table.push(ChainLevelEntry { kind: kind.to_string(), level, right });
            any = true;
        }
        if !any {
            return refuse(format!("has the level {text:?} without a kind"));
        }
    }
    Ok(table)
}

/// The operator of one alternative, checked at generation time. `own_kind` is the `kind` its template writes, if any;
/// `operator_kinds` the kinds the rule of its first part, the operator, can return, when every alternative of that
/// rule returns one.
pub fn chain_operator(
    rule: &str,
    alt_index: usize,
    binary: bool,
    operator_at: usize,
    own_kind: Option<&str>,
    operator_kinds: Option<&[String]>,
    table: &[ChainLevelEntry],
) -> Result<ChainOperator, String> {
    if let Some(entry) = own_kind.and_then(|kind| table.iter().find(|entry| entry.kind == kind)) {
        return Ok(ChainOperator {
            binary,
            fixed: Some(ChainLevel { level: entry.level, right: entry.right }),
            table: Vec::new(),
            operator_at,
        });
    }
    let Some(kinds) = operator_kinds else {
        return Err(format!(
            "ENGINE-UNIVERSAL-SERVICES.168: rule '{rule}' alternative {alt_index} has no level: its template's `kind` \
             ({own_kind:?}) is not in `@operator_levels`, and its first part after any lookahead is no rule whose every              alternative returns a `kind`"
        ));
    };
    let missing: Vec<&str> = kinds
        .iter()
        .filter(|kind| !table.iter().any(|entry| &entry.kind == *kind))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "ENGINE-UNIVERSAL-SERVICES.168: rule '{rule}' alternative {alt_index}: the operator can be {missing:?}, which \
             `@operator_levels` does not place"
        ));
    }
    Ok(ChainOperator { binary, fixed: None, table: table.to_vec(), operator_at })
}

/// Read one suffix iteration's `(alt_index, captures)` out of its record.
fn read_iteration<'input>(iteration: &PgenValue<'input>) -> Option<(usize, &'input [PgenValue<'input>])> {
    let PgenValue::Object(pairs) = iteration else {
        return None;
    };
    let alt_index = match lookup(pairs, "alt_index")? {
        PgenValue::Int(value) if value >= 0 => value as usize,
        PgenValue::UInt(value) => value as usize,
        // The synthetic annotation routes `alt_index` through
        // `UnifiedReturnAST::NumberLiteral`, so a float-typed integral Number is
        // a legal spelling of the same index.
        PgenValue::Float(value) if value >= 0.0 && value.fract() == 0.0 => value as usize,
        _ => return None,
    };
    let captures = match lookup(pairs, "captures")? {
        PgenValue::Array(items) => items,
        _ => return None,
    };
    Some((alt_index, captures))
}

/// `serde_json::Map::get` over the key-sorted pair slice invariant.
fn lookup<'input>(
    pairs: &'input [(&'input str, PgenValue<'input>)],
    key: &str,
) -> Option<PgenValue<'input>> {
    pairs
        .binary_search_by(|(existing, _)| existing.as_bytes().cmp(key.as_bytes()))
        .ok()
        .map(|index| pairs[index].1)
}

/// Substitute one wrapper alternative's declared template, binding `$1` to the
/// running fold value and `$K` (`K >= 2`) to `captures[K - 2]`.
///
/// Every arm mirrors the value the three emitters build for the same
/// `UnifiedReturnAST` node, so an LR-eliminated rule's AST is indistinguishable
/// from a hand-written rule's.
fn substitute<'input>(
    arena: &'input NodeArena<'input>,
    template: &'input UnifiedReturnAST,
    running: PgenValue<'input>,
    captures: &[PgenValue<'input>],
) -> PgenValue<'input> {
    match template {
        UnifiedReturnAST::PositionalRef { index } => match index {
            0 => PgenValue::Null,
            1 => running,
            _ => captures.get(index - 2).copied().unwrap_or(PgenValue::Null),
        },
        UnifiedReturnAST::Passthrough => running,
        UnifiedReturnAST::StringLiteral { value } => PgenValue::Str(value.as_str()),
        UnifiedReturnAST::Identifier { name } => PgenValue::Str(name.as_str()),
        UnifiedReturnAST::NumberLiteral { value } => number_value(*value),
        UnifiedReturnAST::BooleanLiteral { value } => PgenValue::Bool(*value),
        UnifiedReturnAST::NullLiteral => PgenValue::Null,
        UnifiedReturnAST::Object { properties } => {
            let mut sorted: Vec<_> = properties.iter().collect();
            sorted.sort_by(|(left, _), (right, _)| left.cmp(right));
            let mut pairs: Vec<(&'input str, PgenValue<'input>)> = Vec::with_capacity(sorted.len());
            for (key, value) in sorted {
                insert_object_pair(
                    &mut pairs,
                    key.as_str(),
                    substitute(arena, value, running, captures),
                );
            }
            PgenValue::Object(arena.alloc_shaped_pairs(pairs))
        }
        UnifiedReturnAST::Array { elements } => {
            let mut items: Vec<PgenValue<'input>> = Vec::with_capacity(elements.len());
            for element in elements {
                match element {
                    UnifiedReturnAST::Spread { base } | UnifiedReturnAST::FlattenSpread { base } => {
                        match substitute(arena, base, running, captures) {
                            PgenValue::Array(inner) => items.extend_from_slice(inner),
                            other => items.push(other),
                        }
                    }
                    other => items.push(substitute(arena, other, running, captures)),
                }
            }
            PgenValue::Array(arena.alloc_shaped_values(items))
        }
        // Outside an array literal a (flatten-)spread is the shape-preserving
        // identity — the same degeneration the emitters apply.
        UnifiedReturnAST::Spread { base } | UnifiedReturnAST::FlattenSpread { base } => {
            substitute(arena, base, running, captures)
        }
        UnifiedReturnAST::PropertyAccess { base, property } => {
            match substitute(arena, base, running, captures) {
                PgenValue::Object(pairs) => lookup(pairs, property).unwrap_or(PgenValue::Null),
                _ => PgenValue::Null,
            }
        }
        UnifiedReturnAST::ArrayAccess { base, index } => {
            let position = match index.as_ref() {
                UnifiedReturnAST::NumberLiteral { value } => *value as usize,
                _ => 0usize,
            };
            match substitute(arena, base, running, captures) {
                PgenValue::Array(items) => items.get(position).copied().unwrap_or(PgenValue::Null),
                _ => PgenValue::Null,
            }
        }
        // Refused at generation time by `validate_chain_templates`, so these are
        // unreachable. `debug_assert!` makes a future template shape that slips
        // past validation fail LOUDLY in every gate build; the `Null` keeps a
        // release parse total rather than panicking inside a library.
        other @ (UnifiedReturnAST::MatchedText
        | UnifiedReturnAST::QuantifiedExtraction { .. }
        | UnifiedReturnAST::LrChainFold { .. }) => {
            debug_assert!(
                false,
                "ENGINE-UNIVERSAL-SERVICES.8: chain template reached the fold with a construct \
                 `validate_chain_templates` should have refused at generation time: {other:?}"
            );
            PgenValue::Null
        }
    }
}

/// The emitters' number encoding: an integral literal in `i64` range is `Int`
/// (mirroring `dv_number_value_expr` / `generate_transform`'s `NumberLiteral`
/// arm), anything else takes `Value::from(f64)`'s non-finite → `Null` rule.
fn number_value<'input>(value: f64) -> PgenValue<'input> {
    if value.is_finite()
        && value.fract() == 0.0
        && value >= i64::MIN as f64
        && value <= i64::MAX as f64
    {
        PgenValue::Int(value as i64)
    } else {
        PgenValue::from_f64(value)
    }
}

/// GENERATION-TIME validation: every wrapper template must be expressible by
/// [`substitute`], and every positional it names must exist.
///
/// ⛔ This is the honest-bounds leg. A chain template PGEN cannot fold is a
/// missing engine capability, and the right failure is a loud codegen error
/// naming the rule and the construct — never a silently wrong AST, which is the
/// exact defect `.8` exists to close.
pub fn validate_chain_templates(rule: &str, specs: &[LrChainWrapperSpec]) -> Result<(), String> {
    for spec in specs {
        // `$1` is the running fold value; `$2..=original_body_length` are the
        // wrapper body's remaining positions, which become the suffix captures.
        validate_template(rule, spec.alt_index, &spec.annotation_template, spec.original_body_length)?;
    }
    Ok(())
}

fn validate_template(
    rule: &str,
    alt_index: usize,
    template: &UnifiedReturnAST,
    body_length: usize,
) -> Result<(), String> {
    let refuse = |construct: &str| {
        Err(format!(
            "ENGINE-UNIVERSAL-SERVICES.8: rule '{rule}' alternative {alt_index} is left-recursive and \
             its return annotation uses `{construct}`, which the left-recursion chain fold cannot \
             express. Rewrite the annotation, or extend `ast_pipeline::lr_chain_fold::substitute` \
             (and say so in its honest bounds)."
        ))
    };
    match template {
        UnifiedReturnAST::PositionalRef { index } => {
            if *index == 0 {
                return refuse("$0 / $text");
            }
            if *index > body_length {
                return Err(format!(
                    "ENGINE-UNIVERSAL-SERVICES.8: rule '{rule}' alternative {alt_index} references \
                     ${index}, but the left-recursive alternative has only {body_length} element(s)."
                ));
            }
            Ok(())
        }
        UnifiedReturnAST::MatchedText => refuse("$text / $0"),
        UnifiedReturnAST::QuantifiedExtraction { .. } => refuse("$N::target (quantified extraction)"),
        UnifiedReturnAST::LrChainFold { .. } => refuse("a nested left-recursion chain"),
        UnifiedReturnAST::Passthrough
        | UnifiedReturnAST::StringLiteral { .. }
        | UnifiedReturnAST::Identifier { .. }
        | UnifiedReturnAST::NumberLiteral { .. }
        | UnifiedReturnAST::BooleanLiteral { .. }
        | UnifiedReturnAST::NullLiteral => Ok(()),
        UnifiedReturnAST::Object { properties } => properties
            .values()
            .try_for_each(|value| validate_template(rule, alt_index, value, body_length)),
        UnifiedReturnAST::Array { elements } => elements
            .iter()
            .try_for_each(|element| validate_template(rule, alt_index, element, body_length)),
        UnifiedReturnAST::Spread { base }
        | UnifiedReturnAST::FlattenSpread { base }
        | UnifiedReturnAST::PropertyAccess { base, .. } => {
            validate_template(rule, alt_index, base, body_length)
        }
        UnifiedReturnAST::ArrayAccess { base, index } => {
            validate_template(rule, alt_index, base, body_length)?;
            validate_template(rule, alt_index, index, body_length)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(alt_index: usize, body_length: usize, template: UnifiedReturnAST) -> LrChainWrapperSpec {
        LrChainWrapperSpec {
            alt_index,
            original_body_length: body_length,
            annotation_template: template,
            operator: None,
        }
    }

    /// `{type: "property_access", base: $1, property: $3}` — the shape
    /// `return_annotation.ebnf`'s `property_access_expression` declares.
    fn property_access_template() -> UnifiedReturnAST {
        let mut properties: std::collections::HashMap<String, Box<UnifiedReturnAST>> =
            std::collections::HashMap::new();
        properties.insert(
            "type".to_string(),
            Box::new(UnifiedReturnAST::StringLiteral {
                value: "property_access".to_string(),
            }),
        );
        properties.insert(
            "base".to_string(),
            Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
        );
        properties.insert(
            "property".to_string(),
            Box::new(UnifiedReturnAST::PositionalRef { index: 3 }),
        );
        UnifiedReturnAST::Object { properties }
    }

    fn iteration<'input>(
        arena: &'input NodeArena<'input>,
        alt_index: i64,
        captures: Vec<PgenValue<'input>>,
    ) -> PgenValue<'input> {
        PgenValue::Object(arena.alloc_shaped_pairs([
            ("alt_index", PgenValue::Int(alt_index)),
            ("captures", PgenValue::Array(arena.alloc_shaped_values(captures))),
            ("type", PgenValue::Str(CHAIN_ALT_TYPE_MARKER)),
        ]))
    }

    #[test]
    fn zero_iterations_returns_the_seed_unchanged() {
        let arena = NodeArena::new();
        let specs = vec![spec(0, 3, property_access_template())];
        let seed = PgenValue::Str("seed");
        assert_eq!(
            fold_lr_chain(&arena, seed, PgenValue::Array(&[]), &specs),
            seed
        );
        assert_eq!(fold_lr_chain(&arena, seed, PgenValue::Null, &specs), seed);
    }

    #[test]
    fn iterations_fold_left_nested_into_the_declared_shape() {
        let arena = NodeArena::new();
        let specs = intern_specs(&[spec(0, 3, property_access_template())]);
        let suffixes = PgenValue::Array(arena.alloc_shaped_values([
            iteration(&arena, 0, vec![PgenValue::Str("."), PgenValue::Str("a")]),
            iteration(&arena, 0, vec![PgenValue::Str("."), PgenValue::Str("b")]),
        ]));
        let folded = fold_lr_chain(&arena, PgenValue::Str("seed"), suffixes, specs);
        let rendered = serde_json::to_string(&folded).expect("serialize folded value");
        assert_eq!(
            rendered,
            r#"{"base":{"base":"seed","property":"a","type":"property_access"},"property":"b","type":"property_access"}"#,
            "the fold must produce the left-nested binary shape the standard's production describes"
        );
    }

    #[test]
    fn an_unfoldable_template_is_refused_at_generation_time() {
        let refused = validate_chain_templates(
            "expr",
            &[spec(0, 3, UnifiedReturnAST::MatchedText)],
        )
        .expect_err("$text inside a chain template must be refused");
        assert!(refused.contains("$text"), "refusal must name the construct: {refused}");

        let out_of_range =
            validate_chain_templates("expr", &[spec(0, 2, UnifiedReturnAST::PositionalRef { index: 4 })])
                .expect_err("an out-of-range positional must be refused");
        assert!(
            out_of_range.contains("$4"),
            "refusal must name the positional: {out_of_range}"
        );

        validate_chain_templates("expr", &[spec(0, 3, property_access_template())])
            .expect("a declarable object template must validate");
    }

    /// `{kind: K, left: $1, right: $3}` for `e op e`, the operator a string capture here.
    fn binary_template(kind: &str) -> UnifiedReturnAST {
        let mut properties: std::collections::HashMap<String, Box<UnifiedReturnAST>> = std::collections::HashMap::new();
        properties.insert("kind".to_string(), Box::new(UnifiedReturnAST::StringLiteral { value: kind.to_string() }));
        properties.insert("left".to_string(), Box::new(UnifiedReturnAST::PositionalRef { index: 1 }));
        properties.insert("right".to_string(), Box::new(UnifiedReturnAST::PositionalRef { index: 3 }));
        UnifiedReturnAST::Object { properties }
    }

    fn leveled(alt_index: usize, kind: &str, level: usize, right: bool, binary: bool) -> LrChainWrapperSpec {
        let mut spec = spec(alt_index, if binary { 3 } else { 2 }, binary_template(kind));
        spec.operator = Some(ChainOperator { binary, fixed: Some(ChainLevel { level, right }), table: Vec::new(), operator_at: 0 });
        spec
    }

    fn render<'input>(arena: &'input NodeArena<'input>, specs: &'input [LrChainWrapperSpec], seed: &'static str, steps: &[(i64, &'static str)]) -> String {
        let suffixes = PgenValue::Array(arena.alloc_shaped_values(
            steps
                .iter()
                .map(|(alt, operand)| iteration(arena, *alt, vec![PgenValue::Str("op"), PgenValue::Str(operand)]))
                .collect::<Vec<_>>(),
        ));
        serde_json::to_string(&fold_lr_chain(arena, PgenValue::Str(seed), suffixes, specs)).expect("serialize")
    }

    /// `ENGINE-UNIVERSAL-SERVICES.168`: `1 + 2 * 3 - 4` with `*` tighter than `+` and `-`, which group from the left.
    #[test]
    fn declared_levels_group_a_chain() {
        let arena = NodeArena::new();
        let specs = intern_specs(&[leveled(0, "mul", 0, false, true), leveled(1, "add", 1, false, true), leveled(2, "sub", 1, false, true)]);
        assert_eq!(
            render(&arena, specs, "1", &[(1, "2"), (0, "3"), (2, "4")]),
            r#"{"kind":"sub","left":{"kind":"add","left":"1","right":{"kind":"mul","left":"2","right":"3"}},"right":"4"}"#
        );
        // one step groups as the left fold does
        assert_eq!(render(&arena, specs, "1", &[(1, "2")]), r#"{"kind":"add","left":"1","right":"2"}"#);
    }

    /// A level that groups from the right: `a -> b -> c` is `a -> (b -> c)`; below a tighter level it takes the whole.
    #[test]
    fn a_right_level_groups_from_the_right() {
        let arena = NodeArena::new();
        let specs = intern_specs(&[leveled(0, "add", 0, false, true), leveled(1, "implies", 1, true, true)]);
        assert_eq!(
            render(&arena, specs, "a", &[(1, "b"), (1, "c"), (0, "d")]),
            r#"{"kind":"implies","left":"a","right":{"kind":"implies","left":"b","right":{"kind":"add","left":"c","right":"d"}}}"#
        );
    }

    /// A postfix step applies to the operand before it, after the tighter steps on its left: `a + b !` with `!` tightest
    /// is `a + (b !)`, and with `!` loosest `(a + b) !`.
    #[test]
    fn a_postfix_step_takes_its_level() {
        let arena = NodeArena::new();
        let tight = intern_specs(&[leveled(0, "bang", 0, false, false), leveled(1, "add", 1, false, true)]);
        let suffixes = PgenValue::Array(arena.alloc_shaped_values(vec![
            iteration(&arena, 1, vec![PgenValue::Str("op"), PgenValue::Str("b")]),
            iteration(&arena, 0, vec![PgenValue::Str("!")]),
        ]));
        assert_eq!(
            serde_json::to_string(&fold_lr_chain(&arena, PgenValue::Str("a"), suffixes, tight)).expect("serialize"),
            r#"{"kind":"add","left":"a","right":{"kind":"bang","left":"b","right":null}}"#
        );
        let loose = intern_specs(&[leveled(0, "bang", 1, false, false), leveled(1, "add", 0, false, true)]);
        let suffixes = PgenValue::Array(arena.alloc_shaped_values(vec![
            iteration(&arena, 1, vec![PgenValue::Str("op"), PgenValue::Str("b")]),
            iteration(&arena, 0, vec![PgenValue::Str("!")]),
        ]));
        assert_eq!(
            serde_json::to_string(&fold_lr_chain(&arena, PgenValue::Str("a"), suffixes, loose)).expect("serialize"),
            r#"{"kind":"bang","left":{"kind":"add","left":"a","right":"b"},"right":null}"#
        );
    }

    /// The level read from the operator's own `kind`, where a lookahead stands in front of it: `a + b * c` with the
    /// steps `!x op e`, the operator capture 1 and the right operand `$4`.
    #[test]
    fn the_operator_is_read_after_a_lookahead() {
        let arena = NodeArena::new();
        let table = parse_operator_levels("e", r#"["left: star", "left: plus"]"#).expect("a table");
        let mut properties: std::collections::HashMap<String, Box<UnifiedReturnAST>> = std::collections::HashMap::new();
        properties.insert("op".to_string(), Box::new(UnifiedReturnAST::PositionalRef { index: 3 }));
        properties.insert("left".to_string(), Box::new(UnifiedReturnAST::PositionalRef { index: 1 }));
        properties.insert("right".to_string(), Box::new(UnifiedReturnAST::PositionalRef { index: 4 }));
        let mut step = spec(0, 4, UnifiedReturnAST::Object { properties });
        step.operator = Some(chain_operator("e", 0, true, 1, None, Some(&["star".to_string(), "plus".to_string()]), &table).expect("an operator"));
        let specs = intern_specs(&[step]);
        let op = |kind: &'static str| PgenValue::Object(arena.alloc_shaped_pairs([("kind", PgenValue::Str(kind))]));
        let suffixes = PgenValue::Array(arena.alloc_shaped_values(vec![
            iteration(&arena, 0, vec![PgenValue::Null, op("plus"), PgenValue::Str("b")]),
            iteration(&arena, 0, vec![PgenValue::Null, op("star"), PgenValue::Str("c")]),
        ]));
        assert_eq!(
            serde_json::to_string(&fold_lr_chain(&arena, PgenValue::Str("a"), suffixes, specs)).expect("serialize"),
            r#"{"left":"a","op":{"kind":"plus"},"right":{"left":"b","op":{"kind":"star"},"right":"c"}}"#
        );
    }

    /// The directive's text, and the checks made of it.
    #[test]
    fn operator_levels_are_read_and_checked() {
        let table = parse_operator_levels("e", r#"["left: star slash", "left: plus", "right: implies"]"#).expect("a table");
        assert_eq!(table.len(), 4);
        assert_eq!((table[1].kind.as_str(), table[1].level, table[1].right), ("slash", 0, false));
        assert_eq!((table[3].kind.as_str(), table[3].level, table[3].right), ("implies", 2, true));
        assert!(is_rule_name("expression") && is_rule_name("_e2") && !is_rule_name(r#"["left: a"]"#) && !is_rule_name("2e"));
        for bad in [r#"["star"]"#, r#"["up: star"]"#, r#"["left: star", "left: star"]"#, r#"["left:"]"#] {
            assert!(parse_operator_levels("e", bad).is_err(), "{bad} must be refused");
        }
        let kinds = vec!["star".to_string(), "minus".to_string()];
        let refused = chain_operator("e", 0, true, 0, None, Some(&kinds), &table).expect_err("minus has no level");
        assert!(refused.contains("minus"), "{refused}");
        let keyed = chain_operator("e", 0, true, 2, None, Some(&kinds[..1]), &table).expect("star has one");
        assert!(keyed.fixed.is_none() && keyed.table.len() == 4 && keyed.operator_at == 2);
        let own = chain_operator("e", 1, true, 0, Some("implies"), None, &table).expect("the template's own kind");
        assert_eq!(own.fixed, Some(ChainLevel { level: 2, right: true }));
        assert!(chain_operator("e", 2, true, 0, Some("other"), None, &table).is_err());
    }

    /// A spec without an operator serializes as before `.168`.
    #[test]
    fn a_spec_without_levels_serializes_as_before() {
        let rendered = serde_json::to_string(&spec(0, 3, UnifiedReturnAST::PositionalRef { index: 1 })).expect("serialize");
        assert!(!rendered.contains("operator"), "{rendered}");
    }

    #[test]
    fn interned_specs_dedup_to_one_leak() {
        let first = intern_specs(&[spec(0, 3, property_access_template())]);
        let second = intern_specs(&[spec(0, 3, property_access_template())]);
        assert!(
            std::ptr::eq(first, second),
            "identical spec tables must intern to the same leaked slice"
        );
    }
}
