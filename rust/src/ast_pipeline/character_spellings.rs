//! How a language spells one character, as its grammar declares it (`ENGINE-UNIVERSAL-SERVICES.161`).
//!
//! What `\n`, `\x41`, `'A'` or `16#41#` stands for is the LANGUAGE's to say. The engine knows one spelling, a character
//! that stands for itself, and reads every other one from the table the grammar declares. The built-in predicate
//! `value_compare_codepoint` is its reader: it compares the code points of two such spellings.
//!
//! Surface syntax, on any rule of the grammar (by convention the entry rule):
//!
//! ```text
//! @character_spellings: [
//!   { open: "\\x{", close: "}", base: 16, blanks: true },
//!   { open: "\\x", base: 16, most: 2 },
//!   { open: "\\N{", lead: "U+", close: "}", base: 16 },
//!   { open: "\\n", value: 10 },
//!   { open: "\\c", first: "@", last: "_", xor: 64 },
//!   { open: "\\" }
//! ]
//! ```
//!
//! In that order: digits of a base between two texts (`\x{41}`, `\x{ 41 }`); at most two digits to the end (`\x4`,
//! `\x41`); a text in front of the digits (`\N{U+41}`); one text and no more (`\n`); one character of a range, by its
//! code point (`\cA`); one character that stands for itself (`\-`).
//!
//! Every form has the text `open` that begins the spelling. A form reads a spelling whole or not at all. The forms with
//! the LONGEST opening that a spelling begins with decide it, in the order the grammar lists them: a spelling that begins
//! as `\x{` does is read by that form or is no character, never by `\x`. A spelling that begins as no form does is read
//! when it is a single character. One that is no character has no code point, and a comparison with it has no answer.

use super::semantic_runtime::{object_properties, scalar_text};
use super::{Annotations, UnifiedSemanticAST, UnifiedSemanticValue};
use serde::{Deserialize, Serialize};

/// The normalized directive name recognized by [`compile_character_spellings`].
pub const CHARACTER_SPELLINGS_DIRECTIVE_NAME: &str = "character_spellings";

/// One form of spelling: the text that begins it, and what follows that text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterSpelling {
    pub open: String,
    pub rest: SpellingRest,
}

/// What stands behind the opening text of a [`CharacterSpelling`], and the code point it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellingRest {
    /// Nothing: the opening text is the whole spelling.
    Value(u32),
    /// The code point in digits of `base`, behind `lead` and before `close`, at most `most` of them. With `blanks`,
    /// spaces and tabs may stand behind the opening text and before the closing one.
    Digits { base: u32, lead: String, close: String, most: Option<usize>, blanks: bool },
    /// One character, from `first` to `last` where they are given. Its code point is taken in upper case (ASCII) with
    /// `upper`, then masked by `and`, then inverted at the bits of `xor`.
    Character { first: Option<char>, last: Option<char>, upper: bool, and: Option<u32>, xor: Option<u32> },
}

impl SpellingRest {
    fn read(&self, rest: &str) -> Option<u32> {
        match self {
            Self::Value(value) => rest.is_empty().then_some(*value),
            Self::Digits { base, lead, close, most, blanks } => {
                let blank = |c: char| *blanks && matches!(c, ' ' | '\t');
                let digits = rest
                    .strip_suffix(close.as_str())?
                    .trim_matches(blank)
                    .strip_prefix(lead.as_str())?;
                // `from_str_radix` alone would take a sign.
                let in_base = !digits.is_empty() && digits.chars().all(|c| c.is_digit(*base));
                if !in_base || most.is_some_and(|most| digits.len() > most) {
                    return None;
                }
                u32::from_str_radix(digits, *base).ok()
            }
            Self::Character { first, last, upper, and, xor } => {
                let only = single_character(rest)?;
                if first.is_some_and(|first| only < first) || last.is_some_and(|last| only > last) {
                    return None;
                }
                let code = u32::from(if *upper { only.to_ascii_uppercase() } else { only });
                Some((code & and.unwrap_or(u32::MAX)) ^ xor.unwrap_or(0))
            }
        }
    }
}

fn single_character(text: &str) -> Option<char> {
    let mut characters = text.chars();
    let only = characters.next()?;
    characters.next().is_none().then_some(only)
}

/// The code point that `text` names under the declared `spellings`, or `None` when it names no character. The table is
/// ordered, longest opening first ([`parse_character_spellings_payload`]).
pub fn code_point(spellings: &[CharacterSpelling], text: &str) -> Option<u32> {
    let Some(deciding) = spellings.iter().find(|spelling| text.starts_with(spelling.open.as_str())) else {
        return single_character(text).map(u32::from);
    };
    let rest = &text[deciding.open.len()..];
    spellings
        .iter()
        .filter(|spelling| spelling.open == deciding.open)
        .find_map(|spelling| spelling.rest.read(rest))
}

/// The table of a grammar as every parser state of it holds it: one allocation, handed on by pointer, and none for a
/// grammar that declares no table.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SharedCharacterSpellings(Option<std::sync::Arc<[CharacterSpelling]>>);

impl From<Vec<CharacterSpelling>> for SharedCharacterSpellings {
    fn from(spellings: Vec<CharacterSpelling>) -> Self {
        Self((!spellings.is_empty()).then(|| spellings.into()))
    }
}

impl std::ops::Deref for SharedCharacterSpellings {
    type Target = [CharacterSpelling];
    fn deref(&self) -> &Self::Target {
        self.0.as_deref().unwrap_or(&[])
    }
}

/// Scan a grammar's semantic annotations for the grammar-level `@character_spellings:` directive: empty when the grammar
/// declares none. Identical duplicates are allowed, conflicting ones are a hard error, as for `@comments`.
pub fn compile_character_spellings(annotations: &Annotations) -> Result<Vec<CharacterSpelling>, String> {
    let mut declared: Option<Vec<CharacterSpelling>> = None;
    let rule_level = annotations.semantic_annotations.iter().flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        if !annotation
            .name()
            .is_some_and(|name| name.trim().eq_ignore_ascii_case(CHARACTER_SPELLINGS_DIRECTIVE_NAME))
        {
            continue;
        }
        let parsed = parse_character_spellings_payload(annotation.ast())?;
        if declared.as_ref().is_some_and(|prior| *prior != parsed) {
            return Err(format!(
                "@{CHARACTER_SPELLINGS_DIRECTIVE_NAME}: declared more than once with different payloads. Declare how the language spells a character once."
            ));
        }
        declared = Some(parsed);
    }
    Ok(declared.unwrap_or_default())
}

/// Parses one `@character_spellings:` payload. `pub(crate)` so the annotation validator lints the payload through the
/// SAME parser that codegen compiles it with.
pub(crate) fn parse_character_spellings_payload(ast: &UnifiedSemanticAST) -> Result<Vec<CharacterSpelling>, String> {
    let items = match ast.structured_value() {
        Some(UnifiedSemanticValue::Array(items)) => items,
        other => {
            return Err(format!(
                "@{CHARACTER_SPELLINGS_DIRECTIVE_NAME}: expects the list of the language's spellings, each {{ open: \"…\", … }}; got {other:?}."
            ));
        }
    };
    let mut spellings: Vec<CharacterSpelling> = Vec::with_capacity(items.len());
    for item in items {
        let spelling = read_spelling(item).map_err(|err| format!("@{CHARACTER_SPELLINGS_DIRECTIVE_NAME}: {err}"))?;
        if spellings.contains(&spelling) {
            return Err(format!(
                "@{CHARACTER_SPELLINGS_DIRECTIVE_NAME}: one form that opens with {:?} is declared twice.",
                spelling.open
            ));
        }
        spellings.push(spelling);
    }
    // A stable sort: forms of one opening keep the order the grammar gives them.
    spellings.sort_by_key(|spelling| std::cmp::Reverse(spelling.open.len()));
    Ok(spellings)
}

fn read_spelling(item: &UnifiedSemanticValue) -> Result<CharacterSpelling, String> {
    const KEYS: [&str; 12] =
        ["open", "value", "base", "lead", "close", "most", "blanks", "first", "last", "upper", "and", "xor"];
    let properties = object_properties(item).ok_or_else(|| format!("the element {item:?} is no object"))?;
    for (at, property) in properties.iter().enumerate() {
        if !KEYS.contains(&property.key.as_str()) {
            return Err(format!("unknown key '{}'; a form has {}", property.key, KEYS.join(", ")));
        }
        if properties[..at].iter().any(|earlier| earlier.key == property.key) {
            return Err(format!("'{}' is given twice in one form", property.key));
        }
    }
    let given = |key: &str| properties.iter().find(|property| property.key == key).map(|property| &property.value);
    let text = |key: &str| -> Result<Option<String>, String> {
        given(key)
            .map(|value| scalar_text(value).map(str::to_string).ok_or_else(|| format!("'{key}' is not a text")))
            .transpose()
    };
    let number = |key: &str| -> Result<Option<u32>, String> {
        text(key)?.map(|text| text.parse::<u32>().map_err(|_| format!("'{key}' is not a number: {text:?}"))).transpose()
    };
    let character = |key: &str| -> Result<Option<char>, String> {
        text(key)?
            .map(|text| single_character(&text).ok_or_else(|| format!("'{key}' is not one character: {text:?}")))
            .transpose()
    };
    let truth = |key: &str| match given(key) {
        None => Ok(false),
        Some(UnifiedSemanticValue::Boolean(value)) => Ok(*value),
        Some(other) => Err(format!("'{key}' is true or false, not {other:?}")),
    };
    let open = text("open")?
        .filter(|open| !open.is_empty())
        .ok_or_else(|| "a form needs the text 'open' that begins the spelling".to_string())?;
    let only = |allowed: &[&str], what: &str| match properties
        .iter()
        .find(|property| property.key != "open" && !allowed.contains(&property.key.as_str()))
    {
        Some(stray) => Err(format!("the form that opens with {open:?} {what}, so '{}' has no meaning in it", stray.key)),
        None => Ok(()),
    };
    let rest = if let Some(value) = number("value")? {
        only(&["value"], "names one character by 'value'")?;
        if char::from_u32(value).is_none() {
            return Err(format!("'value' is no character: {value}"));
        }
        SpellingRest::Value(value)
    } else if let Some(base) = number("base")? {
        only(&["base", "lead", "close", "most", "blanks"], "reads digits by 'base'")?;
        if !(2..=36).contains(&base) {
            return Err(format!("'base' is from 2 to 36, not {base}"));
        }
        let most = number("most")?.map(|most| most as usize);
        if most == Some(0) {
            return Err("'most' is at least 1".to_string());
        }
        SpellingRest::Digits {
            base,
            lead: text("lead")?.unwrap_or_default(),
            close: text("close")?.unwrap_or_default(),
            most,
            blanks: truth("blanks")?,
        }
    } else {
        only(&["first", "last", "upper", "and", "xor"], "has neither 'value' nor 'base', so it reads one character")?;
        SpellingRest::Character {
            first: character("first")?,
            last: character("last")?,
            upper: truth("upper")?,
            and: number("and")?,
            xor: number("xor")?,
        }
    };
    Ok(CharacterSpelling { open, rest })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::ast_pipeline::SemanticAnnotation;

    pub(crate) fn table(payload: &str) -> Result<Vec<CharacterSpelling>, String> {
        parse_character_spellings_payload(&UnifiedSemanticAST::from_named_payload(
            CHARACTER_SPELLINGS_DIRECTIVE_NAME,
            payload,
        ))
    }

    /// Spellings of no language: what the engine reads comes from the table alone.
    const INVENTED: &str = r#"[
        { open: "%", base: 10, most: 3 }, { open: "%" },
        { open: "%(", close: ")", base: 36, blanks: true }, { open: "%tab", value: 9 },
        { open: "&", first: "a", last: "f", upper: true, xor: 64 }, { open: "&", and: 15 },
        { open: "<", lead: "=", close: ">", base: 2 }
    ]"#;

    #[test]
    fn a_grammar_that_declares_nothing_has_single_characters_alone() {
        assert_eq!(compile_character_spellings(&Annotations::default()), Ok(Vec::new()));
        for (text, wanted) in [("a", Some(97)), ("\\", Some(92)), ("é", Some(0xe9)), ("\u{10FFFF}", Some(0x10FFFF))] {
            assert_eq!(code_point(&[], text), wanted, "{text}");
        }
        for text in ["", "ab", "\\n", "\\x41", "\\101", "\\cA", "\\\\", "&#65;", "%41", "$41", "'A'", "U+41", "0x41"] {
            assert_eq!(code_point(&[], text), None, "{text}");
        }
    }

    #[test]
    fn the_declared_table_decides_what_a_spelling_names() {
        let invented = table(INVENTED).expect("a table");
        for (text, wanted) in [
            ("%65", Some(65)),
            ("%655", Some(655)),
            ("%6555", None),
            ("%x", Some(120)),
            ("%7", Some(7)), // the first form of one opening that reads it
            ("%tab", Some(9)),
            ("%tabs", None),
            ("%(Z)", Some(35)),
            ("%( \t10 )", Some(36)),
            ("%()", None),
            ("%(+1)", None),
            ("%(", None), // the longest opening decides, though `%` alone would read `(`
            ("&a", Some(1)),
            ("&g", Some(7)), // out of the first form's range, so the second reads it
            ("&é", Some(9)),
            ("&", None),
            ("&ab", None),
            ("<=101>", Some(5)),
            ("<101>", None),
            ("<=102>", None),
            ("<= 101>", None), // no blanks declared
            ("%(ZZZZZZZZZ)", None), // wider than a code point can be
            ("q", Some(113)),
            ("qq", None),
        ] {
            assert_eq!(code_point(&invented, text), wanted, "{text}");
        }
    }

    #[test]
    fn a_wrong_table_is_refused_with_its_reason() {
        for (payload, reason) in [
            (r#"{ open: "%" }"#, "expects the list"),
            (r#"["%"]"#, "is no object"),
            (r#"[{ value: 9 }]"#, "needs the text 'open'"),
            (r#"[{ open: "" }]"#, "needs the text 'open'"),
            (r#"[{ open: "%", radix: 16 }]"#, "unknown key 'radix'"),
            (r#"[{ open: "%", base: 1 }]"#, "from 2 to 36"),
            (r#"[{ open: "%", base: x }]"#, "'base' is not a number"),
            (r#"[{ open: "%", base: 16, most: 0 }]"#, "at least 1"),
            (r#"[{ open: "%", base: 16, value: 1 }]"#, "'base' has no meaning"),
            (r#"[{ open: "%", base: 16, xor: 1 }]"#, "'xor' has no meaning"),
            (r#"[{ open: "%", close: ")" }]"#, "'close' has no meaning"),
            (r#"[{ open: "%", value: 55296 }]"#, "no character"),
            (r#"[{ open: "%", first: "ab" }]"#, "not one character"),
            (r#"[{ open: "%", upper: maybe }]"#, "true or false"),
            (r#"[{ open: "%" }, { open: "%" }]"#, "declared twice"),
        ] {
            let refused = table(payload).expect_err(payload);
            assert!(refused.contains(reason), "{payload}: {refused}");
        }
    }

    #[test]
    fn one_declaration_stands_and_two_different_ones_do_not() {
        let declaring = |payloads: &[&str]| {
            let mut annotations = Annotations::default();
            annotations.semantic_annotations.insert(
                "entry_rule".to_string(),
                payloads
                    .iter()
                    .map(|payload| SemanticAnnotation::Named {
                        name: CHARACTER_SPELLINGS_DIRECTIVE_NAME.to_string(),
                        ast: UnifiedSemanticAST::from_named_payload(CHARACTER_SPELLINGS_DIRECTIVE_NAME, payload),
                    })
                    .collect(),
            );
            compile_character_spellings(&annotations)
        };
        assert_eq!(declaring(&[INVENTED, INVENTED]), table(INVENTED));
        let refused = declaring(&[INVENTED, r#"[{ open: "%" }]"#]).expect_err("two tables");
        assert!(refused.contains("more than once"), "{refused}");
    }
}
