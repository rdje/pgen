# What a macro string means: thirteen texts, read by the service's two readers and by the parser alone

Leaves `SV-CORPUS-GRAD.13c.2v.64` and `.13c.2v.65` (ledger `SVPP-0060`, `SVPP-0061`, `SVPP-0063`; `SVPP-0062` rejected).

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

The token `` `" `` is no token of IEEE 1364-2005.

## The texts and the standard's reading of each

| text | the define | the standard's reading | by |
|---|---|---|---|
| `a1` | `` `define F(p) `"a "p" b`" `` | `` `F(1) `` is `"a "p" b"`: the inner literal keeps its text | S2, S3 |
| `a2` | `` `define G 5 `` and `` `define S `"a "`G" b`" `` | `` `S `` is ``"a "`G" b"``: no macro is expanded in the inner literal | S2, S3 |
| `a3` | `` `define F(p) `"a `\`"p`\`" b`" `` | `"a \"1\" b"`: the standard's own shape; a control | S1 |
| `a4` | `` `define F(p) `"a p b`" `` | `"a 1 b"`; a control | S1 |
| `a5` | `` `define F(p) "a p b" `` | `"a p b"`; a control | S3 |
| `a6` | ``` `define F(p) `"a "[``p``]" b`" ``` | ```"a "[``p``]" b"```: the inner literal keeps its text, the pastes too | S2, S3 |
| `b1` | `` `define F(p) `"p `` | refused: the text opens a string and does not close it | S0 |
| `b2` | `` `define F(p) `"p x `` | refused | S0 |
| `b3` | `` `define Q `" ``, used twice on one line | refused | S0 |
| `b4` | the standard's example: `` `define first_half "start of string `` | refused; a control | S0, S2 |
| `b5` | the same with `` `" `` for the quotation mark | refused | S0 |
| `b6` | `` `define U `"never used ``, never used | refused: the define itself is the illegal text | S0 |
| `b7` | `` `define first_half "start of string ``, never used | refused | S0, S2 |

`a1` and `a6` are read again under the service's option for a plain string literal (`--sv-plain-string-substitution`).
Those readings are the option's, not the standard's: `paste_delimited` replaces a formal that a paste delimits on both
sides (`a1`: `"a "p" b"`; `a6`: `"a "[1]" b"`), and `all` replaces every formal (`"a "1" b"`; `"a "[1]" b"`).

Every `b` text is also read by the preprocessor parser alone. The standard's reading is a refusal there too.

## Run

```bash
bash docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/run.sh [probe] [sv_2017 | sv_2023] [scratch directory]
```

One `MEANS:` line per text, reader and policy, then one `MEANS-TOTAL:` line. A reading is the standard's when the
expanded text holds the wanted text, or when the preprocessor refuses (exit code 3) a text the standard refuses. For a
refusal the line says whether the message names S0.

## Readings

- On the probe of svpp `1.0.24` with service `1.1.6` (`77426d97bbfa`, 2026-11-18), `readings_1_0_24_sv_2017.txt` and
  `readings_1_0_24_sv_2023.txt`, the same totals under both editions:
  `texts=13 readings=26 readings_as_the_standard_reads=14 refusals=8 refusals_that_name_the_sentence=4 option_readings=8 option_readings_as_the_option_reads=6 parser_alone_readings=7 parser_alone_readings_as_the_standard_reads=2`.
  - Not the standard's: `a1`, `a2` and `a6` (the inner literal is not opaque: `SVPP-0060`); `b1` and `b2` (accepted, and
    the service closes the string: `SVPP-0061`); `b6` (accepted where the macro is not used: `SVPP-0061`).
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

Neither tool follows the clause on all of them. Icarus accepts the standard's own example of illegal syntax (`b4`).
Whether either tool documents its reading, and whether its tracker knows it, is not searched yet (leaf `.13c.2v.64`, owed).
