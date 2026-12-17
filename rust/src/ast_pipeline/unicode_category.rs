//! `ENGINE-UNIVERSAL-SERVICES.144` — one character of a Unicode general category, as a native terminal.
//!
//! A grammar refers to `builtin_unicode_<CATEGORY>`, where the suffix is a general category's short name in the
//! Unicode Character Database (`L`, `Lu`, `Nd`, `Pc`, …), and defines no rule of that name. The reference reads one
//! character of that category and nothing else: no layout is skipped, as for `builtin_any_char`.
//!
//! The table is Unicode 17.0's: `regex-syntax`'s own (`\p{Nd}` read through its public parser), which holds Unicode 16.0 in
//! the locked dependency, with the 4,804 characters whose category Unicode 17.0 gave or changed ([`UNICODE_17`]). A regex
//! terminal that names a category reads the dependency's table and differs from a native one on those characters alone.
//! Surrogates (`Cs`) are no category here: a text that is valid UTF-8 holds none.

use std::sync::OnceLock;

/// The prefix of the native names. `builtin_` keeps an ordinary rule from shadowing one.
pub const NATIVE_PREFIX: &str = "builtin_unicode_";

macro_rules! categories {
    ($($name:ident),+ $(,)?) => {
        /// A general category, or a union of some that the Unicode Standard names (`C`, `L`, `LC`, `M`, `N`, `P`, `S`, `Z`).
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum UnicodeCategory { $($name),+ }

        impl UnicodeCategory {
            /// Every category, in the order of the declaration.
            pub const ALL: &'static [UnicodeCategory] = &[$(UnicodeCategory::$name),+];

            /// The short name of the Unicode Character Database.
            pub fn short_name(self) -> &'static str {
                match self { $(UnicodeCategory::$name => stringify!($name)),+ }
            }
        }
    };
}
categories!(
    C, Cc, Cf, Cn, Co, L, LC, Ll, Lm, Lo, Lt, Lu, M, Mc, Me, Mn, N, Nd, Nl, No, P, Pc, Pd, Pe, Pf, Pi, Po, Ps, S, Sc,
    Sk, Sm, So, Z, Zl, Zp, Zs,
);

const COUNT: usize = UnicodeCategory::ALL.len();

/// What Unicode 17.0 changed: the characters whose basic category is not the one Unicode 16.0 gives, 4,803 newly assigned
/// and U+0295, `Ll` before. Read on 2026-12-16 from PCRE2 10.47 (Unicode 16.0) and 10.48 (Unicode 17.0), each asked for
/// the category of every character. It goes when the locked `regex-syntax` holds Unicode 17.0; a test says when.
const UNICODE_17: &[(char, char, UnicodeCategory)] = {
    use UnicodeCategory::*;
    &[
        ('\u{295}', '\u{295}', Lo), ('\u{88f}', '\u{88f}', Lo), ('\u{c5c}', '\u{c5c}', Lo), ('\u{cdc}', '\u{cdc}', Lo),
        ('\u{1acf}', '\u{1add}', Mn), ('\u{1ae0}', '\u{1aeb}', Mn), ('\u{20c1}', '\u{20c1}', Sc),
        ('\u{2b96}', '\u{2b96}', So), ('\u{a7ce}', '\u{a7ce}', Lu), ('\u{a7cf}', '\u{a7cf}', Ll),
        ('\u{a7d2}', '\u{a7d2}', Lu), ('\u{a7d4}', '\u{a7d4}', Lu), ('\u{a7f1}', '\u{a7f1}', Lm),
        ('\u{fbc3}', '\u{fbd2}', So), ('\u{fd90}', '\u{fd91}', So), ('\u{fdc8}', '\u{fdce}', So),
        ('\u{10940}', '\u{10959}', Lo), ('\u{10ec5}', '\u{10ec5}', Lm), ('\u{10ec6}', '\u{10ec7}', Lo),
        ('\u{10ed0}', '\u{10ed0}', Po), ('\u{10ed1}', '\u{10ed8}', So), ('\u{10efa}', '\u{10efb}', Mn),
        ('\u{11b60}', '\u{11b60}', Mn), ('\u{11b61}', '\u{11b61}', Mc), ('\u{11b62}', '\u{11b64}', Mn),
        ('\u{11b65}', '\u{11b65}', Mc), ('\u{11b66}', '\u{11b66}', Mn), ('\u{11b67}', '\u{11b67}', Mc),
        ('\u{11db0}', '\u{11dd8}', Lo), ('\u{11dd9}', '\u{11dd9}', Lm), ('\u{11dda}', '\u{11ddb}', Lo),
        ('\u{11de0}', '\u{11de9}', Nd), ('\u{16ea0}', '\u{16eb8}', Lu), ('\u{16ebb}', '\u{16ed3}', Ll),
        ('\u{16ff2}', '\u{16ff3}', Lm), ('\u{16ff4}', '\u{16ff6}', Nl), ('\u{187f8}', '\u{187ff}', Lo),
        ('\u{18d09}', '\u{18d1e}', Lo), ('\u{18d80}', '\u{18df2}', Lo), ('\u{1ccfa}', '\u{1ccfc}', So),
        ('\u{1ceba}', '\u{1ced0}', So), ('\u{1cee0}', '\u{1ceef}', So), ('\u{1cef0}', '\u{1cef0}', Sm),
        ('\u{1e6c0}', '\u{1e6de}', Lo), ('\u{1e6e0}', '\u{1e6e2}', Lo), ('\u{1e6e3}', '\u{1e6e3}', Mn),
        ('\u{1e6e4}', '\u{1e6e5}', Lo), ('\u{1e6e6}', '\u{1e6e6}', Mn), ('\u{1e6e7}', '\u{1e6ed}', Lo),
        ('\u{1e6ee}', '\u{1e6ef}', Mn), ('\u{1e6f0}', '\u{1e6f4}', Lo), ('\u{1e6f5}', '\u{1e6f5}', Mn),
        ('\u{1e6fe}', '\u{1e6fe}', Lo), ('\u{1e6ff}', '\u{1e6ff}', Lm), ('\u{1f6d8}', '\u{1f6d8}', So),
        ('\u{1f777}', '\u{1f77a}', So), ('\u{1f8d0}', '\u{1f8d8}', Sm), ('\u{1fa54}', '\u{1fa57}', So),
        ('\u{1fa8a}', '\u{1fa8a}', So), ('\u{1fa8e}', '\u{1fa8e}', So), ('\u{1fac8}', '\u{1fac8}', So),
        ('\u{1facd}', '\u{1facd}', So), ('\u{1faea}', '\u{1faea}', So), ('\u{1faef}', '\u{1faef}', So),
        ('\u{1fbfa}', '\u{1fbfa}', So), ('\u{2b73a}', '\u{2b73f}', Lo), ('\u{2cea2}', '\u{2cead}', Lo),
        ('\u{323b0}', '\u{33479}', Lo),
    ]
};

impl UnicodeCategory {
    /// The category that a reference names, or `None` when the name is no native category.
    pub fn of_reference(reference: &str) -> Option<Self> {
        let name = reference.strip_prefix(NATIVE_PREFIX)?;
        Self::ALL.iter().copied().find(|category| category.short_name() == name)
    }

    /// Whether a basic category is this one, or one of those this union holds.
    fn holds(self, basic: UnicodeCategory) -> bool {
        match self {
            UnicodeCategory::LC => matches!(basic, UnicodeCategory::Lu | UnicodeCategory::Ll | UnicodeCategory::Lt),
            _ => basic.short_name().starts_with(self.short_name()),
        }
    }

    /// The category in the table of the locked `regex-syntax`.
    fn dependency_class(self) -> regex_syntax::hir::ClassUnicode {
        use regex_syntax::hir::{Class, ClassUnicode, ClassUnicodeRange, HirKind};
        let pattern = format!("\\p{{{}}}", self.short_name());
        let hir = regex_syntax::parse(&pattern).expect("regex-syntax knows every general category by its short name");
        match hir.kind() {
            HirKind::Class(Class::Unicode(class)) => class.clone(),
            // a category of one character is read as a literal
            HirKind::Literal(literal) => ClassUnicode::new(
                std::str::from_utf8(&literal.0).expect("a category is characters").chars().map(|ch| ClassUnicodeRange::new(ch, ch)),
            ),
            other => unreachable!("a general category is a class of characters, not {other:?}"),
        }
    }

    /// The characters, as ascending ranges that do not touch.
    pub fn ranges(self) -> &'static [(char, char)] {
        static TABLES: [OnceLock<Vec<(char, char)>>; COUNT] = [const { OnceLock::new() }; COUNT];
        TABLES[self as usize].get_or_init(|| {
            use regex_syntax::hir::{ClassUnicode, ClassUnicodeRange};
            let range = |&(first, last, _): &(char, char, UnicodeCategory)| ClassUnicodeRange::new(first, last);
            let mut class = self.dependency_class();
            class.difference(&ClassUnicode::new(UNICODE_17.iter().map(range)));
            class.union(&ClassUnicode::new(UNICODE_17.iter().filter(|row| self.holds(row.2)).map(range)));
            class.ranges().iter().map(|r| (r.start(), r.end())).collect()
        })
    }

    /// Whether the character belongs to the category.
    pub fn contains(self, ch: char) -> bool {
        self.ranges()
            .binary_search_by(|&(first, last)| {
                if last < ch {
                    std::cmp::Ordering::Less
                } else if first > ch {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .is_ok()
    }

    /// The members below U+0080, one bit for each: an emitted parser answers for them from this constant.
    pub fn ascii_members(self) -> u128 {
        (0u8..0x80).filter(|&b| self.contains(b as char)).fold(0, |set, b| set | 1 << b)
    }

    /// The bytes a member's UTF-8 form can begin with. The lead byte does not fall while the character rises, so a range
    /// gives every byte between those of its two ends.
    pub fn first_bytes(self) -> std::collections::BTreeSet<u8> {
        let lead = |ch: char| ch.encode_utf8(&mut [0; 4]).as_bytes()[0];
        self.ranges()
            .iter()
            .flat_map(|&(first, last)| (lead(first)..=lead(last)).filter(|b| !(0x80..0xC2).contains(b)))
            .collect()
    }

    /// The member at `index`, counted over all ranges; `None` past the last one.
    pub fn nth(self, mut index: usize) -> Option<char> {
        for &(first, last) in self.ranges() {
            let size = (first..=last).count();
            if index < size {
                return (first..=last).nth(index);
            }
            index -= size;
        }
        None
    }

    /// The number of members.
    pub fn len(self) -> usize {
        self.ranges().iter().map(|&(first, last)| (first..=last).count()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_has_a_table_and_a_name_of_its_own() {
        for &category in UnicodeCategory::ALL {
            let reference = format!("{NATIVE_PREFIX}{}", category.short_name());
            assert_eq!(UnicodeCategory::of_reference(&reference), Some(category));
            assert!(category.len() > 0, "{reference} has no member");
            assert!(category.ranges().windows(2).all(|w| w[0].1 < w[1].0), "{reference}: ranges ascend");
        }
        for unknown in ["builtin_unicode_", "builtin_unicode_Cs", "builtin_unicode_nd", "builtin_unicode_Letter", "builtin_any_char", "Nd"] {
            assert_eq!(UnicodeCategory::of_reference(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn a_character_belongs_to_one_basic_category_and_to_its_unions() {
        use UnicodeCategory::*;
        let basic = [Cc, Cf, Cn, Co, Ll, Lm, Lo, Lt, Lu, Mc, Me, Mn, Nd, Nl, No, Pc, Pd, Pe, Pf, Pi, Po, Ps, Sc, Sk, Sm, So, Zl, Zp, Zs];
        assert_eq!(basic.iter().map(|c| c.len()).sum::<usize>(), 0x110000 - 0x800, "every character but the surrogates, once");
        for (ch, want, union) in [('é', Ll, L), ('×', Sm, S), ('²', No, N), ('€', Sc, S), ('\u{a0}', Zs, Z), ('٣', Nd, N), ('_', Pc, P), ('ʰ', Lm, L), ('\u{301}', Mn, M)] {
            assert_eq!(basic.iter().copied().filter(|c| c.contains(ch)).collect::<Vec<_>>(), [want], "{ch:?}");
            assert!(union.contains(ch), "{ch:?}");
        }
        assert!(LC.contains('A') && LC.contains('ǅ') && !LC.contains('ʰ'));
    }

    /// The additions are needed while the dependency holds Unicode 16.0, and each of them changes something. When this fails
    /// after a move of `regex-syntax`, its table holds Unicode 17.0: remove `UNICODE_17` and read the dependency alone.
    #[test]
    fn unicode_17_is_read_and_the_dependency_does_not_hold_it_yet() {
        use UnicodeCategory::*;
        assert_eq!(UNICODE_17.iter().map(|&(first, last, _)| (first..=last).count()).sum::<usize>(), 4804);
        assert!(UNICODE_17.windows(2).all(|w| w[0].1 < w[1].0), "ascending");
        for &(first, last, category) in UNICODE_17 {
            let old = category.dependency_class();
            assert!(old.ranges().iter().all(|r| r.end() < first || r.start() > last), "{first:?}: the dependency holds it in {category:?}");
            assert!(category.contains(first) && category.contains(last), "{first:?}");
        }
        // a letter of Sidetic, of Beria Erfe, a Han character and a digit of Tolong Siki; the letter that was lower case
        for (ch, want, union) in [('\u{10940}', Lo, L), ('\u{16ea0}', Lu, LC), ('\u{323b0}', Lo, L), ('\u{11de0}', Nd, N), ('\u{295}', Lo, L)] {
            assert!(want.contains(ch) && union.contains(ch) && !Cn.contains(ch) && !Ll.contains(ch), "{ch:?}");
        }
        assert!(!LC.contains('\u{295}'));
        assert_eq!((L.len(), Nd.len()), (145_620 + 52, 760 + 10), "PCRE2 10.48 reads 145,620 letters and 760 digits from U+0080 on");
    }

    #[test]
    fn the_ascii_constant_and_the_first_bytes_hold_every_member() {
        for &category in UnicodeCategory::ALL {
            let (ascii, first) = (category.ascii_members(), category.first_bytes());
            for &(a, b) in category.ranges() {
                for ch in [a, b] {
                    let lead = ch.to_string().as_bytes()[0];
                    assert!(first.contains(&lead), "{category:?} {ch:?}");
                    if ch.is_ascii() {
                        assert!(ascii >> (ch as u32) & 1 == 1, "{category:?} {ch:?}");
                    }
                }
            }
            assert_eq!(ascii.count_ones() as usize, (0u8..0x80).filter(|&b| category.contains(b as char)).count());
            assert_eq!(category.nth(0), Some(category.ranges()[0].0));
            assert_eq!(category.nth(category.len() - 1), category.ranges().last().map(|r| r.1));
            assert_eq!(category.nth(category.len()), None);
        }
    }
}
