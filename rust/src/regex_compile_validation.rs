#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegexCompileValidationError {
    pub message: String,
    pub byte_offset: usize,
}

impl RegexCompileValidationError {
    fn new(byte_offset: usize, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            byte_offset,
        }
    }
}

/// How the active profile's grammar read the pattern that this validator judges (release 1.1.116).
///
/// The validator runs after a parse that one profile's grammar accepted. Since release 1.1.117 it judges two things.
/// The capture list of a scan-substring group, for which it counts groups; a parenthesis in a class opens no group, so
/// it steps over each class to its closing bracket. And a braced hex or octal escape of a class whose value does not
/// fit 32 bits, which the grammar bounds since release 1.1.118 under `pcre2` and not under `relaxed`: that one is asked
/// under `relaxed` alone. Where they read a class, the two profiles differ in one place: a class nested in an extended
/// class `(?[…])`. Under `pcre2` a space and a tab mean nothing there, as in PCRE2. Under `relaxed` an extended class
/// that is no PCRE2 expression is the free run of release 1.1.108, where a blank in a nested class is a member:
/// `(?[[z - a]])` holds `z`, a range from a space to a space, and `a`. The grammar of `relaxed` chooses between the
/// two per extended class; this validator cannot see that choice and reads a blank as a member under `relaxed`. The
/// two readings count groups differently only where they close a nested class at another bracket and a parenthesis
/// stands between the two brackets (ledger `REGEX-0153`, part two).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegexProfileReading {
    nested_class_blank_is_member: bool,
}

impl RegexProfileReading {
    /// The default profile, `pcre2`.
    pub const PCRE2: Self = Self {
        nested_class_blank_is_member: false,
    };
    /// The profile `relaxed`. The family's hook names the profile (`rust/src/families/regex.rs`); this file
    /// holds the two readings.
    pub const RELAXED: Self = Self {
        nested_class_blank_is_member: true,
    };

    /// How this profile's grammar reads a blank in a class nested in an extended class.
    fn nested_class_blanks(self) -> NestedClassBlanks {
        if self.nested_class_blank_is_member {
            NestedClassBlanks::Members
        } else {
            NestedClassBlanks::Ignored
        }
    }
}

/// How one walk reads a space or a tab in a class nested in an extended class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NestedClassBlanks {
    /// It means nothing (PCRE2, the profile `pcre2`).
    Ignored,
    /// It is a member or the end of a range (the profile `relaxed`).
    Members,
}

/// The compile contract of a pattern read as the default profile reads it. A caller that parsed under another
/// profile calls [`validate_regex_compile_contract_as`] with that profile's reading.
pub fn validate_regex_compile_contract(input: &str) -> Result<(), RegexCompileValidationError> {
    validate_regex_compile_contract_as(input, RegexProfileReading::PCRE2)
}

/// The compile contract of a pattern that the grammar of `reading`'s profile accepted.
pub fn validate_regex_compile_contract_as(
    input: &str,
    reading: RegexProfileReading,
) -> Result<(), RegexCompileValidationError> {
    // REGEX-PCRE2-FIDELITY.3.1 (PGEN-REGEX-PCRE2-0006): the `\i \F \l \L \u \U` unsupported-escape
    // check (`find_invalid_escape_i`) has been MIGRATED INTO `grammars/regex.ebnf` — the strict
    // variants of `simple_escape`/`class_simple_escape`/`class_range_literal_escape_letter` reject
    // these six in the default (pcre2) profile; the `relaxed` profile re-admits them. The EBNF is now
    // the single source of truth for this rule ([[project_ebnf_is_single_source_of_truth]]), so the
    // out-of-band validator no longer owns it.
    //
    // REGEX-PCRE2-FIDELITY.4.1: the bare Unicode-property-escape check
    // (`find_invalid_property_escape`) has likewise been MIGRATED INTO
    // `grammars/regex.ebnf` — `\p` / `\P` are now whole-letter lookaheads on
    // `simple_escape` / `class_simple_escape_{strict,relaxed}` (and dropped from
    // the `simple_escape_letter_strict` positive set), so a bare property escape
    // that is not a valid one-letter category or `{name}` form (`\pA`, `\P_`,
    // `\p`@EOF, `[\pA]`) hard-REJECTs at the grammar layer. The EBNF is the single
    // source of truth; the out-of-band validator no longer owns it.
    // REGEX-PCRE2-FIDELITY.4.2: the `\k` shape + `\k`/capture-group NAME charset + NAME length ≤ 128
    // check (`find_invalid_named_escape_or_group_name`) has been MIGRATED INTO `grammars/regex.ebnf`
    // and `find_invalid_named_escape_or_group_name` (+ its 5 exclusive helpers + `PCRE2_MAX_NAME_SIZE`)
    // DELETED. The grammar now owns all three: (1) charset — the `name` rule (already grammar-owned);
    // (2) length ≤ 128 code-points — `name`'s `{0,127}`-bounded continue run (RGX is Unicode-only, so
    // the faithful unit is CODE POINTS, matching PCRE2's 32-bit code-unit err 148); (3) `\k` shape —
    // `\k` is always a named-backreference introducer (`!"k"` on `simple_escape` + the three
    // `\k<…>`/`\k'…'`/`\k{…}` `backreference` branches), so a bare/empty `\k` hard-REJECTs. The EBNF is
    // the single source of truth ([[project_ebnf_is_single_source_of_truth]]); the out-of-band validator
    // no longer owns it.
    // REGEX-PCRE2-FIDELITY.4.3: the counted-quantifier min>max ORDER rule (err 104, `x{5,4}`
    // reject) has been MIGRATED INTO `grammars/regex.ebnf` and `find_invalid_counted_quantifier`
    // + `validate_counted_quantifier_body` DELETED. The `{n,m}` range form is now a dedicated
    // `counted_quantifier_range` rule gated by the general RULE-SPAN `value_compare` `@predicate`
    // (`[$1, le, $5]` phase:post, decimal-integer numeric so `{05,4}` = 5>4 rejects), so a
    // min>max range loses its (backtrackable) branch, no other body branch fully-consumes the
    // brace, and the `literal_open_brace` guard blocks the literal fallback ⇒ whole-pattern
    // REJECT. (The earlier `.3.18` VALUE bound (err 105, ≤ 65535) and brace TOKENIZATION model
    // were already grammar-owned via `quant_bound_number` + the `literal_open_brace` guard.) The
    // EBNF is now the single source of truth ([[project_ebnf_is_single_source_of_truth]]).
    // REGEX-PCRE2-FIDELITY.3.16: the numeric-callout range check (`find_invalid_numeric_callout`)
    // was MIGRATED into `grammars/regex.ebnf` — `callout_number` structurally admits only digit
    // runs whose VALUE is ≤ 255 with arbitrary leading zeros (PCRE2 err 138), so `(?C256)`-family
    // forms now reject at the grammar layer and generation is in-range by construction.
    // REGEX-PCRE2-FIDELITY.4.8: the start-option POSITION check
    // (`find_invalid_verb_construct` + `is_start_option_position`) was MIGRATED into
    // `grammars/regex.ebnf` and both functions DELETED. Start options now have a grammar
    // derivation ONLY off the whole-pattern entry chain (`entry_concatenation`, grammar
    // design A″), so a mid-pattern / nested / later-alternative start option (`a(*CR)b`,
    // `((*CRLF)a)`, `(*CRLF)a|(*LF)b`) fails at the grammar layer — no out-of-band position
    // walk, and the stimuli generator cannot emit one either (closed by construction).
    // Release 1.1.117 (ledger `REGEX-0141`, `REGEX-0147`, `REGEX-0149`, `REGEX-0153`, `REGEX-0155`, `REGEX-0156`): the class
    // check (the order and the two ends of a range) and the lookbehind check (a lookbehind of no bounded length) have
    // been MIGRATED INTO `grammars/regex.ebnf`, and their walks DELETED here (`find_invalid_char_class_construct`,
    // `scan_char_class` with its atom readers, `class_reading_that_accepts`, `find_unbounded_quantified_lookbehind`,
    // `contains_unbounded_quantifier`). The grammar knows what a walk over bytes could not: the options `x` and `xx` in
    // force, the profile, and the items of a quote. Two checks are left below. The first counts groups, which the
    // grammar does not do yet. Its reader of items steps over a class to its closing bracket (`class_close`) and gives
    // no verdict on it; under `relaxed` it reads a blank in a nested class as the profile does, as a member. The second
    // is a refusal that the class walk gave as it decoded a member: a braced hex or octal escape of a class whose value
    // does not fit 32 bits (`find_class_escape_wider_than_32_bits`). Since release 1.1.118 the grammar gives it under
    // the default profile, in a class and outside one (ledger `REGEX-0129`); `relaxed` reads any run of digits there,
    // so the walk is asked under `relaxed` alone, which keeps the verdicts of release 1.1.117.
    // REGEX-PCRE2-FIDELITY.3.13: the quantified-anchor check (`find_invalid_quantified_anchor`)
    // was MIGRATED into `grammars/regex.ebnf` — anchors are their own non-quantifiable `piece`
    // branch (`anchor !quantifier`), so `^*`/`$*` AND the previously-missed escape-anchor forms
    // (`\A*` `\b*` `\B?` `\G+` `\z*` `\Z*` `\K*`, err 109) now reject at the grammar layer.
    if holds_a_scan_substring_capture_list(input.as_bytes())
        && let Some(error) =
            find_invalid_scan_substring_capture_list(input, reading.nested_class_blanks())
    {
        return Err(error);
    }
    if reading.nested_class_blank_is_member
        && holds_a_braced_value(input.as_bytes())
        && let Some(error) =
            find_class_escape_wider_than_32_bits(input, reading.nested_class_blanks())
    {
        return Err(error);
    }
    // REGEX-PCRE2-FIDELITY.4.10: the `\K`-in-lookaround check
    // (`find_invalid_keep_out_escape_in_lookaround`) was MIGRATED into
    // `grammars/regex.ebnf` and its standalone validator implementation DELETED. Each
    // lookaround now opens a `lookaround` semantic scope at its opener and the extracted
    // `keep_out` rule carries `@predicate not_in_scope_kind(lookaround)`, so `\K` inside any
    // lookaround body (incl. nested groups) rejects at the grammar layer — the EBNF is the
    // single source of truth ([[project_ebnf_is_single_source_of_truth]]). Behavior-neutral:
    // the deleted validator already rejected exactly the same set.
    Ok(())
}

fn skip_regex_escape(bytes: &[u8], start: usize) -> usize {
    if bytes.get(start) != Some(&b'\\') {
        return start.saturating_add(1).min(bytes.len());
    }

    let Some(next) = bytes.get(start + 1).copied() else {
        return bytes.len();
    };

    if next == b'Q' {
        return skip_quoted_literal_escape(bytes, start);
    }

    if matches!(next, b'x' | b'u' | b'o' | b'p' | b'P' | b'k' | b'g' | b'N')
        && bytes.get(start + 2) == Some(&b'{')
        && let Some(close) = bytes[start + 3..].iter().position(|byte| *byte == b'}')
    {
        return start + 4 + close;
    }

    if next == b'x' && bytes.get(start + 2).is_some_and(u8::is_ascii_hexdigit) {
        let mut end = start + 3;
        if bytes.get(end).is_some_and(u8::is_ascii_hexdigit) {
            end += 1;
        }
        return end;
    }

    if matches!(next, b'p' | b'P')
        && bytes
            .get(start + 2)
            .copied()
            .is_some_and(is_short_unicode_property_letter)
    {
        return start + 3;
    }

    if next == b'c' && bytes.get(start + 2).is_some() {
        return start.saturating_add(3).min(bytes.len());
    }

    if matches!(next, b'0'..=b'7') {
        let mut end = start + 2;
        while end < bytes.len() && end < start + 4 && matches!(bytes[end], b'0'..=b'7') {
            end += 1;
        }
        return end;
    }

    start.saturating_add(2).min(bytes.len())
}

fn skip_quoted_literal_escape(bytes: &[u8], start: usize) -> usize {
    let mut index = start.saturating_add(2).min(bytes.len());
    while index + 1 < bytes.len() {
        if bytes[index] == b'\\' && bytes[index + 1] == b'E' {
            return index + 2;
        }
        index += 1;
    }
    bytes.len()
}

// REGEX-PCRE2-FIDELITY.4.1: `find_invalid_property_escape` was removed — the bare
// `\p` / `\P` property-escape acceptance rule is now grammar-owned (see the migration
// note on `validate_regex_compile_contract`). `is_short_unicode_property_letter` is
// retained: `skip_regex_escape` still uses it to advance past a valid `\pL` when the
// OTHER checks below scan the pattern.
fn is_short_unicode_property_letter(byte: u8) -> bool {
    matches!(
        byte,
        b'C' | b'L'
            | b'M'
            | b'N'
            | b'P'
            | b'S'
            | b'Z'
            | b'c'
            | b'l'
            | b'm'
            | b'n'
            | b'p'
            | b's'
            | b'z'
    )
}

fn find_star_verb_end(bytes: &[u8], start: usize) -> Option<usize> {
    bytes[start + 2..]
        .iter()
        .position(|byte| *byte == b')')
        .map(|offset| start + 2 + offset)
}

fn is_pcre2_verb_name(name: &str) -> bool {
    // REGEX-PCRE2-FIDELITY.3.14/.3.20: the per-verb argument-shape distinction AND the
    // quantified-verb rule are both grammar-owned now; the validator keeps verb-name recognition
    // solely so `star_directive_group_end_at` can skip a `(*VERB)` group in the lookbehind walk.
    matches!(
        name,
        "MARK" | "ACCEPT" | "F" | "FAIL" | "COMMIT" | "PRUNE" | "SKIP" | "THEN"
    )
}

fn is_non_verb_star_group_name(name: &str) -> bool {
    matches!(
        name,
        "atomic"
            | "pla"
            | "positive_lookahead"
            | "nla"
            | "negative_lookahead"
            | "plb"
            | "positive_lookbehind"
            | "nlb"
            | "negative_lookbehind"
            | "napla"
            | "non_atomic_positive_lookahead"
            | "naplb"
            | "non_atomic_positive_lookbehind"
            | "scs"
            | "scan_substring"
            | "sr"
            | "script_run"
            | "asr"
            | "atomic_script_run"
    )
}

fn is_pcre2_start_option_name(name: &str) -> bool {
    matches!(
        name,
        "UTF"
            | "UTF8"
            | "UTF16"
            | "UTF32"
            | "UCP"
            | "NOTEMPTY"
            | "NOTEMPTY_ATSTART"
            | "NO_AUTO_POSSESS"
            | "NO_DOTSTAR_ANCHOR"
            | "NO_JIT"
            | "NO_START_OPT"
            | "CASELESS_RESTRICT"
            | "TURKISH_CASING"
            | "LIMIT_HEAP"
            | "LIMIT_MATCH"
            | "LIMIT_DEPTH"
            | "LIMIT_RECURSION"
            | "CR"
            | "LF"
            | "CRLF"
            | "ANY"
            | "NUL"
            | "ANYCRLF"
            | "BSR_ANYCRLF"
            | "BSR_UNICODE"
    )
}

/// What a walk of this validator meets in a pattern (ledger `REGEX-0138`, `REGEX-0139`; release 1.1.116).
///
/// Through 1.1.115 each walk below stepped through the pattern byte by byte with its own list of what to step over,
/// and no list was whole. A bracket in `(?#…)`, in a verb's name or in a callout's string was read as a class, and a
/// parenthesis there as a group. A class that begins with `]` ended at that bracket for three of the walks. `\(?[`
/// opened an extended class. A class nested in an extended class was read without PCRE2's rule that a space and a tab
/// mean nothing there. One reader serves every walk now; each place where PCRE2 reads text and no pattern is one item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatternItemKind {
    /// One byte of pattern text: a literal, a metacharacter, a parenthesis.
    Byte,
    /// `\…` with its argument, or `\Q…\E` with its text.
    Escape,
    /// Text that is no pattern: a comment `(?#…)`, a verb or a start option with its name, a callout with its
    /// argument, the assertions `[[:<:]]` and `[[:>:]]`.
    Text,
    /// A bracket class from `[` to its `]` (`class_close`); no verdict is given on it here.
    Class,
    /// A piece of an extended class `(?[…])` outside its nested classes: the opening `(?[`, an operator, a blank, a
    /// grouping parenthesis, the closing `])`. A parenthesis here opens no group.
    ExtendedClassSyntax,
}

#[derive(Clone, Copy, Debug)]
struct PatternItem {
    kind: PatternItemKind,
    start: usize,
}

struct PatternItems<'a> {
    bytes: &'a [u8],
    index: usize,
    limit: usize,
    in_extended_class: bool,
    blanks: NestedClassBlanks,
}

impl<'a> PatternItems<'a> {
    /// The items that start in `start..limit`. `start` is the pattern's first byte, or a position that a walk
    /// reached as a `Byte` item (so it stands outside an extended class).
    fn new(bytes: &'a [u8], start: usize, limit: usize, blanks: NestedClassBlanks) -> Self {
        Self {
            bytes,
            index: start,
            limit: limit.min(bytes.len()),
            in_extended_class: false,
            blanks,
        }
    }

    /// Go on at `index`: the end of a group or of a capture list that the walk has dealt with as a whole.
    fn jump_to(&mut self, index: usize) {
        self.index = self.index.max(index);
    }

    /// The next item; `None` at the end. A `[` whose class never closes is a `Byte`.
    #[inline(always)]
    fn next_item(&mut self) -> Option<PatternItem> {
        let bytes = self.bytes;
        let start = self.index;
        if start >= self.limit {
            return None;
        }
        let (kind, end) = match bytes[start] {
            b'\\' => (PatternItemKind::Escape, skip_regex_escape(bytes, start)),
            b'[' if self.in_extended_class => {
                match class_close(bytes, start, self.blanks == NestedClassBlanks::Ignored) {
                    Some(close) => (PatternItemKind::Class, close + 1),
                    None => (PatternItemKind::ExtendedClassSyntax, start + 1),
                }
            }
            b']' if self.in_extended_class => {
                self.in_extended_class = false;
                let closes_group = bytes.get(start + 1) == Some(&b')');
                (
                    PatternItemKind::ExtendedClassSyntax,
                    start + 1 + usize::from(closes_group),
                )
            }
            _ if self.in_extended_class => (PatternItemKind::ExtendedClassSyntax, start + 1),
            b'[' => match skip_pcre2_posix_word_boundary_alias(bytes, start) {
                Some(after_alias) => (PatternItemKind::Text, after_alias),
                None => match class_close(bytes, start, false) {
                    Some(close) => (PatternItemKind::Class, close + 1),
                    None => (PatternItemKind::Byte, start + 1),
                },
            },
            b'(' => match (bytes.get(start + 1), bytes.get(start + 2)) {
                (Some(b'?'), Some(b'#')) => (PatternItemKind::Text, comment_end(bytes, start)),
                (Some(b'?'), Some(b'[')) => {
                    self.in_extended_class = true;
                    (PatternItemKind::ExtendedClassSyntax, start + 3)
                }
                (Some(b'?'), Some(b'C')) => match callout_end(bytes, start) {
                    Some(close) => (PatternItemKind::Text, close + 1),
                    None => (PatternItemKind::Byte, start + 1),
                },
                (Some(b'*'), _) => match star_directive_group_end_at(bytes, start) {
                    Some(close) => (PatternItemKind::Text, close + 1),
                    None => (PatternItemKind::Byte, start + 1),
                },
                _ => (PatternItemKind::Byte, start + 1),
            },
            _ => (PatternItemKind::Byte, start + 1),
        };
        self.index = end.max(start + 1);
        Some(PatternItem { kind, start })
    }
}

/// The index after a comment `(?#…)`. It ends at the first `)`, and nothing escapes one (pcre2pattern, "Comments").
fn comment_end(bytes: &[u8], start: usize) -> usize {
    bytes[start..]
        .iter()
        .position(|byte| *byte == b')')
        .map_or(bytes.len(), |offset| start + offset + 1)
}

/// The closing parenthesis of a callout `(?C)`, `(?C7)` or `(?C"text")` that opens at `start`. The string's
/// delimiter is one of `` ` ' " ^ % # $ ``, or `{` closed by `}`; the closing delimiter written twice stands for
/// itself (pcre2pattern, "Callouts with string arguments"). `None` when the text is no callout: the grammar
/// refused it, and the walk reads its parenthesis as any other.
fn callout_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 3;
    let close = match bytes.get(index)? {
        b'{' => b'}',
        delimiter @ (b'`' | b'\'' | b'"' | b'^' | b'%' | b'#' | b'$') => *delimiter,
        _ => {
            while bytes.get(index).is_some_and(u8::is_ascii_digit) {
                index += 1;
            }
            return (bytes.get(index) == Some(&b')')).then_some(index);
        }
    };
    index += 1;
    loop {
        let offset = bytes.get(index..)?.iter().position(|byte| *byte == close)?;
        index += offset + 1;
        if bytes.get(index) == Some(&close) {
            index += 1;
            continue;
        }
        return (bytes.get(index) == Some(&b')')).then_some(index);
    }
}

fn skip_pcre2_posix_word_boundary_alias(bytes: &[u8], start: usize) -> Option<usize> {
    const START_WORD_ALIAS: &[u8] = b"[[:<:]]";
    const END_WORD_ALIAS: &[u8] = b"[[:>:]]";
    let rest = bytes.get(start..)?;
    if rest.starts_with(START_WORD_ALIAS) {
        return Some(start + START_WORD_ALIAS.len());
    }
    if rest.starts_with(END_WORD_ALIAS) {
        return Some(start + END_WORD_ALIAS.len());
    }
    None
}

/// `REGEX-PCRE2-FIDELITY.3.15`: skip the PCRE2-INVISIBLE class items — stray `\E` and the
/// empty `\Q\E` — which PCRE2 drops before reading the class opening (negation caret /
/// initial-`]`-literal detection). Mirrors the grammar's `class_zero_width`.
fn skip_invisible_class_items(bytes: &[u8], mut index: usize, ignore_blanks: bool) -> usize {
    loop {
        if ignore_blanks && matches!(bytes.get(index), Some(b' ' | b'\t')) {
            index += 1;
            continue;
        }
        if bytes.get(index) == Some(&b'\\') && bytes.get(index + 1) == Some(&b'E') {
            index += 2;
            continue;
        }
        if bytes.get(index) == Some(&b'\\')
            && bytes.get(index + 1) == Some(&b'Q')
            && bytes.get(index + 2) == Some(&b'\\')
            && bytes.get(index + 3) == Some(&b'E')
        {
            index += 4;
            continue;
        }
        return index;
    }
}

/// The index of the `]` that closes the class opened at `start`, or `None` when the text ends first.
///
/// It gives no verdict: the order and the ends of a range are the grammar's since release 1.1.117. It steps as the
/// class walk of 1.1.116 stepped, so that a parenthesis inside a class counts as no group for the capture list of a
/// scan-substring group: invisible items and a `^` at the opening, a `]` there as the first member, an escape or a
/// quote as one member, a POSIX class as one member, and after a `-` that opens a range the right end as one member,
/// a bracket token (`[:x:]`, `[.x.]`, `[=x=]`) included. `ignore_blanks` is the reading of a class nested in an
/// extended class under the default profile: a space and a tab are no member.
fn class_close(bytes: &[u8], start: usize, ignore_blanks: bool) -> Option<usize> {
    let mut index = skip_invisible_class_items(bytes, start + 1, ignore_blanks);
    if bytes.get(index) == Some(&b'^') {
        index = skip_invisible_class_items(bytes, index + 1, ignore_blanks);
    }
    // A member stands before `index`, so a `-` here may open a range.
    let mut after_member = false;
    if bytes.get(index) == Some(&b']') {
        after_member = true;
        index += 1;
    }
    while index < bytes.len() {
        if bytes[index] == b']' {
            return Some(index);
        }
        if bytes[index] == b'-'
            && after_member
            && bytes.get(index + 1) != Some(&b']')
            && !dash_is_trailing_literal(bytes, index)
        {
            index = step_over_range_end(bytes, index + 1, ignore_blanks)?;
            after_member = false;
            continue;
        }
        if bytes[index] == b'['
            && bytes.get(index + 1) == Some(&b':')
            && let Some(after_posix_class) = scan_posix_class(bytes, index)
        {
            index = after_posix_class;
            after_member = true;
            continue;
        }
        let (is_member, after) = step_over_class_item(bytes, index, ignore_blanks)?;
        index = after;
        after_member |= is_member;
    }
    None
}

/// One item of a class at `index`: whether it is a member (a blank that means nothing, `\E` and an empty quote are
/// not) and the index after it. `None` when the text ends inside it.
fn step_over_class_item(bytes: &[u8], index: usize, ignore_blanks: bool) -> Option<(bool, usize)> {
    let byte = *bytes.get(index)?;
    if ignore_blanks && matches!(byte, b' ' | b'\t') {
        return Some((false, index + 1));
    }
    if byte != b'\\' {
        return Some((true, index + 1));
    }
    match *bytes.get(index + 1)? {
        b'Q' => Some(step_over_class_quote(bytes, index)),
        b'E' => Some((false, index + 2)),
        _ => Some((true, skip_regex_escape(bytes, index))),
    }
}

/// The right end of a range, from the index after its `-`: the first member there, a bracket token included. The
/// index after it; the index of the closing bracket or of the text's end when no member stands before it.
fn step_over_range_end(bytes: &[u8], mut index: usize, ignore_blanks: bool) -> Option<usize> {
    while index < bytes.len() && bytes[index] != b']' {
        if let Some(after_token) = scan_class_bracket_token(bytes, index) {
            return Some(after_token);
        }
        let (is_member, after) = step_over_class_item(bytes, index, ignore_blanks)?;
        if is_member || after <= index {
            return Some(after);
        }
        index = after;
    }
    Some(index)
}

/// `\Q…\E` in a class, from its backslash: whether it holds a character, and the index after its `\E` (the text's end
/// when the quote never closes).
fn step_over_class_quote(bytes: &[u8], start: usize) -> (bool, usize) {
    let mut index = start.saturating_add(2).min(bytes.len());
    let mut holds_a_character = false;
    while index + 1 < bytes.len() {
        if bytes[index] == b'\\' && bytes[index + 1] == b'E' {
            return (holds_a_character, index + 2);
        }
        holds_a_character = true;
        index += 1;
    }
    (holds_a_character, bytes.len())
}

fn dash_is_trailing_literal(bytes: &[u8], dash_index: usize) -> bool {
    let mut index = dash_index + 1;
    loop {
        while matches!(bytes.get(index), Some(b' ' | b'\t')) {
            index += 1;
        }
        if bytes.get(index) == Some(&b'\\') && bytes.get(index + 1) == Some(&b'Q') {
            let (holds_a_character, after_quote) = step_over_class_quote(bytes, index);
            if !holds_a_character {
                index = after_quote;
                continue;
            }
        }
        if bytes.get(index) == Some(&b'\\') && bytes.get(index + 1) == Some(&b'E') {
            index += 2;
            continue;
        }
        break;
    }
    bytes.get(index) == Some(&b']')
}

/// `REGEX-PCRE2-FIDELITY.4.5.a`: recognize a `[`-introduced POSIX bracket token — `[:name:]` (posix
/// class), `[.coll.]` (collating element), or `[=equiv=]` (equivalence class) — as a class-range
/// endpoint. Returns the index past the closing `X]` (`:]`/`.]`/`=]`) if `index` starts such a token,
/// else `None` (a bare `[` is the literal code point `0x5B`). All three are NON-LITERAL range endpoints
/// (PCRE2 err 150). Scanning to the first matching `X]` mirrors `scan_posix_class`'s recognition span.
///
/// Formerly this site held `dash_starts_alt_extended_class_operator`, which suppressed range detection
/// whenever the char after `-` was `[` or `||`. That guard belongs to PCRE2's ALTERNATE extended-class
/// syntax `(?[...])`, but `scan_char_class` is handed a CLASS only (the pattern reader, `PatternItems`, steps
/// over the syntax of an extended class itself and hands over each class nested in it), where `-[` / `-||` is
/// ALWAYS a range — so the guard was unconditionally mis-applied and accepted invalid ranges
/// (`[a-[b]]` descending, `[x-[:alpha:]]` nonliteral, `[~-||]` descending). The guard is removed from
/// both range branches; a `[`-token right endpoint now classifies NON-LITERAL and a bare `[` a literal.
fn scan_class_bracket_token(bytes: &[u8], index: usize) -> Option<usize> {
    let kind = match (bytes.get(index), bytes.get(index + 1)) {
        (Some(b'['), Some(&k @ (b':' | b'.' | b'='))) => k,
        _ => return None,
    };
    let mut cursor = index + 2;
    while cursor + 1 < bytes.len() {
        if bytes[cursor] == kind && bytes[cursor + 1] == b']' {
            return Some(cursor + 2);
        }
        cursor += 1;
    }
    None
}

/// `REGEX-PCRE2-FIDELITY.4.6` (`PGEN-REGEX-PCRE2-0024`): POSIX class NAME validity is now
/// GRAMMAR-owned (`grammars/regex.ebnf` — the `class_member_literal` / `class_member_literal_nocaret`
/// guard rejects a `[:...:]` token whose name is not one of the 14 valid POSIX names). This helper
/// is now a pure structural SPAN scanner: it recognizes a `[:...:]` posix token (any name) so
/// `scan_char_class` can mark it a NON-LITERAL range endpoint — the `[[:alpha:]-z]` / `[a-[:alpha:]]`
/// invalid-range check, owned by `.4.5`. It never rejects a name; an unknown name is caught earlier
/// at the grammar layer, so by the time this pass runs every accepted `[:...:]` span has a valid name.
///
/// `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, part 3 (release 1.1.108, ledger `REGEX-0117`): the span is PCRE2's own
/// (`check_posix_syntax`, `src/pcre2_compile.c` of 10.47, line 2506), as the grammar's `class_posix_token_tail` reads it.
/// From the character after `[:`, while two bytes are left: a backslash before `]` or before a backslash skips both; a
/// `]`, or a `[` followed by `:`, means this `[` begins no POSIX token; `:]` ends the token. Through 1.1.107 the scan ran
/// to the first `:]` across anything, so in `[[:\\](?'abc')[a:]` it took the token to end in the next class.
fn scan_posix_class(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 2;
    while index + 1 < bytes.len() {
        match (bytes[index], bytes[index + 1]) {
            (b'\\', b']') | (b'\\', b'\\') => index += 2,
            (b']', _) | (b'[', b':') => return None,
            (b':', b']') => return Some(index + 2),
            _ => index += 1,
        }
    }
    None
}

/// Whether the pattern holds `\x{` or `\o{` at all, read from its bytes in one pass. A pattern that holds neither is
/// not walked for the width of a class escape.
fn holds_a_braced_value(bytes: &[u8]) -> bool {
    bytes
        .windows(3)
        .any(|window| window[0] == b'\\' && matches!(window[1], b'x' | b'o') && window[2] == b'{')
}

/// A braced hex or octal escape that is a member of a bracket class and whose value does not fit 32 bits:
/// `[\x{100000000}]`, `[\o{40000000000}]`, `(?[[\x{100000000}]])`. No PCRE2 library compiles one, in any mode (error
/// 134). The class walk of release 1.1.116 refused it as it decoded the member, under both profiles; that walk left
/// with release 1.1.117 and this refusal stayed. Since release 1.1.118 the grammar bounds the value under the default
/// profile wherever the escape stands (ledger `REGEX-0129`), and the caller asks this walk under `relaxed` alone.
/// There such an escape stays accepted outside a class and as a direct member of an extended class, as in every
/// release before. The text of a quote `\Q…\E` is not read.
fn find_class_escape_wider_than_32_bits(
    input: &str,
    blanks: NestedClassBlanks,
) -> Option<RegexCompileValidationError> {
    let bytes = input.as_bytes();
    let mut items = PatternItems::new(bytes, 0, bytes.len(), blanks);
    while let Some(item) = items.next_item() {
        if item.kind != PatternItemKind::Class {
            continue;
        }
        let class_end = items.index;
        let mut index = item.start + 1;
        while index + 1 < class_end {
            if bytes[index] != b'\\' {
                index += 1;
                continue;
            }
            if bytes[index + 1] == b'Q' {
                index = step_over_class_quote(bytes, index).1;
                continue;
            }
            let after_escape = skip_regex_escape(bytes, index);
            if braced_value_exceeds_32_bits(bytes, index, after_escape) {
                return Some(RegexCompileValidationError::new(
                    index,
                    "a braced hex or octal escape in a character class has a value above 32 bits",
                ));
            }
            index = after_escape.max(index + 1);
        }
    }
    None
}

/// Whether the escape at `index`, which ends before `after_escape`, is `\x{…}` or `\o{…}` with digits of its radix
/// alone between the braces (a blank at either edge left out) and a value that does not fit 32 bits.
fn braced_value_exceeds_32_bits(bytes: &[u8], index: usize, after_escape: usize) -> bool {
    let radix = match bytes.get(index + 1) {
        Some(b'x') => 16,
        Some(b'o') => 8,
        _ => return false,
    };
    if bytes.get(index + 2) != Some(&b'{')
        || after_escape <= index + 4
        || after_escape > bytes.len()
    {
        return false;
    }
    let Ok(digits) = std::str::from_utf8(&bytes[index + 3..after_escape - 1]) else {
        return false;
    };
    let digits = digits.trim();
    !digits.is_empty()
        && digits.chars().all(|digit| digit.is_digit(radix))
        && u32::from_str_radix(digits, radix).is_err()
}

fn find_invalid_scan_substring_capture_list(
    input: &str,
    blanks: NestedClassBlanks,
) -> Option<RegexCompileValidationError> {
    let bytes = input.as_bytes();
    let full_inventory = capture_inventory_before(bytes, bytes.len(), blanks);
    let mut items = PatternItems::new(bytes, 0, bytes.len(), blanks);

    while let Some(item) = items.next_item() {
        if item.kind != PatternItemKind::Byte || bytes[item.start] != b'(' {
            continue;
        }
        let Some(list_start) = scan_substring_capture_list_start(bytes, item.start) else {
            continue;
        };
        let Some(list_end) = find_matching_group_end(bytes, list_start, blanks) else {
            continue;
        };
        let prior_inventory = capture_inventory_before(bytes, item.start, blanks);
        if let Some(error) = validate_scan_substring_capture_refs(
            bytes,
            list_start + 1,
            list_end,
            &prior_inventory,
            &full_inventory,
        ) {
            return Some(error);
        }
        items.jump_to(list_end + 1);
    }

    None
}

/// Whether the pattern holds the opening of a scan-substring group with a capture list, read from its bytes in one
/// pass. A pattern that holds none is not walked: the validator has nothing else to judge. The pass reads bytes, not
/// items: it may answer yes for such an opening in a comment or in a class, and the walk then finds nothing.
fn holds_a_scan_substring_capture_list(bytes: &[u8]) -> bool {
    bytes.iter().enumerate().any(|(index, byte)| {
        *byte == b'(' && scan_substring_capture_list_start(bytes, index).is_some()
    })
}

fn scan_substring_capture_list_start(bytes: &[u8], index: usize) -> Option<usize> {
    for prefix in [b"(*scs:".as_slice(), b"(*scan_substring:".as_slice()] {
        if bytes.get(index..index + prefix.len()) == Some(prefix) {
            let list_start = index + prefix.len();
            return (bytes.get(list_start) == Some(&b'(')).then_some(list_start);
        }
    }
    None
}

// REGEX-PCRE2-FIDELITY.4.7: the `names` inventory was removed — named scan-substring
// capture references (`(*scs:(<name>))` / `(*scs:('name'))`) are now GRAMMAR-owned (a
// whole-input `phase: final` gate on `scs_capture_name` against `regex_defined_capture_name`),
// so this validator only resolves the NUMERIC references still pending migration. The
// remaining `+N` forward-relative upper-bound is `.4.7.c` (needs a forward/suffix-count
// primitive); absolute + `-N` land in `.4.7.b`.
#[derive(Default)]
struct CaptureInventory {
    count: usize,
}

fn capture_inventory_before(
    bytes: &[u8],
    end: usize,
    blanks: NestedClassBlanks,
) -> CaptureInventory {
    let mut inventory = CaptureInventory::default();
    let mut items = PatternItems::new(bytes, 0, end, blanks);

    // Only a parenthesis of pattern text opens a group: one in a comment, a verb's name, a callout's string, a class
    // or an extended class is no `Byte` item (ledger `REGEX-0139`).
    while let Some(item) = items.next_item() {
        if item.kind != PatternItemKind::Byte || bytes[item.start] != b'(' {
            continue;
        }
        match bytes.get(item.start + 1) {
            // REGEX-PCRE2-FIDELITY.4.7: named groups ARE capturing and are counted; the name itself is no longer
            // recorded — the named-reference check moved to the grammar.
            Some(b'?') => {
                if capture_name_at(bytes, item.start).is_some() {
                    inventory.count += 1;
                }
            }
            // `(*scs:(1,2)…)`: the list's parenthesis opens no group.
            Some(b'*') => {
                if let Some(list_start) = scan_substring_capture_list_start(bytes, item.start)
                    && let Some(list_end) = find_matching_group_end(bytes, list_start, blanks)
                {
                    items.jump_to(list_end + 1);
                }
            }
            _ => inventory.count += 1,
        }
    }

    inventory
}

fn capture_name_at(bytes: &[u8], group_start: usize) -> Option<(&str, usize)> {
    if bytes.get(group_start + 2) == Some(&b'<') {
        if matches!(
            bytes.get(group_start + 3),
            Some(b'=') | Some(b'!') | Some(b'*')
        ) {
            return None;
        }
        let name_start = group_start + 3;
        let name_end = bytes[name_start..]
            .iter()
            .position(|byte| *byte == b'>')
            .map(|offset| name_start + offset)?;
        return std::str::from_utf8(&bytes[name_start..name_end])
            .ok()
            .map(|name| (name, name_end + 1));
    }

    if bytes.get(group_start + 2) == Some(&b'\'') {
        let name_start = group_start + 3;
        let name_end = bytes[name_start..]
            .iter()
            .position(|byte| *byte == b'\'')
            .map(|offset| name_start + offset)?;
        return std::str::from_utf8(&bytes[name_start..name_end])
            .ok()
            .map(|name| (name, name_end + 1));
    }

    if bytes.get(group_start + 2) == Some(&b'P') && bytes.get(group_start + 3) == Some(&b'<') {
        let name_start = group_start + 4;
        let name_end = bytes[name_start..]
            .iter()
            .position(|byte| *byte == b'>')
            .map(|offset| name_start + offset)?;
        return std::str::from_utf8(&bytes[name_start..name_end])
            .ok()
            .map(|name| (name, name_end + 1));
    }

    None
}

fn validate_scan_substring_capture_refs(
    bytes: &[u8],
    start: usize,
    end: usize,
    prior_inventory: &CaptureInventory,
    full_inventory: &CaptureInventory,
) -> Option<RegexCompileValidationError> {
    let raw = std::str::from_utf8(&bytes[start..end]).ok()?;
    for item in raw.split(',').map(str::trim) {
        if item.is_empty() {
            continue;
        }
        // REGEX-PCRE2-FIDELITY.4.7: NAMED references (`<name>` / `'name'`) are now
        // rejected at the GRAMMAR (a `phase: final` gate on `scs_capture_name`), so
        // they never reach this validator on a defined name and fall through here to
        // the numeric parse below, which fails to parse them and skips (no error).

        let is_relative_reference = item.starts_with('+') || item.starts_with('-');
        let numeric_reference = item
            .strip_prefix('+')
            .or_else(|| item.strip_prefix('-'))
            .unwrap_or(item);
        let Ok(reference) = numeric_reference.parse::<usize>() else {
            continue;
        };

        // REGEX-PCRE2-FIDELITY.4.7.b (ledger `REGEX-0113`): a RELATIVE reference of value zero
        // (`+0` / `-0`, including leading-zero forms like `+00` / `-000`) is PCRE2 err 126 ("a
        // relative value of zero is not allowed"). The released validator ACCEPTED these
        // accepts-invalid: `+0` resolved to `prior_count` and `-0` to `prior_count + 1`, both in
        // range. Reject them up front. (An ABSOLUTE `0` / `00` already rejects below because its
        // `resolved_reference` is 0.) The grammar migration of the numeric refs is deferred to
        // `.4.7.c` — a sign-split creates scs-specific `+N` / `-N` rules the generator cannot
        // witness soundly (forward `+N` needs the blocked forward/suffix-count primitive), so the
        // numeric refs stay validator-owned for now (this is the surgical correctness fix only).
        if is_relative_reference && reference == 0 {
            return Some(RegexCompileValidationError::new(
                start,
                "scan_substring capture list references an unavailable capture",
            ));
        }

        let resolved_reference = if item.starts_with('+') {
            prior_inventory.count.saturating_add(reference)
        } else if item.starts_with('-') {
            if reference > prior_inventory.count {
                0
            } else {
                prior_inventory.count + 1 - reference
            }
        } else {
            reference
        };

        if resolved_reference == 0 || resolved_reference > full_inventory.count {
            return Some(RegexCompileValidationError::new(
                start,
                "scan_substring capture list references an unavailable capture",
            ));
        }
    }

    None
}

// REGEX-PCRE2-FIDELITY.3.20: the `quantifier_starts_at` helper was removed with the quantified-verb
// checks it fed (only `(*ACCEPT)` may be quantified is grammar-owned now — the non-quantifiable
// `directive_verb_nonquant` piece branch). `is_pcre2_verb_name` / `find_star_verb_end` stay — still
// used by `star_directive_group_end_at` for the lookbehind walk.

fn find_matching_group_end(bytes: &[u8], start: usize, blanks: NestedClassBlanks) -> Option<usize> {
    let mut depth = 1usize;
    let mut items = PatternItems::new(bytes, start + 1, bytes.len(), blanks);
    while let Some(item) = items.next_item() {
        if item.kind != PatternItemKind::Byte {
            continue;
        }
        match bytes[item.start] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(item.start);
                }
            }
            _ => {}
        }
    }
    None
}

fn star_directive_group_end_at(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start) != Some(&b'(') || bytes.get(start + 1) != Some(&b'*') {
        return None;
    }

    let name_start = start + 2;
    let mut cursor = name_start;
    while let Some(byte) = bytes.get(cursor).copied() {
        if matches!(byte, b':' | b')' | b'=') {
            break;
        }
        cursor += 1;
    }

    let delimiter = bytes.get(cursor).copied()?;
    let name = std::str::from_utf8(&bytes[name_start..cursor]).ok()?;

    if is_non_verb_star_group_name(name) {
        return None;
    }

    if name.is_empty() {
        return (delimiter == b':').then(|| find_star_verb_end(bytes, start))?;
    }

    if is_pcre2_start_option_name(name) || is_pcre2_verb_name(name) {
        return find_star_verb_end(bytes, start);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::{
        RegexProfileReading, validate_regex_compile_contract, validate_regex_compile_contract_as,
    };

    // REGEX-PCRE2-FIDELITY.3.1 (PGEN-REGEX-PCRE2-0006): the `\i \F \l \L \u \U` unsupported-escape
    // rejection has MOVED OUT of this validator INTO `grammars/regex.ebnf` (the strict variants of
    // `simple_escape`/`class_simple_escape`/`class_range_literal_escape_letter` reject them in the
    // default `pcre2` profile; `relaxed` re-admits them). The former `rejects_invalid_escape_i` /
    // `rejects_pcre_unsupported_perl_escapes` validator unit tests were removed accordingly. The
    // behaviour is now proven by the GRAMMAR parse path and the `pcre2test` oracle
    // (`regex_pcre2_compile_oracle_gate`) — the EBNF is the single source of truth
    // ([[project_ebnf_is_single_source_of_truth]]).

    // REGEX-PCRE2-FIDELITY.4.1: the bare Unicode-property-escape acceptance rule has
    // MOVED OUT of this validator INTO `grammars/regex.ebnf` — `\p` / `\P` are whole-letter
    // lookaheads on `simple_escape` / `class_simple_escape_{strict,relaxed}` (and dropped
    // from the `simple_escape_letter_strict` positive set), so a valid one-letter category
    // or `{name}` form parses while `\pA` / `\P_` / `\p`@EOF / `[\pA]` hard-REJECT at the
    // grammar layer. The former `allows_short_unicode_property_escapes` /
    // `rejects_invalid_short_unicode_property_escapes` validator unit tests were removed
    // accordingly; the behaviour is now proven by the GRAMMAR parse path and the `pcre2test`
    // oracle (`regex_pcre2_compile_oracle_gate`) — the EBNF is the single source of truth.

    // REGEX-PCRE2-FIDELITY.4.3: `rejects_invalid_counted_quantifier_order` (`x{5,4}`),
    // `rejects_tab_spaced_counted_quantifier_order` (`a{\t5\t,\t2\t}`), and
    // `allows_newline_brace_as_literal_not_order_violation` (`a{\n5,2\n}`) were removed — the
    // counted-quantifier min>max ORDER reject (err 104) is now GRAMMAR-owned (`grammars/regex.ebnf`
    // `counted_quantifier_range` gated by the RULE-SPAN `value_compare` `@predicate`), and
    // `find_invalid_counted_quantifier` + `validate_counted_quantifier_body` are deleted. The parity
    // pin `regex_counted_quantifier_order_rejects_at_the_grammar_layer_pcre2_faithfully` in
    // `parser_registry.rs` proves the whole parse path still rejects out-of-order bounds (including
    // the tab-spaced form) and accepts the literal newline-brace form.

    // REGEX-PCRE2-FIDELITY.4.4: `rejects_invalid_class_escape` (`[\B]`),
    // `rejects_keep_out_escape_in_character_class` (`[\K]`), and
    // `rejects_not_newline_escape_in_character_class` (`a[\NB]c`) were removed — the
    // escape-in-class rejects are now GRAMMAR-owned (`grammars/regex.ebnf`), and the parity
    // pin `regex_class_escapes_reject_at_the_grammar_layer_pcre2_faithfully` in
    // `parser_registry.rs` proves the whole parse path still rejects them.

    // REGEX-PCRE2-FIDELITY.4.5.a: `allows_alt_extended_class_dash_operators_after_shorthand_escape`
    // (`[\d-[z]]` / `[\d-||z]` "should not be treated as a range") was DELETED — it encoded the
    // accepts-invalid behavior of the removed `dash_starts_alt_extended_class_operator` guard. Both
    // patterns are a range with a NON-LITERAL left endpoint (`\d`) to a `[` / `||` right endpoint, which
    // `pcre2test` 10.47 rejects with err 150 "invalid range in character class". They are now correctly
    // rejected and pinned in `rejects_bracket_token_class_range_endpoints` and in the parser_registry
    // parity pin `regex_class_range_bracket_endpoint_rejects_pcre2_faithfully`.

    // REGEX-PCRE2-FIDELITY.4.10 (PGEN-REGEX-PCRE2-0038): the `\K`-in-lookaround reject
    // (`find_invalid_keep_out_escape_in_lookaround`, previously tested here by
    // `rejects_keep_out_escape_in_lookaround` / `allows_keep_out_escape_outside_lookaround`)
    // MIGRATED to the GRAMMAR layer and its standalone validator implementation was DELETED
    // (each lookaround opens a `lookaround` scope; the extracted `keep_out` rule carries
    // `@predicate not_in_scope_kind(lookaround)`). The grammar-layer verdict — every
    // lookaround form + nested cases REJECT, `\K` elsewhere ACCEPT, all oracle-verified
    // against `pcre2test` 10.47 — is now proven by the certified interpreter in the permanent
    // test `rust/tests/regex_keep_out_in_lookaround_grammar_migration.rs`. `\Kword` and other
    // out-of-lookaround forms remain accepted (the validator never rejected them and the
    // grammar accepts them).

    // REGEX-PCRE2-FIDELITY.4.6 (PGEN-REGEX-PCRE2-0024): the POSIX class NAME-validity rejects
    // (`rejects_unknown_posix_character_class_name` on `[[:foo:]]` and
    // `rejects_mixed_pcre2_posix_word_boundary_alias` on `[a[:<:]]`) moved to the GRAMMAR layer
    // (`grammars/regex.ebnf` `class_member_literal` guard); the validator no longer owns them.
    // The full accept/reject matrix is now pinned end-to-end through the generated parser by
    // `parser_registry::tests::regex_posix_class_names_reject_at_the_grammar_layer_pcre2_faithfully`.
    // The two ACCEPT tests below stay: the validator's `scan_posix_class` recognition + the
    // `[[:<:]]`/`[[:>:]]` word-boundary alias skip are still validator-owned (range analysis, `.4.5`).

    // REGEX-PCRE2-FIDELITY.4.8: the former `rejects_mid_pattern_pcre2_start_option` test was
    // DELETED with the validator's position check (`find_invalid_verb_construct` +
    // `is_start_option_position`). The start-option POSITION rule is now grammar-owned (the
    // structural entry chain — start options derive ONLY off `entry_concatenation`), so
    // `a(*CR)b` / `a(*LIMIT_HEAP=500)` / `(*FAIL)(*LIMIT_HEAP=5)a` reject at the grammar layer,
    // proven by the interpreter migration test `regex_start_option_position_grammar_migration`.
    // The validator no longer inspects start-option position at all.

    #[test]
    fn rejects_scan_substring_unknown_capture_refs() {
        // REGEX-PCRE2-FIDELITY.4.7: the NAMED cases (`(*scs:(<name>)a|b)`,
        // `()()(*scs:(1,2,'XYZ'))`) moved to the grammar-layer test
        // `parser_registry::tests::regex_scan_substring_named_refs_reject_at_the_grammar_layer`
        // — the validator no longer checks named references, so it would return Ok on
        // them here. These pure-NUMERIC cases stay validator-owned until `.4.7.c`.
        for input in ["(*scs:(1)a|b)", "(*scs:(0)a)", "()(*scs:(1,2))"] {
            let error = validate_regex_compile_contract(input)
                .expect_err("must reject unavailable scan_substring capture");
            assert!(error.message.contains("scan_substring"));
        }
    }

    #[test]
    fn rejects_scan_substring_relative_zero_capture_refs() {
        // REGEX-PCRE2-FIDELITY.4.7.b (ledger `REGEX-0113`): a RELATIVE reference of value zero
        // (`+0`/`-0`, incl. leading-zero forms) is PCRE2 err 126 ("a relative value of zero is
        // not allowed"). The released validator ACCEPTED-INVALID these (`+0` → prior_count, `-0`
        // → prior_count+1, both in range). `()` supplies a prior group so the OLD resolve landed
        // in range (isolating the fix from the plain out-of-range path). Mixed lists reject on the
        // zero item. Absolute `0`/`00` already rejected pre-fix (`resolved == 0`).
        // `+0` resolves to prior_count (in range with 1 prior group); `-0` to prior_count+1 (needs
        // a TRAILING group to have been OLD-accepted rather than rejected as out-of-range).
        for input in [
            "()(*scs:(+0)a)",
            "()(*scs:(-0)a)()",
            "()(*scs:(+00)a)",
            "()(*scs:(-00)a)()",
            "()(*scs:(1,+0)a)",
        ] {
            let error = validate_regex_compile_contract(input)
                .expect_err("a relative-zero scan_substring reference must reject (PCRE2 err 126)");
            assert!(error.message.contains("scan_substring"));
        }
    }

    #[test]
    fn allows_scan_substring_known_capture_refs() {
        validate_regex_compile_contract("(?<name>a)(*scs:(1,<name>)b)")
            .expect("scan_substring may reference already declared captures");
    }

    #[test]
    fn allows_scan_substring_forward_capture_refs() {
        for input in [
            "(*scs:(1)a)(a)|x",
            "(*scs:(1)a)?(a)",
            "(*scs:(1)a)??(a)",
            "(*scs:(<GOOD_NAME>)a)(?<GOOD_NAME>a)",
            "f(?:(*scs:(+1,+2)(?<=(.)))|()){16}",
        ] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

    // REGEX-PCRE2-FIDELITY.4.2: `allows_unicode_capture_names_and_named_backreferences`,
    // `rejects_malformed_named_backreference_escapes`, and `rejects_capture_names_beyond_pcre2_limit`
    // were DELETED — `\k` shape + NAME charset + NAME length ≤ 128 are now grammar-owned (see the
    // migration note on `validate_regex_compile_contract`). The grammar-layer replacement is
    // `parser_registry::tests::regex_named_names_reject_at_the_grammar_layer_pcre2_faithfully`.

    // Release 1.1.116: one reader of a pattern's items for every walk (ledger `REGEX-0138`, `REGEX-0139`, `REGEX-0142`);
    // one walk is left since release 1.1.117.
    // Every verdict below is `pcre2test` 10.47's, measured on 2026-12-07 (the lists under
    // `docs/tasks/artifacts/regex_pcre2_fidelity/validator_walks/`). A pattern that the grammar refuses before this
    // validator runs is not listed.

    fn accepted(inputs: &[&str]) {
        for input in inputs {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|error| panic!("{input:?} is valid for PCRE2: {error:?}"));
        }
    }

    fn refused(inputs: &[&str], message: &str) {
        for input in inputs {
            let error = validate_regex_compile_contract(input)
                .expect_err(&format!("{input:?} is refused by PCRE2"));
            assert!(error.message.contains(message), "{input:?}: {error:?}");
        }
    }

    #[test]
    fn only_a_parenthesis_of_pattern_text_opens_a_group() {
        refused(
            &[
                r#"(?C"(")(*scs:(1)a)"#,
                r#"(?C"()")(a)(*scs:(2)b)"#,
                "(?[ ( [a] ) ])(*scs:(1)a)",
                "(a)(?[ ( [b] ) ])(*scs:(2)a)",
            ],
            "scan_substring",
        );
        accepted(&[
            r#"(?C"()")(a)(*scs:(1)b)"#,
            "(a)(*scs:(1)a)",
            "(?<n>a)(*scs:(1)a)",
            "(?[ [)] ])(a)(*scs:(1)b)",
        ]);
    }

    // Release 1.1.117: the class check and the lookbehind check left this validator for `grammars/regex.ebnf`, and their
    // unit tests left with them (`rejects_descending_class_range`, `rejects_nonliteral_class_range_endpoints`,
    // `rejects_unbounded_variable_length_lookbehind`, `a_blank_means_nothing_in_a_class_nested_in_an_extended_class`,
    // `a_walk_is_skipped_only_where_it_would_judge_nothing` and the others of the two walks, with the tests that only
    // asserted that this validator lets a pattern pass). Every pattern they held is read through the whole parser, under
    // both profiles and against the verdict of `pcre2test` 10.47, by
    // `parser_registry::tests::regex_patterns_of_the_removed_validator_checks_are_judged_by_the_grammar` and by the
    // lock tests over the tracked lists (`regex_class_lists_are_read_as_pcre2_reads_them`).

    /// The validator lets these pass. What PCRE2 says of them is the grammar's to say.
    fn passes_this_validator(inputs: &[&str]) {
        for input in inputs {
            validate_regex_compile_contract(input).unwrap_or_else(|error| {
                panic!("{input:?} is not this validator's to refuse: {error:?}")
            });
        }
    }

    #[test]
    fn what_the_two_removed_walks_refused_is_not_judged_here() {
        // What the two removed walks refused is the grammar's to refuse now: this validator lets it pass.
        passes_this_validator(&[
            "",
            "a",
            "[z-a]",
            r"[a-\d]",
            "(?[[z - a]])",
            "(?<=a*)b",
            "(?<!a+)b",
            "[(*scs:(9)a)]",
            "(?x)a # [b\n c",
        ]);
        let holds = super::holds_a_scan_substring_capture_list;
        assert!(
            holds(b"(*scs:(1)a)") && holds(b"(*scan_substring:(1)a)") && holds(b"a(b)(*scs:(1)c)")
        );
        assert!(!holds(b"") && !holds(b"a(b)c") && !holds(b"(*scs:a)") && !holds(b"(*sc:(1)a)"));
    }

    #[test]
    fn a_class_escape_wider_than_32_bits_is_refused_as_release_1_1_116_refused_it() {
        // `pcre2test` 10.47 refuses each with its error 134, under default options and in UTF mode.
        for input in [
            r"[\x{100000000}]",
            r"[\o{40000000000}]",
            r"[\o{77777777777}]",
            r"[a\o{77777777777}]",
            r"[^\x{100000000}]",
            r"[\x{ 100000000 }]",
            r"(?[[\x{100000000}]])",
            r"[[:alpha:]\x{100000000}]",
            r"a[b]c[\x{FFFFFFFFF}]",
        ] {
            let error = validate_regex_compile_contract_as(input, RegexProfileReading::RELAXED)
                .expect_err("a value above 32 bits in a class is refused under `relaxed`");
            assert!(
                error.message.contains("above 32 bits"),
                "{input:?}: {error:?}"
            );
            // Under the default profile the grammar refuses the text before this validator is asked.
            validate_regex_compile_contract_as(input, RegexProfileReading::PCRE2)
                .expect("the default profile's grammar holds the bound, not this validator");
        }
        // A value that fits, a quote, text that is no pattern, and the places where the escape is no member of a
        // bracket class pass this validator (under the default profile the grammar refuses the last three lines).
        passes_this_validator(&[
            r"[\x{FFFFFFFF}]",
            r"[\x{0000000041}]",
            r"[\o{00000000000101}]",
            r"[\x{41}-\x{5A}]",
            r"[\Q\x{100000000}\E]",
            r"(?#[\x{100000000}])a",
            r"\x{100000000}",
            r"\o{40000000000}",
            r"(?[\x{100000000}])",
        ]);
        let holds = super::holds_a_braced_value;
        assert!(
            holds(br"\x{1}")
                && holds(br"a[\o{7}]")
                && !holds(br"\x41")
                && !holds(b"x{1}")
                && !holds(b"")
        );
    }

    #[test]
    fn a_parenthesis_in_a_class_opens_no_group_for_the_capture_list() {
        // A class is one item whatever it holds, a quote or a POSIX class included (`pcre2test` 10.47 compiles the
        // first list and answers error 115 on the second, read on 2026-12-08).
        accepted(&[
            "[]()](a)(*scs:(1)b)",
            "[(](a)(*scs:(1)b)",
            r"[\Q(\E](a)(*scs:(1)b)",
            "[[:alpha:](](a)(*scs:(1)b)",
            "(?[ [)] ])(a)(*scs:(1)b)",
        ]);
        // A class that the grammar refuses for its range is still one item here: its parenthesis opens no group.
        passes_this_validator(&["[z-a(](a)(*scs:(1)b)", r"[a-\d(](a)(*scs:(1)b)"]);
        refused(
            &[
                "[]()](*scs:(1)a)",
                "[(](*scs:(1)a)",
                r"[\Q(\E](*scs:(1)a)",
                "[[:alpha:](](*scs:(1)a)",
                "(?[ ( [a] ) ])(*scs:(1)a)",
            ],
            "scan_substring",
        );
    }

    #[test]
    fn both_profiles_refuse_a_capture_that_does_not_exist() {
        for text in [
            r#"(?C"(")(*scs:(1)a)"#,
            "[]()](*scs:(1)a)",
            "(?[ ( [a] ) ])(*scs:(1)a)",
            "(*scs:(2)b)",
            "(a)(*scan_substring:(2)b)",
        ] {
            for reading in [RegexProfileReading::PCRE2, RegexProfileReading::RELAXED] {
                let error = validate_regex_compile_contract_as(text, reading)
                    .expect_err("refused under both profiles");
                assert!(
                    error.message.contains("scan_substring"),
                    "{text:?} under {reading:?}: {}",
                    error.message
                );
            }
        }
    }

    #[test]
    fn the_finder_returns_the_bracket_that_closes_a_class() {
        let close =
            |text: &str, ignore_blanks: bool| super::class_close(text.as_bytes(), 0, ignore_blanks);
        for (text, expected) in [
            ("[abc]", Some(4)),
            ("[]a]", Some(3)),
            ("[^]a]", Some(4)),
            (r"[a\]b]", Some(5)),
            ("[[:alpha:]]", Some(10)),
            ("[a-[:x:]]", Some(8)),
            (r"[\Q]\E]", Some(6)),
            (r"[\Qa", None),
            ("[z-a]", Some(4)),
            (r"[a-\d]", Some(5)),
            ("[a-]", Some(3)),
            ("[abc", None),
            ("[", None),
            (r"[\", None),
        ] {
            assert_eq!(close(text, false), expected, "{text:?}");
        }
        // A class nested in an extended class under the default profile: a blank is no member, so a `]` after a
        // leading blank is still the first member.
        assert_eq!(close("[ ]a]", true), Some(4));
        assert_eq!(close("[ ]a]", false), Some(2));
    }
}
