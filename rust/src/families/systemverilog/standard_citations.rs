//! What the preprocessor's own messages cite (`SV-CORPUS-GRAD.13c.2v.26`, svpp release `1.0.14`).
//!
//! A refusal is read by someone who asked for one standard. Until `1.0.14` the stage and the tree reader wrote their
//! citations inline, from IEEE 1800-2017, under every profile: `verilog_2005` and `sv_2023` read a section of a standard
//! they did not ask for, one section number was wrong in every edition, and some sentences no longer exist in 1800-2023.
//!
//! So a message's citation is a [`Rule`], and each rule says what each standard says. Both readers call this table, so the
//! reader switch deletes call sites and nothing else. `expander::refusal_citations` reads every cell against the standards'
//! text in this repository, and holds that no production message of this family cites a standard from anywhere else.
//!
//! A cell names the standard it is read under. It names another only to say how the two differ, and the test lists those.

use super::keyword_versions::{version_for_profile, KeywordVersion};

/// The standard a parse profile reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standard {
    V2005,
    Sv2017,
    Sv2023,
}

impl Standard {
    pub const ALL: [Standard; 3] = [Standard::V2005, Standard::Sv2017, Standard::Sv2023];

    pub fn of_version(version: KeywordVersion) -> Standard {
        match version {
            KeywordVersion::Verilog1995
            | KeywordVersion::Verilog2001NoConfig
            | KeywordVersion::Verilog2001
            | KeywordVersion::Verilog2005 => Standard::V2005,
            KeywordVersion::Sv2023 => Standard::Sv2023,
            KeywordVersion::Sv2005 | KeywordVersion::Sv2009 | KeywordVersion::Sv2012 | KeywordVersion::Sv2017 => Standard::Sv2017,
        }
    }

    pub fn of_profile(profile: Option<&str>) -> Standard {
        Standard::of_version(version_for_profile(profile))
    }
}

/// A rule a preprocessor message rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    EndKeywordsUnpaired,
    BeginKeywordsNotQuoted,
    BeginKeywordsUnknownSpecifier,
    BeginKeywordsNotInEdition,
    EscapedWordIsNoKeyword,
    MacroTokenOutsideMacroText,
    MacroCallParentheses,
    UndefinedMacro,
    BacktickWithoutName,
    StringInActuals,
    StringOnOneLine,
    /// `SV-CORPUS-GRAD.13c.2v.67` (ledger `SVPP-0065`): what the compiler ignores still follows the lexical conventions
    IgnoredBlockLexical,
    PairInActuals,
    EscapedIdentifierEnds,
    EscapedIdentifierInActuals,
    IncludeNesting,
    BlockCommentInMacroText,
    ProtectedEnvelopeUnclosed,
    DirectiveAsMacroName,
    MacroTextSplitAcrossString,
    EmptyFormalList,
    CommentInFormalList,
    IncludeOperand,
    RecursiveMacro,
    TooManyActuals,
    TooFewActuals,
    MalformedDefine,
    MalformedUndef,
    MalformedUndefineall,
    MalformedInclude,
    MalformedTimescale,
    MalformedDefaultNettype,
    MalformedUnconnectedDrive,
    MalformedCelldefine,
    MalformedPragma,
    MalformedLine,
    MalformedResetall,
    MalformedKeywordsRegion,
    MalformedOtherDirective,
    ConditionalOrphan,
    ConditionalUnterminated,
}

impl Rule {
    pub const ALL: [Rule; 41] = [
        Rule::EndKeywordsUnpaired,
        Rule::BeginKeywordsNotQuoted,
        Rule::BeginKeywordsUnknownSpecifier,
        Rule::BeginKeywordsNotInEdition,
        Rule::EscapedWordIsNoKeyword,
        Rule::MacroTokenOutsideMacroText,
        Rule::MacroCallParentheses,
        Rule::UndefinedMacro,
        Rule::BacktickWithoutName,
        Rule::StringInActuals,
        Rule::StringOnOneLine,
        Rule::IgnoredBlockLexical,
        Rule::PairInActuals,
        Rule::EscapedIdentifierEnds,
        Rule::EscapedIdentifierInActuals,
        Rule::IncludeNesting,
        Rule::BlockCommentInMacroText,
        Rule::ProtectedEnvelopeUnclosed,
        Rule::DirectiveAsMacroName,
        Rule::MacroTextSplitAcrossString,
        Rule::EmptyFormalList,
        Rule::CommentInFormalList,
        Rule::IncludeOperand,
        Rule::RecursiveMacro,
        Rule::TooManyActuals,
        Rule::TooFewActuals,
        Rule::MalformedDefine,
        Rule::MalformedUndef,
        Rule::MalformedUndefineall,
        Rule::MalformedInclude,
        Rule::MalformedTimescale,
        Rule::MalformedDefaultNettype,
        Rule::MalformedUnconnectedDrive,
        Rule::MalformedCelldefine,
        Rule::MalformedPragma,
        Rule::MalformedLine,
        Rule::MalformedResetall,
        Rule::MalformedKeywordsRegion,
        Rule::MalformedOtherDirective,
        Rule::ConditionalOrphan,
        Rule::ConditionalUnterminated,
    ];

    /// What this rule's message cites, read under `standard`.
    pub fn cite(self, standard: Standard) -> &'static str {
        use Standard::{Sv2017, Sv2023, V2005};
        match (self, standard) {
            (Rule::EndKeywordsUnpaired, V2005) => "IEEE 1364-2005 §19.11: \"Each `begin_keywords directive must be paired with an `end_keywords directive\"",
            (Rule::EndKeywordsUnpaired, Sv2017) => "IEEE 1364-2005 §19.11: \"Each `begin_keywords directive must be paired with an `end_keywords directive\"; IEEE 1800-2017 §22.14 speaks of \"the matching `end_keywords directive\"",
            (Rule::EndKeywordsUnpaired, Sv2023) => "IEEE 1364-2005 §19.11: \"Each `begin_keywords directive must be paired with an `end_keywords directive\"; IEEE 1800-2023 §22.14 speaks of \"the matching `end_keywords directive\"",

            (Rule::BeginKeywordsNotQuoted, V2005) => "IEEE 1364-2005 §19.11 Syntax 19-10: keywords_directive ::= `begin_keywords \"version_specifier\"",
            (Rule::BeginKeywordsNotQuoted, Sv2017) => "IEEE 1800-2017 §22.14 Syntax 22-10: keywords_directive ::= `begin_keywords \"version_specifier\"",
            (Rule::BeginKeywordsNotQuoted, Sv2023) => "IEEE 1800-2023 §22.14 Syntax 22-10: keywords_directive ::= `begin_keywords \"version_specifier\"",

            (Rule::BeginKeywordsUnknownSpecifier, V2005) => "IEEE 1364-2005 §19.11: \"It shall be an error if an implementation does not recognize the version_specifier used with the `begin_keywords directive\"",
            (Rule::BeginKeywordsUnknownSpecifier, Sv2017) => "IEEE 1800-2017 §22.14: \"It shall be an error if an implementation does not recognize the version_specifier used with the `begin_keywords directive\"",
            (Rule::BeginKeywordsUnknownSpecifier, Sv2023) => "IEEE 1800-2023 §22.14: \"It shall be an error if an implementation does not recognize the version_specifier used with the `begin_keywords directive\"",

            (Rule::BeginKeywordsNotInEdition, V2005) => "IEEE 1364-2005 §19.11 Syntax 19-10 enumerates the specifiers per edition",
            (Rule::BeginKeywordsNotInEdition, Sv2017) => "IEEE 1800-2017 §22.14 Syntax 22-10 enumerates the specifiers per edition",
            (Rule::BeginKeywordsNotInEdition, Sv2023) => "IEEE 1800-2023 §22.14 Syntax 22-10 enumerates the specifiers per edition",

            (Rule::EscapedWordIsNoKeyword, V2005) => "IEEE 1364-2005 §3.7.1: an escaped identifier is not interpreted as a keyword",
            (Rule::EscapedWordIsNoKeyword, Sv2017) => "IEEE 1800-2017 §5.6.1: an escaped identifier is not interpreted as a keyword",
            (Rule::EscapedWordIsNoKeyword, Sv2023) => "IEEE 1800-2023 §5.6.1: an escaped identifier is not interpreted as a keyword",

            (Rule::MacroTokenOutsideMacroText, V2005) => "IEEE 1364-2005 §19.3.1 defines no macro-string or paste token",
            (Rule::MacroTokenOutsideMacroText, Sv2017) => "IEEE 1800-2017 §22.5.1 gives these tokens meaning only within the text of a `define",
            (Rule::MacroTokenOutsideMacroText, Sv2023) => "IEEE 1800-2023 §22.5.1 gives these tokens meaning only within the text of a `define",

            (Rule::MacroCallParentheses, V2005) => "IEEE 1364-2005 §19.3.1: \"To use a macro defined with arguments, the name of the text macro shall be followed by a list of actual arguments in parentheses\" (Syntax 19-3: the closing parenthesis is part of the usage)",
            (Rule::MacroCallParentheses, Sv2017) => "IEEE 1800-2017 §22.5.1: \"For a macro with arguments, the parentheses are always required in the macro call, even if all the arguments have defaults\" (Syntax 22-3: the closing parenthesis is part of the usage)",
            (Rule::MacroCallParentheses, Sv2023) => "IEEE 1800-2023 §22.5.1: \"For a macro with arguments, the parentheses are always required in the macro call, even if all the arguments have defaults\" (Syntax 22-3: the closing parenthesis is part of the usage)",

            (Rule::UndefinedMacro, V2005) => "IEEE 1364-2005 §19.3.1 gives a text-macro usage its meaning by substitution (\"Once a text macro name has been defined, it can be used anywhere in a source description\"); no definition in the source description or its context, no substitution (a vendor's own directive is refused here too: clause 19 lists the standard's)",
            (Rule::UndefinedMacro, Sv2017) => "IEEE 1800-2017 §22.5.1 gives a text-macro usage its meaning by substitution (\"Once a text macro name has been defined, it can be used anywhere in the compilation unit where it is defined\"); no definition in the compilation unit or its context, no substitution (a vendor's own directive is refused here too: clause 22 lists the standard's)",
            (Rule::UndefinedMacro, Sv2023) => "IEEE 1800-2023 §22.5.1 gives a text-macro usage its meaning by substitution (\"Once a text macro name has been defined, it can be used anywhere in the compilation unit where it is defined\"); no definition in the compilation unit or its context, no substitution (a vendor's own directive is refused here too: clause 22 lists the standard's)",

            (Rule::BacktickWithoutName, V2005) => "IEEE 1364-2005 clause 19 (\"All Verilog compiler directives are preceded by the (`) character\") and §19.3.1 Syntax 19-3 (`text_macro_usage ::= `text_macro_identifier …`) give the character meaning only before a name",
            (Rule::BacktickWithoutName, Sv2017) => "IEEE 1800-2017 §22.2 (\"All compiler directives are preceded by the (`) character\") and §22.5.1 Syntax 22-3 (`text_macro_usage ::= `text_macro_identifier …`) give the character meaning only before a name",
            (Rule::BacktickWithoutName, Sv2023) => "IEEE 1800-2023 §22.2 (\"All compiler directives are preceded by the (`) character\") and §22.5.1 Syntax 22-3 (`text_macro_usage ::= `text_macro_identifier …`) give the character meaning only before a name",

            (Rule::StringInActuals, V2005) => "IEEE 1364-2005 §19.3.1 Syntax 19-3: an actual argument is an expression, so a `)` inside a string delimits nothing",
            (Rule::StringInActuals, Sv2017) => "IEEE 1800-2017 §22.5.1: a `)` inside double quotes delimits nothing",
            (Rule::StringInActuals, Sv2023) => "IEEE 1800-2023 §22.5.1: a `)` inside double quotes delimits nothing",

            (Rule::IgnoredBlockLexical, V2005) => "IEEE 1364-2005 §19.4: \"Any group of lines that the compiler ignores shall still follow the Verilog HDL lexical conventions for white space, comments, numbers, strings, identifiers, keywords, and operators\"",
            (Rule::IgnoredBlockLexical, Sv2017) => "IEEE 1800-2017 §22.6: \"Any group of lines that the compiler ignores shall still follow the SystemVerilog lexical conventions for white space, comments, numbers, strings, identifiers, keywords, and operators\"",
            (Rule::IgnoredBlockLexical, Sv2023) => "IEEE 1800-2023 §22.6: \"Any block_of_text that the compiler ignores shall still follow the SystemVerilog lexical conventions as specified in Clause 5\"",
            (Rule::StringOnOneLine, V2005) => "IEEE 1364-2005 §3.6: a string is \"contained on a single line\"",
            (Rule::StringOnOneLine, Sv2017) => "IEEE 1800-2017 §5.9: a string literal \"shall be contained in a single line unless the newline character is immediately preceded by a \\ (backslash)\"",
            (Rule::StringOnOneLine, Sv2023) => "IEEE 1800-2023 §5.9: a quoted string \"shall be contained in a single line unless the newline character is immediately preceded by a \\ (backslash)\"",

            (Rule::PairInActuals, V2005) => "IEEE 1364-2005 §19.3.1 Syntax 19-3: an actual argument is an expression, so a `)` inside a matched pair delimits nothing",
            (Rule::PairInActuals, Sv2017) => "IEEE 1800-2017 §22.5.1: a `)` inside a matched pair delimits nothing",
            (Rule::PairInActuals, Sv2023) => "IEEE 1800-2023 §22.5.1: a `)` inside a matched pair delimits nothing",

            (Rule::EscapedIdentifierEnds, V2005) => "IEEE 1364-2005 §3.7.1: \"Escaped identifiers shall start with the backslash character (\\) and end with white space\"",
            (Rule::EscapedIdentifierEnds, Sv2017) => "IEEE 1800-2017 §5.6.1: \"Escaped identifiers shall start with the backslash character (\\) and end with white space\"",
            (Rule::EscapedIdentifierEnds, Sv2023) => "IEEE 1800-2023 §5.6.1: \"Escaped identifiers shall start with the backslash character (\\) and end with white space\"",

            (Rule::EscapedIdentifierInActuals, V2005) => "IEEE 1364-2005 §19.3.1 Syntax 19-3: an actual argument is an expression",
            (Rule::EscapedIdentifierInActuals, Sv2017) => "IEEE 1800-2017 §22.5.1: \"Actual arguments and defaults shall not contain comma or right parenthesis characters outside matched pairs of … or an escaped identifier\"",
            (Rule::EscapedIdentifierInActuals, Sv2023) => "IEEE 1800-2023 §22.5.1: \"Actual arguments and defaults shall not contain comma or right parenthesis characters outside matched pairs of … or an escaped identifier\"",

            (Rule::IncludeNesting, V2005) => "IEEE 1364-2005 §19.5: \"The number of nesting levels for include files shall be finite\" and \"Implementations may limit the maximum number of levels to which include files can be nested, but the limit shall be at least 15\"",
            (Rule::IncludeNesting, Sv2017) => "IEEE 1800-2017 §22.4: \"The number of nesting levels for include files shall be finite. Implementations may limit the maximum number of levels to which include files can be nested, but the limit shall be at least 15\"",
            (Rule::IncludeNesting, Sv2023) => "IEEE 1800-2023 §22.4: \"The number of nesting levels for include files shall be finite. Implementations may limit the maximum number of levels to which include files can be nested, but the limit shall be at least 15\"",

            (Rule::BlockCommentInMacroText, V2005) => "IEEE 1364-2005 §19.3.1: \"The first newline not preceded by a backslash shall end the macro text\", and the text \"shall not be split across\" a comment",
            (Rule::BlockCommentInMacroText, Sv2017) => "IEEE 1800-2017 §22.5.1: the first newline not preceded by a backslash ends the macro text, and the text \"shall not be split across\" a comment; IEEE 1800-2023 §22.5.1 lets a block comment carry the text across its newlines — that reading is selected by --profile sv_2023",
            (Rule::BlockCommentInMacroText, Sv2023) => "IEEE 1800-2023 §22.5.1: \"the newline characters in the block comment are not required to be preceded by a backslash\", and the comment never closes",

            (Rule::ProtectedEnvelopeUnclosed, V2005) => "IEEE 1364-2005 §28.1: \"The end_protected pragma expression is said to close the envelope and shall be associated with the most recent begin_protected that has not already been closed\"",
            (Rule::ProtectedEnvelopeUnclosed, Sv2017) => "IEEE 1800-2017 §34.2: \"The end_protected pragma expression is said to close the envelope and shall be associated with the most recent begin_protected that has not already been closed\"",
            (Rule::ProtectedEnvelopeUnclosed, Sv2023) => "IEEE 1800-2023 §34.2: \"The end_protected pragma expression is said to close the envelope and shall be associated with the most recent begin_protected that has not already been closed\"",

            (Rule::DirectiveAsMacroName, V2005) => "IEEE 1364-2005 §19.3.1: \"All compiler directives shall be considered predefined macro names; it shall be illegal to redefine a compiler directive as a macro name\"",
            (Rule::DirectiveAsMacroName, Sv2017) => "IEEE 1800-2017 §22.5.1: \"All compiler directives shall be considered predefined macro names; it shall be illegal to redefine a compiler directive as a macro name\"",
            (Rule::DirectiveAsMacroName, Sv2023) => "IEEE 1800-2023 §22.5.1: \"It shall be illegal to redefine a compiler directive as a macro name\"",

            (Rule::MacroTextSplitAcrossString, V2005) => "IEEE 1364-2005 §19.3.1: \"The text specified for macro text shall not be split across the following lexical tokens: … Strings\" (the standard's own illegal example is `define first_half \"start of string)",
            (Rule::MacroTextSplitAcrossString, Sv2017) => "IEEE 1800-2017 §22.5.1: \"The text specified for macro text shall not be split across the following lexical tokens: … String literals\" (the standard's own illegal example is `define first_half \"start of string)",
            (Rule::MacroTextSplitAcrossString, Sv2023) => "IEEE 1800-2023 §22.5.1: \"The text specified for macro text shall not be split across the following lexical tokens: … String literals\" (the standard's own illegal example is `define first_half \"start of string)",

            (Rule::EmptyFormalList, V2005) => "IEEE 1364-2005 §19.3.1 Syntax 19-2: `list_of_formal_arguments ::= formal_argument_identifier { , formal_argument_identifier }` admits no empty list",
            (Rule::EmptyFormalList, Sv2017) => "IEEE 1800-2017 §22.5.1 Syntax 22-2: `list_of_formal_arguments ::= formal_argument { , formal_argument }` admits no empty list",
            (Rule::EmptyFormalList, Sv2023) => "IEEE 1800-2023 §22.5.1 Syntax 22-2: `list_of_formal_arguments ::= formal_argument { , formal_argument }` admits no empty list",

            (Rule::CommentInFormalList, V2005) => "IEEE 1364-2005 §19.3.1: the formal argument names are \"separated by commas and optionally whitespace\"; §3.2: white space is spaces, tabs, newlines and formfeeds, and the standard writes \"white space or a comment\" where it admits one, §19.5",
            (Rule::CommentInFormalList, Sv2017) => "IEEE 1800-2017 §22.5.1: the formal argument names are \"separated by commas and optionally white space\"; §5.3: white space is spaces, tabs, newlines and formfeeds, and the standard writes \"white space or a comment\" where it admits one, §22.4",
            (Rule::CommentInFormalList, Sv2023) => "IEEE 1800-2023 §22.5.1: the formal argument names are \"separated by commas and optionally white space\"; §5.3: white space is spaces, tabs, newlines, formfeeds and end of file, and the standard writes \"white space or a comment\" where it admits one, §22.4",

            (Rule::IncludeOperand, V2005) => "IEEE 1364-2005 §19.5 Syntax 19-6: `include \"filename\"",
            (Rule::IncludeOperand, Sv2017) => "IEEE 1800-2017 §22.4 Syntax 22-1: `include \"filename\" | `include <filename>; §22.5.1: a macro after `include must expand to one of the two",
            (Rule::IncludeOperand, Sv2023) => "IEEE 1800-2023 §22.4 Syntax 22-1: `include \"filename\" | `include <filename>; §22.5.1: a macro after `include must expand to one of the two",

            (Rule::RecursiveMacro, V2005) => "IEEE 1364-2005 §19.3.1: \"It shall be an error for a macro to expand directly or indirectly to text containing another usage of itself\"",
            (Rule::RecursiveMacro, Sv2017) => "IEEE 1800-2017 §22.5.1: \"It shall be an error for a macro to expand directly or indirectly to text containing another usage of itself\"",
            (Rule::RecursiveMacro, Sv2023) => "IEEE 1800-2023 §22.5.1: \"It shall be an error for a macro to expand directly or indirectly to text containing another usage of itself\"",

            (Rule::TooManyActuals, V2005) => "IEEE 1364-2005 §19.3.1: \"The number of actual arguments shall match the number of formal arguments\"",
            (Rule::TooManyActuals, Sv2017) => "IEEE 1800-2017 §22.5.1: \"It shall be an error to specify more actual arguments than the number of formal arguments\"",
            (Rule::TooManyActuals, Sv2023) => "IEEE 1800-2023 §22.5.1: \"It shall be an error to specify more actual arguments than the number of formal arguments\"",

            (Rule::TooFewActuals, V2005) => "IEEE 1364-2005 §19.3.1: \"The number of actual arguments shall match the number of formal arguments\"",
            (Rule::TooFewActuals, Sv2017) => "IEEE 1800-2017 §22.5.1: \"ILLEGAL: … omitted, no default\"",
            (Rule::TooFewActuals, Sv2023) => "IEEE 1800-2023 §22.5.1: \"ILLEGAL: … omitted, no default\"",

            (Rule::MalformedDefine, V2005) => "IEEE 1364-2005 §19.3.1 (`define)",
            (Rule::MalformedDefine, Sv2017) => "IEEE 1800-2017 §22.5.1 (`define)",
            (Rule::MalformedDefine, Sv2023) => "IEEE 1800-2023 §22.5.1 (`define)",
            (Rule::MalformedUndef, V2005) => "IEEE 1364-2005 §19.3.2 (`undef)",
            (Rule::MalformedUndef, Sv2017) => "IEEE 1800-2017 §22.5.2 (`undef)",
            (Rule::MalformedUndef, Sv2023) => "IEEE 1800-2023 §22.5.2 (`undef)",
            (Rule::MalformedUndefineall, V2005) => "IEEE 1364-2005 clause 19, which has no `undefineall",
            (Rule::MalformedUndefineall, Sv2017) => "IEEE 1800-2017 §22.5.3 (`undefineall)",
            (Rule::MalformedUndefineall, Sv2023) => "IEEE 1800-2023 §22.5.3 (`undefineall)",
            (Rule::MalformedInclude, V2005) => "IEEE 1364-2005 §19.5 (`include)",
            (Rule::MalformedInclude, Sv2017) => "IEEE 1800-2017 §22.4 (`include)",
            (Rule::MalformedInclude, Sv2023) => "IEEE 1800-2023 §22.4 (`include)",
            (Rule::MalformedTimescale, V2005) => "IEEE 1364-2005 §19.8 (`timescale)",
            (Rule::MalformedTimescale, Sv2017) => "IEEE 1800-2017 §22.7 (`timescale)",
            (Rule::MalformedTimescale, Sv2023) => "IEEE 1800-2023 §22.7 (`timescale)",
            (Rule::MalformedDefaultNettype, V2005) => "IEEE 1364-2005 §19.2 (`default_nettype)",
            (Rule::MalformedDefaultNettype, Sv2017) => "IEEE 1800-2017 §22.8 (`default_nettype)",
            (Rule::MalformedDefaultNettype, Sv2023) => "IEEE 1800-2023 §22.8 (`default_nettype)",
            (Rule::MalformedUnconnectedDrive, V2005) => "IEEE 1364-2005 §19.9 (`unconnected_drive / `nounconnected_drive)",
            (Rule::MalformedUnconnectedDrive, Sv2017) => "IEEE 1800-2017 §22.9 (`unconnected_drive / `nounconnected_drive)",
            (Rule::MalformedUnconnectedDrive, Sv2023) => "IEEE 1800-2023 §22.9 (`unconnected_drive / `nounconnected_drive)",
            (Rule::MalformedCelldefine, V2005) => "IEEE 1364-2005 §19.1 (`celldefine / `endcelldefine)",
            (Rule::MalformedCelldefine, Sv2017) => "IEEE 1800-2017 §22.10 (`celldefine / `endcelldefine)",
            (Rule::MalformedCelldefine, Sv2023) => "IEEE 1800-2023 §22.10 (`celldefine / `endcelldefine)",
            (Rule::MalformedPragma, V2005) => "IEEE 1364-2005 §19.10 (`pragma)",
            (Rule::MalformedPragma, Sv2017) => "IEEE 1800-2017 §22.11 (`pragma)",
            (Rule::MalformedPragma, Sv2023) => "IEEE 1800-2023 §22.11 (`pragma)",
            (Rule::MalformedLine, V2005) => "IEEE 1364-2005 §19.7 (`line)",
            (Rule::MalformedLine, Sv2017) => "IEEE 1800-2017 §22.12 (`line)",
            (Rule::MalformedLine, Sv2023) => "IEEE 1800-2023 §22.12 (`line)",
            (Rule::MalformedResetall, V2005) => "IEEE 1364-2005 §19.6 (`resetall)",
            (Rule::MalformedResetall, Sv2017) => "IEEE 1800-2017 §22.3 (`resetall)",
            (Rule::MalformedResetall, Sv2023) => "IEEE 1800-2023 §22.3 (`resetall)",
            (Rule::MalformedKeywordsRegion, V2005) => "IEEE 1364-2005 §19.11 (`begin_keywords / `end_keywords)",
            (Rule::MalformedKeywordsRegion, Sv2017) => "IEEE 1800-2017 §22.14 (`begin_keywords / `end_keywords)",
            (Rule::MalformedKeywordsRegion, Sv2023) => "IEEE 1800-2023 §22.14 (`begin_keywords / `end_keywords)",
            (Rule::MalformedOtherDirective, V2005) => "IEEE 1364-2005 clause 19 (compiler directives)",
            (Rule::MalformedOtherDirective, Sv2017) => "IEEE 1800-2017 clause 22 (compiler directives)",
            (Rule::MalformedOtherDirective, Sv2023) => "IEEE 1800-2023 clause 22 (compiler directives)",
            (Rule::ConditionalOrphan | Rule::ConditionalUnterminated, V2005) => "IEEE 1364-2005 §19.4 Syntax 19-5",
            (Rule::ConditionalOrphan | Rule::ConditionalUnterminated, Sv2017) => "IEEE 1800-2017 §22.6 Syntax 22-5",
            (Rule::ConditionalOrphan | Rule::ConditionalUnterminated, Sv2023) => "IEEE 1800-2023 §22.6 Syntax 22-5",
        }
    }
}
