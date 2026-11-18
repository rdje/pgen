# A character outside ASCII, outside a comment and a string (`SV-CORPUS-GRAD.13c.2v.51`)

Found 2026-11-16 on svpp release `1.0.20`, by the standard's own example: IEEE 1800-2023 prints an en dash in the macro
text of its `` `""" `` example (§22.5.1), and the pipeline panicked on it. Ledger `SVPP-0042`. Closed on 2026-11-16 by preprocessing service `1.1.2`
(`PGEN-SV-CORPUS-GRAD-0515`).

## What it is

Two functions of the preprocessing service walk a text one byte at a time and take `text[i..]` at each byte. At the
second byte of a character that takes more than one, that is not a character boundary and Rust panics.

| function | reads | texts here |
|---|---|---|
| `refuse_unresolved_backticks` (`rust/src/families/systemverilog/preprocessor.rs`) | the expanded text of every file, outside comments and strings | `p1_*` |
| `macro_text_leaves_string_open` | the macro text of every `` `define `` | `p2_*` |

So `module m; wire é; endmodule` ends the process with exit code 101, where the answer is a refusal by the parser: the
character is no part of a SystemVerilog identifier. Inside a comment or a string the character is stepped over, and
those texts pass (`ok_*`).

## The texts and the readings

`run.sh [probe] [profile]` prints one `NON-ASCII-PARSER:` line per text for the preprocessor grammar's own parser, which reads eleven of the twelve and refuses the `` `undef `` one, with no panic, and then one line per text and reader for the pipeline. `readings_1_0_20_sv_2017.txt` and
`readings_1_0_20_sv_2023.txt` are its output on release `1.0.20`'s probe (`f6ac2abe97db`): 12 panics in 24 readings, the
same under both editions and both readers.

`readings_service_1_1_2_sv_2017.txt` and `readings_service_1_1_2_sv_2023.txt` are its output on service `1.1.2`'s probe
(`e036275d0fe2`): `NON-ASCII-TOTAL: profile=sv_2017 texts=12 panics=0`, and the same under `sv_2023`. No text ends the
process; each is passed on to the parser or refused. A test of the family holds the property on 190,256 short texts
(`the_service_returns_on_every_short_text`, `TOOLBOX.md` §1.5l).

`d_undef_argument.sv` is another finding of the same probe, not a panic. Since service `1.1.2` both readers refuse it.
On release `1.0.20`: `` `undef é `` is refused by the tree reader
(§22.5.2: the argument is a text_macro_identifier) and passed by the stage reader.

## The corpus

`NON-ASCII-CENSUS: corpus files=16336 files_with_a_byte_above_0x7f=165`, and the three pipeline lanes of release `1.0.20`
read `crash=0`: in none of the 165 does such a character stand where one of the two functions reads it byte by byte.
Both functions date from 2026-10-06 (`PGEN-SVPP-EXPANSION-0043`, `-0044`).

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

Recorded here before the files left Git, and quoted nowhere above: on release `1.0.21`'s probe (`db66ebc471d4`),
`readings_1_0_21_sv_2017.txt` read `NON-ASCII-TOTAL: profile=sv_2017 texts=12 panics=0` and `readings_1_0_21_sv_2023.txt` read
`NON-ASCII-TOTAL: profile=sv_2023 texts=12 panics=0`.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_20_sv_2017.txt`: `NON-ASCII-TOTAL: profile=sv_2017 texts=12 panics=12`
- `readings_1_0_20_sv_2023.txt`: `NON-ASCII-TOTAL: profile=sv_2023 texts=12 panics=12`
