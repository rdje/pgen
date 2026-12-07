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
/// The validator runs after a parse that one profile's grammar accepted, and it reads a class as that grammar read
/// it. The two profiles differ in one place: a class nested in an extended class `(?[…])`. Under `pcre2` a space and
/// a tab mean nothing there, as in PCRE2. Under `relaxed` the extended class is the free run of release 1.1.108, where
/// a blank in a nested class is a member: `(?[[z - a]])` holds `z`, a range from a space to a space, and `a`, and
/// `relaxed` has accepted it since release 1.1.109. `relaxed` refuses nothing that the default profile accepts: a
/// pattern whose classes its own reading refuses is read once more as the default profile reads it.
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

/// What a pattern holds of the constructs that the walks below judge, read from its bytes in one pass before any
/// walk (release 1.1.116). A walk acts only where one of these byte sequences stands, so a pattern that holds none
/// is not walked for it. The pass reads bytes, not items: it may answer "holds" for a bracket in a comment or for
/// `(?<=` in a class, and the walk then finds nothing to judge. It never answers "holds none" where a walk would
/// act, because it asks each walk's own question at every parenthesis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct JudgedConstructs {
    /// `[`: a class, an extended class, `[[:<:]]`.
    class: bool,
    /// The opening of a scan-substring capture list.
    scan_substring: bool,
    /// One of `JUDGED_LOOKBEHIND_OPENERS`.
    lookbehind: bool,
}

fn judged_constructs(bytes: &[u8]) -> JudgedConstructs {
    let mut holds = JudgedConstructs::default();
    for (index, byte) in bytes.iter().enumerate() {
        match byte {
            b'[' => holds.class = true,
            b'(' => {
                holds.scan_substring |= scan_substring_capture_list_start(bytes, index).is_some();
                holds.lookbehind |=
                    group_body_start(bytes, index, JUDGED_LOOKBEHIND_OPENERS).is_some();
            }
            _ => {}
        }
    }
    holds
}

/// The reading under which every class of the pattern is in order: the profile's own, or, under `relaxed`, the
/// default profile's when its own refuses a class. One reading serves the whole pattern, so no pattern is accepted
/// that neither profile's reading accepts. `Err` is the refusal of the profile's own reading.
fn class_reading_that_accepts(
    input: &str,
    profile: RegexProfileReading,
) -> Result<NestedClassBlanks, RegexCompileValidationError> {
    if !profile.nested_class_blank_is_member {
        return match find_invalid_char_class_construct(input, NestedClassBlanks::Ignored) {
            Some(error) => Err(error),
            None => Ok(NestedClassBlanks::Ignored),
        };
    }
    let Some(error) = find_invalid_char_class_construct(input, NestedClassBlanks::Members) else {
        return Ok(NestedClassBlanks::Members);
    };
    match find_invalid_char_class_construct(input, NestedClassBlanks::Ignored) {
        Some(_) => Err(error),
        None => Ok(NestedClassBlanks::Ignored),
    }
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
    let holds = judged_constructs(input.as_bytes());
    // No `[`, no class: the reading is the profile's own, and no walk below meets a class.
    let blanks = if holds.class {
        class_reading_that_accepts(input, reading)?
    } else {
        reading.nested_class_blanks()
    };
    // REGEX-PCRE2-FIDELITY.3.13: the quantified-anchor check (`find_invalid_quantified_anchor`)
    // was MIGRATED into `grammars/regex.ebnf` — anchors are their own non-quantifiable `piece`
    // branch (`anchor !quantifier`), so `^*`/`$*` AND the previously-missed escape-anchor forms
    // (`\A*` `\b*` `\B?` `\G+` `\z*` `\Z*` `\K*`, err 109) now reject at the grammar layer.
    if holds.scan_substring
        && let Some(error) = find_invalid_scan_substring_capture_list(input, blanks)
    {
        return Err(error);
    }
    if holds.lookbehind
        && let Some(error) = find_unbounded_quantified_lookbehind(input, blanks)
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
    /// A bracket class from `[` to its `]`, judged by `scan_char_class` on the way.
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

    /// The next item; `Ok(None)` at the end; `Err` when a class is refused (the class walk reports it, and it runs
    /// first, so the other walks never meet one).
    #[inline(always)]
    fn next_item(&mut self) -> Result<Option<PatternItem>, RegexCompileValidationError> {
        let bytes = self.bytes;
        let start = self.index;
        if start >= self.limit {
            return Ok(None);
        }
        let (kind, end) = match bytes[start] {
            b'\\' => (PatternItemKind::Escape, skip_regex_escape(bytes, start)),
            b'[' if self.in_extended_class => (
                PatternItemKind::Class,
                scan_char_class(bytes, start, self.blanks == NestedClassBlanks::Ignored)? + 1,
            ),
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
                None => (
                    PatternItemKind::Class,
                    scan_char_class(bytes, start, false)? + 1,
                ),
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
        Ok(Some(PatternItem { kind, start }))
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

fn find_invalid_char_class_construct(
    input: &str,
    blanks: NestedClassBlanks,
) -> Option<RegexCompileValidationError> {
    let bytes = input.as_bytes();
    let mut items = PatternItems::new(bytes, 0, bytes.len(), blanks);
    loop {
        match items.next_item() {
            Ok(Some(_)) => {}
            Ok(None) => return None,
            Err(error) => return Some(error),
        }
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

#[derive(Clone, Copy)]
enum ClassAtomKind {
    Literal(u32),
    NonLiteral,
    ZeroWidth,
    /// `\N{…}` (ledger REGEX-0128, release 1.1.113): an atom this validator does not judge. Under the default profile
    /// `\N{U+hex}` is a code point and the GRAMMAR orders a range by it (`descending_class_range`, through the engine's
    /// reader of a character literal); `relaxed` reads the shorthand `\N` and the braces' text. This validator sees
    /// bytes and no profile. It used to read such an endpoint as the LETTER `N` (0x4E), so `[a-\N{U+7A}]` was
    /// "descending" and `[\N{U+41}-A]` too. A range with such an endpoint is the grammar's to accept or refuse.
    GrammarOwned,
}

impl ClassAtomKind {
    fn is_substantive(self) -> bool {
        !matches!(self, Self::ZeroWidth)
    }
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

/// `ignore_blanks` (ledger `REGEX-0138`, release 1.1.116): the class is nested in an extended class `(?[…])`, where
/// PCRE2 ignores an unescaped space and tab, so `(?[[a- z]])` holds the range from `a` to `z`. Through 1.1.115 the blank
/// was read as the range's end. Under the option `xx` PCRE2 does the same in an ordinary class; this validator sees
/// bytes and no option, and that reading is the grammar's to give (ledger `REGEX-0141`).
fn scan_char_class(
    bytes: &[u8],
    start: usize,
    ignore_blanks: bool,
) -> Result<usize, RegexCompileValidationError> {
    // The PCRE2 class-open model (`REGEX-PCRE2-FIDELITY.3.15`, grammar-aligned): invisible
    // items are skipped; the first non-invisible char may be the negation caret (invisibles
    // may follow it too); a `]` seen before any VISIBLE member is a LITERAL member (it can be
    // a range start — `[\E]-z]`). Class NON-EMPTINESS itself is grammar-owned now
    // (`class_body_nonempty*` / `class_negated_open`), so `]` in the member loop always closes.
    let mut index = start + 1;
    let mut previous_atom: Option<ClassAtomKind> = None;

    index = skip_invisible_class_items(bytes, index, ignore_blanks);
    if index < bytes.len() && bytes[index] == b'^' {
        index += 1;
        index = skip_invisible_class_items(bytes, index, ignore_blanks);
    }
    if index < bytes.len() && bytes[index] == b']' {
        previous_atom = Some(ClassAtomKind::Literal(b']' as u32));
        index += 1;
    }

    while index < bytes.len() {
        if bytes[index] == b']' {
            return Ok(index);
        }

        if bytes[index] == b'-'
            && bytes.get(index + 1) != Some(&b']')
            && !dash_is_trailing_literal(bytes, index)
            && let Some(left) = previous_atom
        {
            let (right, after_right) =
                read_substantive_class_atom(bytes, index + 1, ignore_blanks)?;
            let Some(right) = right else {
                return Err(RegexCompileValidationError::new(
                    index,
                    "invalid character class range is not accepted by the regex compile contract",
                ));
            };
            if matches!(left, ClassAtomKind::NonLiteral) {
                return Err(RegexCompileValidationError::new(
                    index,
                    "invalid character class range is not accepted by the regex compile contract",
                ));
            }
            if matches!(right, ClassAtomKind::NonLiteral) {
                return Err(RegexCompileValidationError::new(
                    index,
                    "invalid character class range is not accepted by the regex compile contract",
                ));
            }
            if let (ClassAtomKind::Literal(left), ClassAtomKind::Literal(right)) = (left, right)
                && left > right
            {
                return Err(RegexCompileValidationError::new(
                    index,
                    "descending character class range is not accepted by the regex compile contract",
                ));
            }
            index = after_right;
            previous_atom = None;
            continue;
        }

        if bytes[index] == b'['
            && bytes.get(index + 1) == Some(&b':')
            && let Some(after_posix_class) = scan_posix_class(bytes, index)
        {
            index = after_posix_class;
            previous_atom = Some(ClassAtomKind::NonLiteral);
            continue;
        }

        let (left_atom, after_left) = read_class_atom(bytes, index, ignore_blanks)?;
        if !left_atom.is_substantive() {
            index = after_left;
            continue;
        }
        if after_left < bytes.len()
            && bytes[after_left] == b'-'
            && bytes.get(after_left + 1) != Some(&b']')
            && !dash_is_trailing_literal(bytes, after_left)
        {
            let (right_atom, after_right) =
                read_substantive_class_atom(bytes, after_left + 1, ignore_blanks)?;
            let Some(right_atom) = right_atom else {
                return Err(RegexCompileValidationError::new(
                    after_left,
                    "invalid character class range is not accepted by the regex compile contract",
                ));
            };
            if matches!(left_atom, ClassAtomKind::NonLiteral)
                || matches!(right_atom, ClassAtomKind::NonLiteral)
            {
                return Err(RegexCompileValidationError::new(
                    after_left,
                    "invalid character class range is not accepted by the regex compile contract",
                ));
            }
            if let (ClassAtomKind::Literal(left), ClassAtomKind::Literal(right)) =
                (left_atom, right_atom)
                && left > right
            {
                return Err(RegexCompileValidationError::new(
                    after_left,
                    "descending character class range is not accepted by the regex compile contract",
                ));
            }
            index = after_right;
            previous_atom = None;
            continue;
        }

        index = after_left;
        previous_atom = Some(left_atom);
    }

    Err(RegexCompileValidationError::new(
        start,
        "unterminated character class",
    ))
}

fn read_class_atom(
    bytes: &[u8],
    index: usize,
    ignore_blanks: bool,
) -> Result<(ClassAtomKind, usize), RegexCompileValidationError> {
    if index >= bytes.len() {
        return Err(RegexCompileValidationError::new(
            index,
            "unterminated character class",
        ));
    }
    if ignore_blanks && matches!(bytes[index], b' ' | b'\t') {
        return Ok((ClassAtomKind::ZeroWidth, index + 1));
    }
    if bytes[index] == b'\\' {
        let next = *bytes.get(index + 1).ok_or_else(|| {
            RegexCompileValidationError::new(index, "unterminated escape in character class")
        })?;
        if next == b'Q' {
            return Ok(read_quoted_class_atom(bytes, index));
        }
        if next == b'E' {
            return Ok((ClassAtomKind::ZeroWidth, index + 2));
        }
        // REGEX-PCRE2-FIDELITY.4.4: the escape-in-class rejects (`\A \B \C \G \K \N`-unbraced
        // `\R \X \Z \z`) were MIGRATED into `grammars/regex.ebnf` — `class_escape_unit` drops
        // `single_byte_escape` (`\C`), `class_simple_escape_{strict,relaxed}` carry the guards
        // `!"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !( "N" !"{" )`, and the range path drops
        // `A`/`G`/`z` from `class_range_literal_escape_letter_strict`. Any class containing one of
        // these escapes is now grammar-rejected before this validator ever runs, so the checks
        // that lived here are dead post-migration and were removed. The EBNF is the single source
        // of truth ([[project_ebnf_is_single_source_of_truth]]).
        let after_escape = skip_regex_escape(bytes, index);
        if next == b'N' && bytes.get(index + 2) == Some(&b'{') {
            return Ok((ClassAtomKind::GrammarOwned, after_escape));
        }
        if is_nonliteral_class_escape(bytes, index, after_escape) {
            return Ok((ClassAtomKind::NonLiteral, after_escape));
        }
        let literal = class_escape_literal_codepoint(bytes, index, after_escape)?;
        return Ok((ClassAtomKind::Literal(literal), after_escape));
    }
    Ok((ClassAtomKind::Literal(bytes[index] as u32), index + 1))
}

fn class_escape_literal_codepoint(
    bytes: &[u8],
    index: usize,
    after_escape: usize,
) -> Result<u32, RegexCompileValidationError> {
    let next = bytes.get(index + 1).copied().unwrap_or_default();
    if next == b'x' {
        if bytes.get(index + 2) == Some(&b'{') && after_escape > index + 4 {
            let digits = std::str::from_utf8(&bytes[index + 3..after_escape - 1]).unwrap_or("");
            let digits = digits.trim();
            if !digits.is_empty() && digits.as_bytes().iter().all(u8::is_ascii_hexdigit) {
                return u32::from_str_radix(digits, 16).map_err(|_| {
                    RegexCompileValidationError::new(
                        index,
                        "invalid braced hex escape in character class range endpoint",
                    )
                });
            }
            return Ok(next as u32);
        }
        let digit_end = after_escape.min(index + 4);
        let digits = std::str::from_utf8(&bytes[index + 2..digit_end]).unwrap_or("");
        if !digits.is_empty() && digits.as_bytes().iter().all(u8::is_ascii_hexdigit) {
            return u32::from_str_radix(digits, 16).map_err(|_| {
                RegexCompileValidationError::new(
                    index,
                    "invalid hex escape in character class range endpoint",
                )
            });
        }
    }
    if next == b'o' && bytes.get(index + 2) == Some(&b'{') && after_escape > index + 4 {
        let digits = std::str::from_utf8(&bytes[index + 3..after_escape - 1]).unwrap_or("");
        let digits = digits.trim();
        if !digits.is_empty()
            && digits
                .as_bytes()
                .iter()
                .all(|byte| matches!(byte, b'0'..=b'7'))
        {
            return u32::from_str_radix(digits, 8).map_err(|_| {
                RegexCompileValidationError::new(
                    index,
                    "invalid braced octal escape in character class range endpoint",
                )
            });
        }
        return Ok(next as u32);
    }
    if next == b'c' && after_escape == index + 3 {
        let control = bytes.get(index + 2).copied().unwrap_or_default();
        return Ok((control as u32) & 0x1f);
    }
    if matches!(next, b'0'..=b'7') && after_escape > index + 1 {
        let digits = std::str::from_utf8(&bytes[index + 1..after_escape]).unwrap_or("");
        if !digits.is_empty()
            && digits
                .as_bytes()
                .iter()
                .all(|byte| matches!(byte, b'0'..=b'7'))
        {
            return u32::from_str_radix(digits, 8).map_err(|_| {
                RegexCompileValidationError::new(
                    index,
                    "invalid octal escape in character class range endpoint",
                )
            });
        }
    }
    let literal = match next {
        b'a' => 0x07,
        b'b' => 0x08,
        b'e' => 0x1b,
        b'f' => 0x0c,
        b'n' => 0x0a,
        b'r' => 0x0d,
        b't' => 0x09,
        _ => next as u32,
    };
    Ok(literal)
}

fn is_nonliteral_class_escape(bytes: &[u8], index: usize, after_escape: usize) -> bool {
    let Some(next) = bytes.get(index + 1).copied() else {
        return false;
    };
    // REGEX-PCRE2-FIDELITY.4.5.a.1: `v` / `V` (the VERTICAL-whitespace shorthands) were MISSING from this
    // set, so a `\v`/`\V` range endpoint decoded to a literal codepoint (`\v`→118, `\V`→86) in
    // `class_escape_literal_codepoint` and `[\v-x]` / `[a-\v]` accepted-invalid. They are NONLITERAL — the
    // analogs of `\h`/`\H` — so PCRE2 rejects them as a range endpoint (err 150). Paired with dropping
    // `v`/`V` from `class_range_literal_escape_letter_strict` in the grammar so they are no longer generated
    // as range endpoints. `\h` matches the horizontal shorthands; `\v`/`\V` the vertical.
    matches!(next, b'd' | b'D' | b'h' | b'H' | b's' | b'S' | b'v' | b'V' | b'w' | b'W')
        || matches!(next, b'p' | b'P') && after_escape > index + 2
}

fn read_substantive_class_atom(
    bytes: &[u8],
    mut index: usize,
    ignore_blanks: bool,
) -> Result<(Option<ClassAtomKind>, usize), RegexCompileValidationError> {
    while index < bytes.len() && bytes[index] != b']' {
        // REGEX-PCRE2-FIDELITY.4.5.a: a `[`-introduced POSIX bracket token used as a range's RIGHT
        // endpoint — `[:name:]` (posix class), `[.coll.]` (collating element), or `[=equiv=]`
        // (equivalence class) — is a NON-LITERAL endpoint. PCRE2 10.47 rejects `atom-[:..:]` /
        // `atom-[...]` / `atom-[=..=]` with err 150 "invalid range in character class" REGARDLESS of
        // order (so `[!-[:alpha:]]`, `!` < `[`, still rejects). A bare `[` NOT opening such a token is
        // the literal code point `0x5B` (`read_class_atom` below), which orders normally.
        if let Some(after_token) = scan_class_bracket_token(bytes, index) {
            return Ok((Some(ClassAtomKind::NonLiteral), after_token));
        }
        let (atom, after_atom) = read_class_atom(bytes, index, ignore_blanks)?;
        if atom.is_substantive() {
            return Ok((Some(atom), after_atom));
        }
        if after_atom <= index {
            return Ok((None, after_atom));
        }
        index = after_atom;
    }
    Ok((None, index))
}

fn read_quoted_class_atom(bytes: &[u8], start: usize) -> (ClassAtomKind, usize) {
    let mut index = start.saturating_add(2).min(bytes.len());
    let mut first_literal = None;
    while index + 1 < bytes.len() {
        if bytes[index] == b'\\' && bytes[index + 1] == b'E' {
            let atom = first_literal
                .map(ClassAtomKind::Literal)
                .unwrap_or(ClassAtomKind::ZeroWidth);
            return (atom, index + 2);
        }
        first_literal.get_or_insert(bytes[index] as u32);
        index += 1;
    }
    let atom = first_literal
        .map(ClassAtomKind::Literal)
        .unwrap_or(ClassAtomKind::ZeroWidth);
    (atom, bytes.len())
}

fn dash_is_trailing_literal(bytes: &[u8], dash_index: usize) -> bool {
    let mut index = dash_index + 1;
    loop {
        while matches!(bytes.get(index), Some(b' ' | b'\t')) {
            index += 1;
        }
        if bytes.get(index) == Some(&b'\\') && bytes.get(index + 1) == Some(&b'Q') {
            let (quoted_atom, after_quote) = read_quoted_class_atom(bytes, index);
            if matches!(quoted_atom, ClassAtomKind::ZeroWidth) {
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

fn find_invalid_scan_substring_capture_list(
    input: &str,
    blanks: NestedClassBlanks,
) -> Option<RegexCompileValidationError> {
    let bytes = input.as_bytes();
    let full_inventory = capture_inventory_before(bytes, bytes.len(), blanks);
    let mut items = PatternItems::new(bytes, 0, bytes.len(), blanks);

    while let Ok(Some(item)) = items.next_item() {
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
    while let Ok(Some(item)) = items.next_item() {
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

/// The spellings that open a lookaround (pcre2pattern, "Assertions" and "Alphabetic assertion names").
///
/// `JUDGED_LOOKBEHIND_OPENERS` are the two spellings whose length this validator judges. PCRE2 has seven more
/// spellings of a lookbehind: the alphabetic names, short and long (`(*plb:`, `(*positive_lookbehind:`, `(*nlb:`,
/// `(*negative_lookbehind:`, `(*naplb:`, `(*non_atomic_positive_lookbehind:`), and the non-atomic `(?<*`. An
/// unbounded quantifier in the body of one of those is not seen: `(*plb:a*)b` is accepted where PCRE2 gives error
/// 125 (ledger `REGEX-0143`, open). RGX compiles those forms on its pin and reviews that change on its own (its
/// mail of 2026-12-07), so the list does not grow before that. The bounded `(*plb:a{1,2})b` is valid either way.
const JUDGED_LOOKBEHIND_OPENERS: &[&[u8]] = &[b"(?<=", b"(?<!"];
const LOOKAHEAD_OPENERS: &[&[u8]] = &[
    b"(?=",
    b"(?!",
    b"(?*",
    b"(*pla:",
    b"(*positive_lookahead:",
    b"(*nla:",
    b"(*negative_lookahead:",
    b"(*napla:",
    b"(*non_atomic_positive_lookahead:",
];

/// The first byte of the group's body when one of `openers` stands at `open`.
fn group_body_start(bytes: &[u8], open: usize, openers: &[&[u8]]) -> Option<usize> {
    let rest = bytes.get(open..)?;
    openers
        .iter()
        .find(|opener| rest.starts_with(opener))
        .map(|opener| open + opener.len())
}

fn find_unbounded_quantified_lookbehind(
    input: &str,
    blanks: NestedClassBlanks,
) -> Option<RegexCompileValidationError> {
    let bytes = input.as_bytes();
    let mut items = PatternItems::new(bytes, 0, bytes.len(), blanks);

    while let Ok(Some(item)) = items.next_item() {
        if item.kind != PatternItemKind::Byte || bytes[item.start] != b'(' {
            continue;
        }
        let Some(body_start) = group_body_start(bytes, item.start, JUDGED_LOOKBEHIND_OPENERS)
        else {
            continue;
        };
        let body_end = find_matching_group_end(bytes, item.start, blanks)?;
        if contains_unbounded_quantifier(bytes, body_start, body_end, blanks) {
            return Some(RegexCompileValidationError::new(
                item.start,
                "unbounded variable-length lookbehind is not accepted by the regex compile contract",
            ));
        }
        // The walk goes on inside the body: a lookbehind nested in this one is judged on its own, as PCRE2 does.
    }

    None
}

fn find_matching_group_end(bytes: &[u8], start: usize, blanks: NestedClassBlanks) -> Option<usize> {
    let mut depth = 1usize;
    let mut items = PatternItems::new(bytes, start + 1, bytes.len(), blanks);
    while let Ok(Some(item)) = items.next_item() {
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

fn contains_unbounded_quantifier(
    bytes: &[u8],
    start: usize,
    end: usize,
    blanks: NestedClassBlanks,
) -> bool {
    let mut items = PatternItems::new(bytes, start, end, blanks);

    while let Ok(Some(item)) = items.next_item() {
        if item.kind != PatternItemKind::Byte {
            continue;
        }
        let index = item.start;
        match bytes[index] {
            // A group whose text adds nothing to the lookbehind's length: `(?(DEFINE)…)`, a lookahead nested in the
            // lookbehind, and a nested lookbehind that the calling walk judges on its own, as PCRE2 does. Through
            // 1.1.115 `(?<=a(?=b*))c` was refused for the lookahead's `*` (ledger `REGEX-0142`). A nested lookbehind
            // in a spelling that walk does not judge still counts here, as before: `(?<=a(*plb:b*))c` stays refused.
            b'(' if is_define_conditional_group_start(bytes, index)
                || group_body_start(bytes, index, LOOKAHEAD_OPENERS).is_some()
                || group_body_start(bytes, index, JUDGED_LOOKBEHIND_OPENERS).is_some() =>
            {
                if let Some(group_end) = find_matching_group_end(bytes, index, blanks) {
                    items.jump_to(group_end + 1);
                }
            }
            // The mark after the parenthesis is no quantifier: `(?…`, `(*name:…`. The sign of a relative call `(?+1)`
            // is still read as the quantifier `+`, as through 1.1.115: `(?<=(?+1)a)(b)` is refused though PCRE2
            // compiles it. Reading the sign here would accept the oracle's `(?<=\bABQ(3(?+7)))`, which PCRE2 refuses
            // for its call of a group that does not exist (error 115); the two are told apart by the reading of
            // relative references, which the grammar does not own yet (ledger `REGEX-0142`, its note).
            b'(' if matches!(bytes.get(index + 1), Some(b'?' | b'*')) => items.jump_to(index + 2),
            b'*' | b'+' => return true,
            // `?` is bounded, and so is the mark that may follow it: `a?+` (possessive), `a??` (lazy). Through
            // 1.1.115 the possessive mark was read as the quantifier `+` (ledger `REGEX-0142`).
            b'?' => items.jump_to(after_quantifier_mark(bytes, index + 1)),
            b'{' => {
                if let Some(offset) = bytes[index + 1..end].iter().position(|byte| *byte == b'}') {
                    let close = index + 1 + offset;
                    let body = std::str::from_utf8(&bytes[index + 1..close])
                        .ok()
                        .unwrap_or("");
                    if counted_quantifier_has_unbounded_max(body) {
                        return true;
                    }
                    // Braces that hold no counts are literals, and a `+` after them is a quantifier.
                    let after_close = close + 1;
                    items.jump_to(if is_counted_quantifier_body(body) {
                        after_quantifier_mark(bytes, after_close)
                    } else {
                        after_close
                    });
                }
            }
            _ => {}
        }
    }

    false
}

/// A bounded quantifier may carry one mark, `+` (possessive) or `?` (lazy): the index after it.
fn after_quantifier_mark(bytes: &[u8], index: usize) -> usize {
    index + usize::from(matches!(bytes.get(index), Some(b'+' | b'?')))
}

/// `n`, `n,m`, `n,` or `,m`, with blanks around the numbers (pcre2pattern, "Repetition").
fn is_counted_quantifier_body(body: &str) -> bool {
    let is_count = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let parts: Vec<&str> = body
        .split(',')
        .map(|part| part.trim_matches([' ', '\t']))
        .collect();
    match parts.as_slice() {
        [count] => is_count(count),
        [low, high] => {
            (is_count(low) || low.is_empty())
                && (is_count(high) || high.is_empty())
                && !(low.is_empty() && high.is_empty())
        }
        _ => false,
    }
}

fn is_define_conditional_group_start(bytes: &[u8], start: usize) -> bool {
    const DEFINE_CONDITIONAL_PREFIX: &[u8] = b"(?(DEFINE)";

    bytes
        .get(start..start + DEFINE_CONDITIONAL_PREFIX.len())
        .is_some_and(|candidate| candidate == DEFINE_CONDITIONAL_PREFIX)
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

fn counted_quantifier_has_unbounded_max(body: &str) -> bool {
    let parts: Vec<&str> = body.split(',').map(str::trim).collect();
    match parts.as_slice() {
        [_, ""] => true,
        _ => false,
    }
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

    #[test]
    fn counted_quantifier_value_limit_is_grammar_owned() {
        // REGEX-PCRE2-FIDELITY.3.18: the > 65535 VALUE bound (PCRE2 err 105)
        // moved to the grammar (`quant_bound_number` + the
        // `literal_open_brace` guard) — the validator no longer owns it, so
        // the raw-text scan passes these; the generated parser rejects them
        // structurally (pinned by the oracle-matrix test in
        // `parser_registry`).
        for input in ["z{65536}", "a{4294967296}", "a{0,65536}"] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|_| panic!("value bound is grammar-owned for {input:?}"));
        }
    }

    // REGEX-PCRE2-FIDELITY.4.4: `rejects_invalid_class_escape` (`[\B]`),
    // `rejects_keep_out_escape_in_character_class` (`[\K]`), and
    // `rejects_not_newline_escape_in_character_class` (`a[\NB]c`) were removed — the
    // escape-in-class rejects are now GRAMMAR-owned (`grammars/regex.ebnf`), and the parity
    // pin `regex_class_escapes_reject_at_the_grammar_layer_pcre2_faithfully` in
    // `parser_registry.rs` proves the whole parse path still rejects them.

    #[test]
    fn rejects_nonliteral_class_range_endpoints() {
        for input in [
            r"[\d-x]",
            r"[\D-x]",
            r"[\h-x]",
            r"[\H-x]",
            r"[\s-x]",
            r"[\S-x]",
            r"[\w-x]",
            r"[\W-x]",
            r"[\pL-x]",
            r"[\PN-x]",
            r"[a-\d]",
            r"[a-\p{Lu}]",
        ] {
            let error = validate_regex_compile_contract(input)
                .expect_err("must reject nonliteral range endpoint");
            assert!(error.message.contains("range"));
        }
    }

    #[test]
    fn rejects_bracket_token_class_range_endpoints() {
        // REGEX-PCRE2-FIDELITY.4.5.a: a range whose RIGHT endpoint begins with `[` (opening a posix
        // `[:..:]`, collating `[...]`, or equivalence `[=..=]` token) is a NON-LITERAL endpoint —
        // `pcre2test` 10.47 err 150 REGARDLESS of order. Formerly the `dash_starts_alt_extended_class_operator`
        // guard suppressed range detection for `-[`, so all of these were accepts-invalid.
        for input in [
            r"[x-[:alpha:]]",
            r"[a-[:digit:]]",
            r"[a-[.-.]]",
            r"[!-[:alpha:]]", // ascending-left (`!` < `[`) still rejects: the endpoint is nonliteral.
            r"[!-[.a.]]",
            r"[!-[=a=]]",
            r"[a-[=a=]]",
            r"[\d-[z]]", // NON-LITERAL left (`\d`) to a `[` right — the guard formerly hid the reject.
            r"[\d-||z]", // NON-LITERAL left (`\d`) to a `||`/`|` right — same masked reject.
            r"[\w-[a]]",
        ] {
            let error = validate_regex_compile_contract(input)
                .expect_err("must reject bracket-token range endpoint");
            assert!(error.message.contains("range"), "{input:?}: {error:?}");
        }
        // A bare `[` (not opening a posix/collating/equivalence token) is the literal `0x5B`, so the
        // range orders normally: descending → reject (err 108), ascending/equal → accept. The `-||`
        // right endpoint `|` (`0x7C`) is likewise a literal, formerly skipped by the same mis-scoped guard.
        for input in [r"[a-[b]]", r"[z-[a]]", r"[a-[]", r"[~-||]", r"[}-||]"] {
            let error = validate_regex_compile_contract(input)
                .expect_err("must reject descending bracket/pipe range endpoint");
            assert!(error.message.contains("descending"), "{input:?}: {error:?}");
        }
        // Ascending literal `-[` / `-||` ranges and the leading-dash carve-outs stay ACCEPT
        // (`pcre2test` 10.47 compiles all of these clean).
        for input in [
            r"[!-[]", r"[+-[]", r"[Z-[]", r"[[-a]", r"[--[]", r"[a-||b]", r"[|-||]",
        ] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} is a valid ascending range: {err:?}"));
        }
    }

    #[test]
    fn allows_single_literal_quoted_class_range_endpoints() {
        validate_regex_compile_contract(r"^[\Qa\E-\Qz\E]+")
            .expect("single literal quoted endpoints form a PCRE2 class range");
    }

    #[test]
    fn allows_braced_hex_literal_class_range_endpoints() {
        validate_regex_compile_contract(r"[\x{7f}-\x{ff}]")
            .expect("braced hex escapes are literal PCRE2 class range endpoints");
    }

    #[test]
    fn allows_wide_braced_hex_literal_class_range_endpoint() {
        for input in [
            r"[z-\x{100}]",
            r"[z-\x{200}]",
            r"[Qz-\x{200}]",
            r"[\x{7a}-\x{100}]",
            r"[\x7a-\x{100}]",
        ] {
            validate_regex_compile_contract(input).unwrap_or_else(|err| {
                panic!("{input:?} should compare braced hex endpoints by codepoint: {err:?}")
            });
        }
    }

    #[test]
    fn allows_bare_octal_literal_class_range_endpoints() {
        for input in [
            r"[\000-\037]",
            r"[\000-\017]",
            r"[\010-\037]",
            r"[\000-\047]",
            r"[\000-\057]",
            r"[a-\377]",
            r"[A-\377]",
            r"[4-\377]",
            r"[\001-\x1f]",
            r"[\001-\x{1f}]",
            r"[\001-z]",
        ] {
            validate_regex_compile_contract(input).unwrap_or_else(|err| {
                panic!("{input:?} should compare bare octal endpoints by codepoint: {err:?}")
            });
        }
    }

    /// Ledger REGEX-0128: a range with a `\N{…}` endpoint is the grammar's to judge, never read here as the letter N.
    #[test]
    fn judges_no_class_range_by_a_code_point_notation_endpoint() {
        for input in [r"[a-\N{U+7A}]", r"[\N{U+41}-A]", r"[\N{U+5A}-\N{U+41}]", r"[\N{U+41}-\N{U+5A}]", r"[\N{U+41}]"] {
            validate_regex_compile_contract(input).unwrap_or_else(|error| panic!("{input:?}: {error:?}"));
        }
        // every other endpoint is ordered as before
        assert!(validate_regex_compile_contract(r"[\x{5A}-\x{41}]").expect_err("descending").message.contains("descending"));
        assert!(validate_regex_compile_contract(r"[z-a]").expect_err("descending").message.contains("descending"));
    }

    #[test]
    fn rejects_descending_wide_braced_hex_literal_class_range_endpoint() {
        let error = validate_regex_compile_contract(r"[\x{100}-z]")
            .expect_err("must reject descending braced-hex class range");
        assert!(error.message.contains("descending"));
    }

    #[test]
    fn rejects_descending_single_byte_hex_literal_class_range_endpoint() {
        let error = validate_regex_compile_contract(r"[A-\x40]")
            .expect_err("must reject descending single-byte hex class range");
        assert!(error.message.contains("descending"));
    }

    #[test]
    fn rejects_descending_decoded_class_range_endpoints() {
        for input in [
            r"[\037-\000]",
            r"[\x1f-\0]",
            r"[\377-a]",
            r"[\x{100}-\377]",
            r"[\cZ-\cA]",
            r"[\e-\a]",
        ] {
            let error = validate_regex_compile_contract(input)
                .expect_err("must reject descending decoded class range endpoint");
            assert!(error.message.contains("descending"));
        }
    }

    #[test]
    fn allows_malformed_braced_class_escapes_as_literal_transport() {
        validate_regex_compile_contract(r"[\j\x{z}\o\gAb\g]")
            .expect("bad_escape_is_literal oracle class keeps malformed braced escapes literal");
    }

    // REGEX-PCRE2-FIDELITY.4.5.a: `allows_alt_extended_class_dash_operators_after_shorthand_escape`
    // (`[\d-[z]]` / `[\d-||z]` "should not be treated as a range") was DELETED — it encoded the
    // accepts-invalid behavior of the removed `dash_starts_alt_extended_class_operator` guard. Both
    // patterns are a range with a NON-LITERAL left endpoint (`\d`) to a `[` / `||` right endpoint, which
    // `pcre2test` 10.47 rejects with err 150 "invalid range in character class". They are now correctly
    // rejected and pinned in `rejects_bracket_token_class_range_endpoints` and in the parser_registry
    // parity pin `regex_class_range_bracket_endpoint_rejects_pcre2_faithfully`.

    #[test]
    fn allows_literal_backslash_inside_quoted_literal() {
        validate_regex_compile_contract(r"\Qabc\$xyz\E")
            .expect("backslash inside quoted literal is literal until \\E");
    }

    #[test]
    fn allows_quote_escapes_in_character_class() {
        for input in [r"[a\Q\E]AAA", r"[z\Qa-d]\E]", r"[ab\Q^$.|?*+(){}\E]+"] {
            validate_regex_compile_contract(input)
                .expect("PCRE2 accepts quoted literal regions inside character classes");
        }
    }

    #[test]
    fn rejects_empty_quote_regions_that_leave_no_class_atom() {
        for input in [
            r"[\Q\E]AAA",
            r"[^\Q\E]AAA",
            r"[\Q\E^]AAA",
            r"[[:digit:]\Q\E-H]+",
        ] {
            let error = validate_regex_compile_contract(input)
                .expect_err("empty class quote regions do not contribute a range/class atom");
            assert!(error.message.contains("class") || error.message.contains("range"));
        }
    }

    #[test]
    fn allows_orphan_quote_end_in_non_empty_character_class() {
        for input in [
            r"^[\Eabc]",
            r"^[a-\Ec]",
            r"^[a\E\E-\Ec]",
            r"^[\E\Qa\E-\Qz\E]+",
        ] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

    #[test]
    fn rejects_orphan_quote_end_only_character_class() {
        let error = validate_regex_compile_contract(r"[\E]AAA")
            .expect_err("orphan quote-end escape does not create a class atom by itself");
        assert!(error.message.contains("class"));
    }

    #[test]
    fn allows_quote_escape_pair_outside_character_class() {
        validate_regex_compile_contract(r"abc\Q(*+|\Eabc")
            .expect("quoted literal escapes remain valid outside character classes");
    }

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

    #[test]
    fn allows_known_posix_character_class_name() {
        validate_regex_compile_contract("[[:alpha:]]")
            .expect("known POSIX class should be accepted");
    }

    #[test]
    fn allows_pcre2_posix_word_boundary_aliases() {
        for input in ["[[:<:]]red[[:>:]]", "[[:<:]]+red", "red[[:>:]]+"] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

    #[test]
    fn quantified_verb_check_is_grammar_owned_now() {
        // REGEX-PCRE2-FIDELITY.3.20: the contract layer no longer rejects a quantified non-ACCEPT
        // verb — the grammar does (non-ACCEPT directives are a non-quantifiable `piece` branch,
        // `directive_verb_nonquant !quantifier`). So the validator now ACCEPTS `a(*FAIL)+b` (the
        // grammar parse rejects it before this pass runs). The PCRE2-faithful parse-layer verdict
        // is pinned by `parser_registry::tests::
        // regex_quantified_verb_rejects_at_the_grammar_layer_pcre2_faithfully`.
        validate_regex_compile_contract("a(*FAIL)+b")
            .expect("quantified-verb rejection is grammar-owned now — the validator passes it");
    }

    #[test]
    fn allows_valid_pcre2_verb_shapes() {
        for input in ["(*MARK:pear)apple", "(*:pear)apple", "(*PRUNE)apple"] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

    // REGEX-PCRE2-FIDELITY.4.8: the former `rejects_mid_pattern_pcre2_start_option` test was
    // DELETED with the validator's position check (`find_invalid_verb_construct` +
    // `is_start_option_position`). The start-option POSITION rule is now grammar-owned (the
    // structural entry chain — start options derive ONLY off `entry_concatenation`), so
    // `a(*CR)b` / `a(*LIMIT_HEAP=500)` / `(*FAIL)(*LIMIT_HEAP=5)a` reject at the grammar layer,
    // proven by the interpreter migration test `regex_start_option_position_grammar_migration`.
    // The validator no longer inspects start-option position at all.
    #[test]
    fn allows_valid_pcre2_start_options() {
        for input in [
            "(*CRLF)(*LIMIT_MATCH=123)abc",
            "(*UTF8)\\x{1234}",
            "(*UTF16)\\x{1234}",
            "(*UTF32)\\x{1234}",
        ] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

    #[test]
    fn allows_define_conditionals_in_lookbehind_length_scan() {
        for input in ["(?<=X(?(DEFINE)(.*))Y).", "(?<!X(?(DEFINE)(.*))Y)."] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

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
    #[test]
    fn rejects_descending_class_range() {
        let error = validate_regex_compile_contract("[z-a]").expect_err("must reject [z-a]");
        assert!(error.message.contains("descending"));
    }

    #[test]
    fn rejects_vertical_whitespace_shorthand_class_range_endpoints() {
        // REGEX-PCRE2-FIDELITY.4.5.a.1: `\v` / `\V` (vertical-whitespace shorthands) are NONLITERAL range
        // endpoints — pcre2test 10.47 rejects each err 150 "invalid range". Before the fix
        // `is_nonliteral_class_escape` omitted `v`/`V` so they decoded to a literal codepoint and the ranges
        // accepted-invalid. A `\v`/`\V` on EITHER side of the dash is invalid.
        for input in ["[\\v-x]", "[\\V-x]", "[a-\\v]", "[a-\\V]", "[\\v-\\v]", "[\\d-\\v]", "[\\v-\\d]"] {
            let error = validate_regex_compile_contract(input)
                .expect_err("vertical-whitespace shorthand range endpoint must reject");
            assert!(
                error.message.contains("invalid character class range"),
                "{input} must reject as an invalid (nonliteral) range, got: {}",
                error.message
            );
        }
        // Valid MEMBERS (not range endpoints) stay accepted, and codepoint-11 ranges via HEX/OCTAL are LITERAL
        // endpoints (only the range-LETTER shorthand path is nonliteral).
        for input in ["[\\v]", "[\\V]", "[a\\vb]", "[\\x0b-\\x0c]", "[\\013-\\014]"] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input} must stay accepted, got: {}", err.message));
        }
    }

    #[test]
    fn quantified_anchor_check_is_grammar_owned_now() {
        // REGEX-PCRE2-FIDELITY.3.13: the contract layer no longer rejects quantified anchors —
        // the grammar does (the anchor `piece` branch carries `!quantifier`). The parser-level
        // verdict matrix lives in `parser_registry::tests::
        // regex_quantified_anchors_reject_at_the_grammar_layer_pcre2_faithfully`.
        assert!(validate_regex_compile_contract("^*").is_ok());
    }

    #[test]
    fn allows_pcre2_variable_length_lookbehind_at_contract_layer() {
        for input in [
            "(?<=a{1,3})b",
            "(?<=ab?c)d",
            "(?<=a(*ACCEPT)b)c",
            "(?<=a(*COMMIT)b)c",
            "(?<=a(*FAIL)b)c",
            "(?<=a(*PRUNE)b)c",
            "(?<=a(*SKIP)b)c",
            "(?<=a(*THEN)b)c",
            "(?<=a(*:MARK)b)c",
        ] {
            validate_regex_compile_contract(input)
                .unwrap_or_else(|err| panic!("{input:?} should be accepted: {err:?}"));
        }
    }

    #[test]
    fn rejects_unbounded_variable_length_lookbehind() {
        for input in [
            "(?<=a+)b",
            "(?<=a*)b",
            "(?<=a{2,})b",
            "(?<=ab(c+)d)ef",
            "(?<=ab(?<=c+)d)ef",
        ] {
            let error = validate_regex_compile_contract(input)
                .expect_err("unbounded lookbehind length must remain rejected");
            assert!(error.message.contains("lookbehind"));
        }
    }

    #[test]
    fn allows_fixed_length_lookbehind_and_quantifier() {
        validate_regex_compile_contract("(?<=a{2})b").expect("fixed-length lookbehind is valid");
    }

    #[test]
    fn allows_braced_octal_escape_without_counted_quantifier_rejection() {
        validate_regex_compile_contract(r"\o{65536}")
            .expect("braced octal escape must not be misclassified as a counted quantifier");
    }

    #[test]
    fn allows_pcre2_literal_malformed_counted_quantifier_forms() {
        for input in [
            "a{1,2,3}b",
            "a{65536",
            "X{",
            "X{A",
            "X{}",
            "X{1234",
            "X{12ABC}",
            "X{1,",
            "X{,9",
            "X{,9]",
            "a{(?#XYZ),2}",
        ] {
            validate_regex_compile_contract(input).unwrap_or_else(|err| {
                panic!("{input:?} should validate as literal braces: {err:?}")
            });
        }
    }

    #[test]
    fn allows_pcre2_control_escape_targets_that_look_like_syntax() {
        validate_regex_compile_contract(r"^\ca\cA\c[;\c:")
            .expect("PCRE2 control escapes should consume their target byte");
    }

    #[test]
    fn allows_malformed_posix_opener_as_class_literals() {
        validate_regex_compile_contract("([[:]+)")
            .expect("malformed POSIX opener should fall back to class literals");
    }

    // Release 1.1.116: one reader of a pattern's items for every walk (ledger `REGEX-0138`, `REGEX-0139`, `REGEX-0142`).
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
    fn a_blank_means_nothing_in_a_class_nested_in_an_extended_class() {
        accepted(&[
            "(?[[a- z]])",
            "(?[[a-\tz]])",
            "(?[[a -z]])",
            "(?[[a - z]])",
            "(?[ [a- z] + [b - d] ])",
            "(?[ ( [a- z] ) ])",
            r"(?[ \w - [a- z] ])",
            "(?[[ ]a]])",
            "(?[[!- ]])",
            r"(?[[\ -a]])",
            r"(?[[\ - a]])",
        ]);
        // Only an unescaped space and tab are ignored: a newline and an escaped space are members.
        refused(
            &[
                "(?[[z- a]])",
                "(?[[z - a]])",
                "(?[[a-\nz]])",
                r"(?[[a-\ z]])",
                r"(?[[a-\ ]])",
                r"(?[[a - \ ]])",
            ],
            "descending character class range",
        );
        // An ordinary class keeps its blanks. Only the option `xx` removes them, and this validator sees no option
        // (ledger `REGEX-0141`).
        refused(
            &["[a- z]", "(?[[a- z]])[a- z]"],
            "descending character class range",
        );
    }

    #[test]
    fn text_that_is_no_pattern_holds_no_class() {
        accepted(&[
            "(?#[z-a])b",
            "(?#[)b",
            "(?#[a)b",
            "(*MARK:[z-a])b",
            "(*MARK:[)b",
            "(*PRUNE:[z-a])b",
            "(*THEN:[)b",
            "(*SKIP:[)b",
            "(*:[)b",
            "(*F:[)b",
            "(*ACCEPT:[)b",
            "(*COMMIT:[z-a])b",
            "(*UTF)(?#[)a",
            r#"(?C"[z-a]")b"#,
            "(?C'[')b",
            "(?C{[z-a]})b",
            "(?C`[`)b",
            "(?C^[^)b",
            "(?C%[%)b",
            "(?C#[#)b",
            "(?C$[$)b",
            r#"(?C"a""[")b"#,
            "(?C{a}}[})c",
            "(?C'[''')c",
            r#"(?C"["")")c"#,
            "(*atomic:(?#[)a)b",
            r#"(*sr:(?C"[")a)b"#,
        ]);
        // The pattern after such text is read as before.
        refused(
            &[
                "(?#a[)b[z-a]",
                "(*COMMIT)[z-a]",
                "(?C1)[z-a]",
                "(?C)[z-a]",
                r#"(?C"x")[z-a]"#,
            ],
            "descending character class range",
        );
    }

    #[test]
    fn text_that_is_no_pattern_holds_no_lookbehind() {
        accepted(&[
            "(*MARK:(?<=a*)b",
            r#"(?C"(?<=a*)")b"#,
            r#"(?C"(?<=a*)""")b"#,
            "[(?<=a*)]b",
            "(?<=a(?#*))b",
            "(?<=a(?#+))b",
            r#"(?<=(?C"*")a)b"#,
            "(?<=a(*MARK:*))b",
            r"\Q(?<=a*)\Eb",
        ]);
        refused(&["(?[ [a] ])(?<=b*)c", "(?<=a(*COMMIT)b*)c"], "lookbehind");
    }

    #[test]
    fn a_class_that_begins_with_its_closing_bracket_is_one_class_for_every_walk() {
        accepted(&[
            "[](?<=a*)]b",
            "[^](?<=a*)]b",
            "(?<=[]*]a)b",
            "(?<=a[]*])b",
            "(?<=[^]*]a)b",
            "[]()](a)(*scs:(1)b)",
        ]);
        refused(&["(?<=[]]*)b"], "lookbehind");
        refused(&["[]()](*scs:(1)a)"], "scan_substring");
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

    #[test]
    fn an_escaped_parenthesis_opens_no_extended_class() {
        refused(
            &[r"\(?[a-\ ]", r"[(]?[a-\ ]", r"\\(?[[a-\ ]])"],
            "descending character class range",
        );
        accepted(&[r"\(?[\ -a]", r"\\(?[[\ -a]])"]);
    }

    #[test]
    fn a_mark_after_a_bounded_quantifier_is_no_quantifier() {
        accepted(&[
            "(?<=a?+)b",
            "(?<=a??)b",
            "(?<=a{1,3}+)b",
            "(?<=a{1,3}?)b",
            "(?<=a{2}+)b",
            "(?<=a?+b)c",
            "(?<!a?+)b",
            "(?<=a?b?+c{0,2}+)d",
            "(?<=(?:a|b){2}+c)d",
            "(?<=(a?+){2})b",
            "(?<=a{ 1 , 3 }+)b",
            "(?<=a{,3}+)b",
            "(?<=a{,3}?)b",
            "(?<=a{x}?)b",
        ]);
        // Braces that hold no counts are literals: the `+` after them is a quantifier.
        refused(
            &[
                "(?<=a*+)b",
                "(?<=a+?)b",
                "(?<=a{1,}+)b",
                "(?<=a{ 1 , })b",
                "(?<=a{x}+)b",
                "(?<=(a?+)+)b",
            ],
            "lookbehind",
        );
    }

    #[test]
    fn a_lookaround_nested_in_a_lookbehind_is_judged_on_its_own() {
        accepted(&[
            "(?<=a(?=b*))c",
            "(?<=a(?!b+))c",
            "(?<=a(*pla:b*))c",
            "(?<=a(*nla:b+))c",
            "(?<=a(?*b*))c",
            "(?<=(?(?=b*)c|d))e",
            "(?<=a(?<=b{1,3}))c",
            "(?<=a(?=b*)c?+)d",
        ]);
        refused(
            &[
                "(?<=a(?<=b*))c",
                "(?<=a(?<!b+))c",
                "(?=a(?<=b*))c",
                "(?<=(?(?<=b*)c|d))e",
                "(?<=(?(1)c|d*))(e)",
                "(?<=a(?=b*)c*)d",
                // a nested lookbehind in a spelling the walk does not judge still counts in the outer one
                "(?<=a(*plb:b*))c",
                "(*plb:a(?<=b*))c",
            ],
            "lookbehind",
        );
        // The lookbehind that is too long is the one reported.
        let error = validate_regex_compile_contract("(?<=ab(?<=c+)d)ef").expect_err("refused");
        assert_eq!(error.byte_offset, 6);
    }

    #[test]
    fn a_bounded_lookbehind_is_valid_in_every_spelling() {
        // The unbounded forms of the seven spellings this walk does not judge are ledger `REGEX-0143`, open.
        accepted(&[
            "(*plb:a{1,2})b",
            "(*plb:a{1,3})b",
            "(*plb:a?+)b",
            "(*nlb:a{2})b",
            "(?<*a{1,3})b",
            "(*plb:a(?=b*))c",
            "(?<*a(?=b+))c",
        ]);
    }

    #[test]
    fn the_call_of_a_missing_group_in_a_lookbehind_stays_refused() {
        // Line 4615 of the PCRE2 oracle, error 115. It is refused here because the sign of `(?+7)` is read as a
        // quantifier; see `contains_unbounded_quantifier`.
        refused(&[r"(?<=\bABQ(3(?+7)))"], "lookbehind");
    }

    #[test]
    fn the_entry_without_a_reading_is_the_default_profile() {
        // `(?[[z - a]])`: refused as PCRE2 reads it, accepted as `relaxed` reads it. The one-argument entry, which
        // the microbench and callers without a profile use, reads as the default profile.
        assert!(validate_regex_compile_contract(r"(?[[z - a]])").is_err());
        assert!(
            validate_regex_compile_contract_as(r"(?[[z - a]])", RegexProfileReading::PCRE2)
                .is_err()
        );
        assert!(
            validate_regex_compile_contract_as(r"(?[[z - a]])", RegexProfileReading::RELAXED)
                .is_ok()
        );
    }

    #[test]
    fn relaxed_keeps_its_reading_of_a_class_nested_in_an_extended_class() {
        // Under `relaxed` a blank in a nested class is a member, so each of these holds a range from a blank to a
        // blank or to a later character, and `relaxed` has accepted them since release 1.1.109. PCRE2 ignores the
        // blank and answers its error 108 (150 for the two with `\d`); the default profile refuses them.
        for text in [
            "(?[[z - a]])",
            "(?[[z -a]])",
            "(?[ [z - a] ])",
            "(?[[z - a] + [b]])",
            "(?[[^z - a]])",
            "(?[[z\t-\ta]])",
            "(?[[9 - 0]])",
            "(?[[# - !]])",
            r"(?[[a - \ ]])",
            r"(?[[a -\ ]])",
            r"(?[[a - \x21]])",
            r"(?[[\x7a - \x61]])",
            r"(?[[z - \d]])",
            r"(?[[\d - a]])",
        ] {
            assert!(
                validate_regex_compile_contract_as(text, RegexProfileReading::RELAXED).is_ok(),
                "relaxed should keep {text:?}"
            );
            assert!(
                validate_regex_compile_contract_as(text, RegexProfileReading::PCRE2).is_err(),
                "the default profile should refuse {text:?}"
            );
            // The one-argument call reads as the default profile.
            assert!(validate_regex_compile_contract(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn relaxed_refuses_no_class_that_the_default_profile_accepts() {
        // As `relaxed` reads them, `a- ` is a range from `a` down to a space. The default profile's reading
        // accepts each (ledger `REGEX-0138`), so `relaxed` does.
        for text in [
            "(?[[a- z]])",
            "(?[[a-\tz]])",
            "(?[ [a- z] + [b - d] ])",
            "(?[ ( [a- z] ) ])",
            r"(?[ \w - [a- z] ])",
            "(?[[a- z]])(?<=a?+)b",
        ] {
            assert!(
                validate_regex_compile_contract_as(text, RegexProfileReading::PCRE2).is_ok(),
                "the default profile should accept {text:?}"
            );
            assert!(
                validate_regex_compile_contract_as(text, RegexProfileReading::RELAXED).is_ok(),
                "relaxed should accept {text:?}"
            );
        }
    }

    #[test]
    fn one_reading_serves_the_whole_pattern_under_relaxed() {
        // `[a- z]` is in order as the default profile reads it and `[z - b]` as `relaxed` reads it. No one reading
        // accepts both, and PCRE2 refuses the pattern (error 108).
        let text = "(?[ [a- z] & [z - b] ])";
        assert!(validate_regex_compile_contract_as(text, RegexProfileReading::RELAXED).is_err());
        assert!(validate_regex_compile_contract_as(text, RegexProfileReading::PCRE2).is_err());
    }

    #[test]
    fn both_profiles_refuse_what_no_reading_accepts() {
        for (text, message) in [
            ("(?[[z-a]])", "descending"),
            (r"(?[[a- \ ]])", "descending"),
            (r"(?[[a-\ ]])", "descending"),
            // An ordinary class is read alike by both profiles (release 1.1.115 accepted this one).
            (r"\(?[a-\ ]", "descending"),
            // The count of groups is the same under both: a parenthesis in a callout's string, in a class that
            // begins with `]` or in an extended class opens no group.
            (r#"(?C"(")(*scs:(1)a)"#, "scan_substring"),
            ("[]()](*scs:(1)a)", "scan_substring"),
            ("(?[ ( [a] ) ])(*scs:(1)a)", "scan_substring"),
        ] {
            for reading in [RegexProfileReading::PCRE2, RegexProfileReading::RELAXED] {
                let error = validate_regex_compile_contract_as(text, reading)
                    .expect_err("refused under both profiles");
                assert!(
                    error.message.contains(message),
                    "{text:?} under {reading:?}: {}",
                    error.message
                );
            }
        }
    }

    #[test]
    fn a_walk_is_skipped_only_where_it_would_judge_nothing() {
        // A first pass over the bytes decides which walks run. Each pattern here is judged twice: by the entry, and
        // by the three walks run without the first pass. The two verdicts are the same under both readings.
        fn every_walk(input: &str, reading: RegexProfileReading) -> bool {
            let Ok(blanks) = super::class_reading_that_accepts(input, reading) else {
                return false;
            };
            super::find_invalid_scan_substring_capture_list(input, blanks).is_none()
                && super::find_unbounded_quantified_lookbehind(input, blanks).is_none()
        }
        for input in [
            "",
            "a",
            r"\[",
            r"\(?<=a*\)",
            "[z-a]",
            "[a-z]",
            "(?[[z - a]])",
            "(?[[a - z]])",
            "(?#[z-a])",
            "(?#(?<=a*))",
            "(*MARK:[z-a])",
            r#"(?C"(?<=a*)")b"#,
            "(?<=a*)b",
            "(?<!a+)b",
            "(?<=a?+)b",
            "[(?<=a*)]",
            "(a)(*scs:(1)b)",
            "(*scs:(2)b)",
            "(a)(*scan_substring:(2)b)",
            "[(*scs:(9)a)]",
            "(?#(*scs:(9)a))",
            r"\(*scs:(9)a)",
            "(?<=[z-a])",
            "(?[ [a- z] & [z - b] ])",
            "(?<=(?=a*)b)c",
        ] {
            for reading in [RegexProfileReading::PCRE2, RegexProfileReading::RELAXED] {
                assert_eq!(
                    validate_regex_compile_contract_as(input, reading).is_ok(),
                    every_walk(input, reading),
                    "{input} under {reading:?}"
                );
            }
        }
        let holds = super::judged_constructs;
        assert_eq!(holds(b"a(b)c"), super::JudgedConstructs::default());
        assert!(holds(b"[a]").class && holds(b"(?[ [a] ])").class && holds(b"(?#[)").class);
        assert!(holds(b"(*scs:(1)a)").scan_substring);
        assert!(holds(b"(*scan_substring:(1)a)").scan_substring);
        assert!(!holds(b"(*scs:a)").scan_substring && !holds(b"(*sc:(1)a)").scan_substring);
        assert!(holds(b"(?<=a)").lookbehind && holds(b"(?<!a)").lookbehind);
        assert!(!holds(b"(?<a>b)").lookbehind && !holds(b"(?=a)").lookbehind);
    }
}
