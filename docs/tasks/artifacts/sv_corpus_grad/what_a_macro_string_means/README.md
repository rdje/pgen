# What a macro string means: seventeen texts, read by the service's two readers and by the parser alone

Leaves `SV-CORPUS-GRAD.13c.2v.64` and `.13c.2v.65` (ledger `SVPP-0060`, `SVPP-0061`, `SVPP-0063`, `SVPP-0064`; `SVPP-0062` rejected).

The standard is the judge of each text; a reference tool is a witness
(`docs/decisions/project_strict_compliance_is_a_north_star_the_standard_is_the_judge.md`).

## The sentences (IEEE 1800-2017 §22.5.1; 1800-2023 has the same and extends them to `"""`)

- S0: "The text specified for macro text shall not be split across the following lexical tokens: Comments, Numbers, String
  literals, Identifiers, Keywords, Operators." The standard's example: "The following is illegal syntax because it is split
  across a string", a define whose text opens a string and a source line that closes it.
- S1: "An `` `" `` overrides the usual lexical meaning of `"` and indicates that the expansion shall include the quotation
  mark, substitution of actual arguments, and expansions of embedded macros. This allows string literals to be constructed
  from macro arguments."
- S2: "A mixture of `` `" `` and `"` is allowed in the macro text, however the use of `"` always starts a string literal and
  must have a terminating `"`. Any characters embedded inside this string literal, including `` `" ``, become part of the
  string in the replaced macro text."
- S3: "Macro substitution and argument substitution shall not occur within string literals."
- S4: "The macro text and argument defaults may contain usages of other text macros. Such usages shall be substituted after
  the outer macro is substituted, not when it is defined."

The token `` `" `` is no token of IEEE 1364-2005.

1800-2023 §22.5.1 says S2 of both tokens: "A mixture of `` `" `` and `"` or `` `""" `` and `"""` is allowed in the macro text, but the use of `"` or `"""` always starts a string literal and shall have a corresponding terminating delimiter. Any characters embedded inside this string literal, including `` ` ``, become part of the string in the replaced macro text. Thus, if `"` is followed by `` `" ``, the `"` starts a string literal whose last character is `` ` `` and is terminated by the `"` of `` `" ``."

## The texts and the standard's reading of each

| text | the define | the standard's reading | by |
|---|---|---|---|
| `a1` | `` `define F(p) `"a "p" b`" `` | `` `F(1) `` is `"a "p" b"`: the inner literal keeps its text | S2, S3 |
| `a2` | `` `define G 5 `` and `` `define S `"a "`G" b`" `` | not decided by the standard; the service reads `"a "5" b"` (see below) | S2 and S3 against S4 |
| `a3` | `` `define F(p) `"a `\`"p`\`" b`" `` | `"a \"1\" b"`: the standard's own shape; a control | S1 |
| `a4` | `` `define F(p) `"a p b`" `` | `"a 1 b"`; a control | S1 |
| `a5` | `` `define F(p) "a p b" `` | `"a p b"`; a control | S3 |
| `a6` | ``` `define F(p) `"a "[``p``]" b`" ``` | `"a "[p]" b"`: the formal stays; the two pastes are gone once the replaced text is read | S2, S3 |
| `a7` | `` `define F(p) `"""a "p" b`""" `` | `"""a "p" b"""`: a literal between two `` `""" `` (1800-2023's token) keeps its text | S2, S3 |
| `a8` | `` `define F(p) `"a """p""" b`" `` | `"a """p""" b"`: a triple-quoted literal (1800-2023) keeps its text | S2, S3 |
| `b1` | `` `define F(p) `"p `` | refused: the text opens a string and does not close it | S0 |
| `b2` | `` `define F(p) `"p x `` | refused | S0 |
| `b3` | `` `define Q `" ``, used twice on one line | refused | S0 |
| `b4` | the standard's example: `` `define first_half "start of string `` | refused; a control | S0, S2 |
| `b5` | the same with `` `" `` for the quotation mark | refused | S0 |
| `b6` | `` `define U `"never used ``, never used | refused: the define itself is the illegal text | S0 |
| `b7` | `` `define first_half "start of string ``, never used | refused | S0, S2 |
| `b8` | `` `define T `"""5" disk`""" `` (1800-2023's token) | refused: the `"` opens a literal that the first quotation mark of the last token ends, and nothing closes the macro string | S0, S2 of 1800-2023 |
| `b9` | `` `define T `"""a """b`""" `` | refused: the three quotation marks open a triple-quoted literal that the last token's three end | S0, S2 of 1800-2023 |

**`a2`, which the standard does not decide.** Read on the macro's text, `` `G `` stands inside the string literal `` "`G" ``, and S3
forbids substituting it. S4 says a usage in a macro's text is substituted after the outer macro is, and in the replaced text
`` "a "`G" b" `` the usage stands outside any string literal. Icarus 13.0 follows the first reading, Verilator 5.054 the second. The
service reads replaced text again wherever a macro was replaced, so `` `S `` is `"a "5" b"`, as before service `1.1.7`. That is a
decision of this project, recorded as one, and the runner counts it apart (`decided_readings`). *Corrected 2026-11-18:* the
first version of this bundle (`PGEN-SV-CORPUS-GRAD-0522`) gave `` "a "`G" b" `` as the standard's reading of `a2`, and its totals
counted two readings of release `1.0.24` as not the standard's for that reason (14 of 26).

`a7` and `a8` use forms of 1800-2023. Under `sv_2017` the same characters are other literals with the same text, and the
readings are the same.

`a1` and `a6` are read again under the service's option for a plain string literal (`--sv-plain-string-substitution`).
Those readings are the option's, not the standard's: `paste_delimited` replaces a formal that a paste delimits on both
sides (`a1`: `"a "p" b"`; `a6`: `"a "[1]" b"`), and `all` replaces every formal (`"a "1" b"`; `"a "[1]" b"`).

Every `b` text is also read by the preprocessor parser alone. The standard's reading is a refusal there too, at the define: the runner wants the parser to refuse the text (`--parse`, exit code 1) and its `--read-refusal` to name `macro_text_split_across_string` at byte 0, the define's first byte. Through `PGEN-SV-CORPUS-GRAD-0523` the runner counted any refusal of the parser alone, so `b4` and `b5`, refused at the source line whose quotation mark closes nothing, counted as the standard's reading.

## Run

```bash
bash docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/run.sh [probe] [sv_2017 | sv_2023] [scratch directory]
```

One `MEANS:` line per text, reader and policy, then one `MEANS-TOTAL:` line. A reading is the standard's when the
expanded text holds the wanted text, or when the preprocessor refuses (exit code 3) a text the standard refuses. For a
refusal the line says whether the message names S0.

## Readings

- On the probe of svpp `1.0.24` with service `1.1.6` (`77426d97bbfa`, 2026-11-18), `readings_1_0_24_sv_2017.txt` and
  `readings_1_0_24_sv_2023.txt` (read again with the corrected runner and the two added texts), the same totals under both
  editions:
  `texts=15 readings=28 readings_as_the_standard_reads=14 refusals=8 refusals_that_name_the_sentence=4 option_readings=8 option_readings_as_the_option_reads=6 parser_alone_readings=7 parser_alone_readings_as_the_standard_reads=2 decided_readings=2 decided_readings_as_decided=2`.
  - Not the standard's: `a1`, `a6`, `a7` and `a8` (a formal is replaced in the inner literal: `SVPP-0060`); `b1` and `b2`
    (accepted, and the service closes the string: `SVPP-0061`); `b6` (accepted where the macro is not used: `SVPP-0061`).
  - Refused, with a message that does not name S0: `b3` and `b5`, refused at the usage; under `b5` the two readers give two
    messages.
  - Under `paste_delimited`, `a1` reads `"a "1" b"`: the option is not asked for the inner literal (`SVPP-0060`).
  - The parser alone accepts `b1`, `b2`, `b3`, `b6` and `b7` (`SVPP-0063`). It refuses `b4` and `b5` at their source line,
    whose quotation mark closes nothing.

## The reference tools, as witnesses (2026-11-18, each at its latest release)

| text | Verilator 5.054 | Icarus 13.0 |
|---|---|---|
| `a1` | `"a "p" b"` | `"a "1" b"` |
| `a2` | `"a "5" b"` | ``"a "`G" b"`` |
| `b1` | refused ("Unterminated string") | `"q` |
| `b3` | refused ("Unterminated string") | `" hello "` |
| `b4` | refused ("Unterminated string") | accepted: `"start of string end of string"` |
| `b5` | refused ("Unterminated string") | accepted |

Neither tool follows the clause on all of them: Icarus replaces the formal of `a1` and accepts the standard's own example of
illegal syntax (`b4`). On `a2` each tool takes one of the two readings the standard leaves open.
Whether either tool documents its reading, and whether its tracker knows it, is not searched yet (leaf `.13c.2v.64`, owed).

## After the fix

- On the probe of svpp `1.0.24` with preprocessing service `1.1.7` (`eeebdad524c9`, 2026-11-18), `readings_service_1_1_7_sv_2017.txt` and `readings_service_1_1_7_sv_2023.txt`: `MEANS-TOTAL: profile=sv_2017 texts=15 readings=28 readings_as_the_standard_reads=28 refusals=14 refusals_that_name_the_sentence=14 option_readings=8 option_readings_as_the_option_reads=8 parser_alone_readings=7 parser_alone_readings_as_the_standard_reads=2 decided_readings=2 decided_readings_as_decided=2`; `MEANS-TOTAL: profile=sv_2023 texts=15 readings=28 readings_as_the_standard_reads=28 refusals=14 refusals_that_name_the_sentence=14 option_readings=8 option_readings_as_the_option_reads=8 parser_alone_readings=7 parser_alone_readings_as_the_standard_reads=2 decided_readings=2 decided_readings_as_decided=2`. Every reading of the service is the standard's, every refusal is at the define and names S0, the option's readings are the option's. The parser alone reads 2 of 7: `SVPP-0063`, leaf `.13c.2v.65`.

On the release probe of svpp `1.0.25` with preprocessing service `1.1.8` (`447cf517cc9c`, 2026-11-20), with the runner that wants the parser's refusal at the define: `MEANS-TOTAL: profile=sv_2017 texts=17 readings=32 readings_as_the_standard_reads=32 refusals=18 refusals_that_name_the_sentence=18 option_readings=8 option_readings_as_the_option_reads=8 parser_alone_readings=9 parser_alone_readings_as_the_standard_reads=9 decided_readings=2 decided_readings_as_decided=2`; `MEANS-TOTAL: profile=sv_2023 texts=17 readings=32 readings_as_the_standard_reads=32 refusals=18 refusals_that_name_the_sentence=18 option_readings=8 option_readings_as_the_option_reads=8 parser_alone_readings=9 parser_alone_readings_as_the_standard_reads=9 decided_readings=2 decided_readings_as_decided=2`. Every reading is the standard's, every refusal of the service is at the define and names S0, and the parser alone refuses each `b` text at the define with its clause.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_24_sv_2017.txt`: `MEANS-TOTAL: profile=sv_2017 texts=15 readings=28 readings_as_the_standard_reads=14 refusals=8 refusals_that_name_the_sentence=4 option_readings=8 option_readings_as_the_option_reads=6 parser_alone_readings=7 parser_alone_readings_as_the_standard_reads=2 decided_readings=2 decided_readings_as_decided=2`
- `readings_1_0_24_sv_2023.txt`: `MEANS-TOTAL: profile=sv_2023 texts=15 readings=28 readings_as_the_standard_reads=14 refusals=8 refusals_that_name_the_sentence=4 option_readings=8 option_readings_as_the_option_reads=6 parser_alone_readings=7 parser_alone_readings_as_the_standard_reads=2 decided_readings=2 decided_readings_as_decided=2`
