# What a line leaves open after a macro usage that runs over several lines (`SV-CORPUS-GRAD.13c.2v.53`)

Found 2026-11-16 on svpp release `1.0.20`, while the service's line loop was read for `SV-CORPUS-GRAD.13c.2v.50`.
Ledger `SVPP-0045`. Open; release `1.0.21`. Mostly the older of the service's two readers (`expander=stage`); one shape
under the default reader (`expander=tree`) too.

## What it is

After each line the service asks what the line leaves open, a block comment being the case here, so that the next line
is read as comment text or as source. When a macro usage's argument list runs over several lines, the lines are joined
and read as one. The question is then asked of the wrong text.

**The stage reader asks the usage's FIRST physical line** (`preprocess_file_internal`: `leaves_block_comment_open(&raw_line)`,
taken before the lines are joined).

    `define M(x) x
    module m; int a = `M(1 /* c
     */ + 2);
    int c = `M(4);
    endmodule

- `f1_*`: the first line ends inside a comment that the second line closes. The usage is expanded rightly, and then
  every following line is passed on as comment text, up to the next `*/` of the file. The usage on the next line stays
  as written and the service's last pass refuses the file: `` the function-like macro `M is used without a complete
  argument list ``. The reason it gives is not the cause.
- `f3_*`: a `` `define `` on the next line is not read. The file is refused where the macro is used, as undefined.
- `f2_*`: nothing on the following lines needs the preprocessor, and the text comes out right.
- `f4_*`: the other direction. A block comment opened AFTER the usage, on its last line, is not seen: the next line is
  read as source, and the usage written inside the comment is expanded there. The pipeline passes.

**The tree reader asks the joined line, with a function made for one line** (`expander/tree.rs`, `plain_text_item`:
`leaves_block_comment_open(&logical)`). That function stops at the first `//`, because on one line nothing can follow a
one-line comment.

- `f5_*`: a `//` comment inside the argument list, on the usage's first line, and a block comment opened after the
  usage. Both readers expand the usage written inside the comment. The pipeline passes.

A usage expanded inside a comment changes no parse by itself. A name inside a comment that no macro defines is refused
as an undefined macro.

## The texts and the readings

`run.sh [probe] [profile]` prints one `USAGE-COMMENT:` line per text and reader with the probe's exit code and the
expanded text (a line end is written `~`), and a total: the readings that gave no expanded text, and those that
expanded the usage written inside a comment. `readings_1_0_20_sv_2017.txt` and `readings_1_0_20_sv_2023.txt` are its
output on release `1.0.20`'s probe (`f6ac2abe97db`): `USAGE-COMMENT-TOTAL: profile=sv_2017 texts=6
readings_with_no_expanded_text=2 readings_that_expand_a_usage_inside_a_comment=3`, the same under `sv_2023`. The two
are the stage reader's `f1_*` and `f3_*`; the three are the stage reader's `f4_*` and both readers' `f5_*`.

## The corpus

Not counted by a census of its own: whether a line end inside a usage's argument list stands in a comment depends on
the macro table. The release chain's lanes read the corpus under the default reader and compare verdicts and trees of
the expanded text, which a usage expanded inside a comment does not move.

## On release `1.0.21` (probe `db66ebc471d4`, 2026-11-17)

`readings_1_0_21_sv_2017.txt`, `readings_1_0_21_sv_2023.txt`: `USAGE-COMMENT-TOTAL: profile=sv_2017 texts=6 readings_with_no_expanded_text=0 readings_that_expand_a_usage_inside_a_comment=0`; `USAGE-COMMENT-TOTAL: profile=sv_2023 texts=6 readings_with_no_expanded_text=0 readings_that_expand_a_usage_inside_a_comment=0`.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

Recorded here before the files left Git, and quoted nowhere above: on preprocessing service `1.1.2`'s probe (`e036275d0fe2`),
`readings_service_1_1_2_sv_2017.txt` read `USAGE-COMMENT-TOTAL: profile=sv_2017 texts=6 readings_with_no_expanded_text=2 readings_that_expand_a_usage_inside_a_comment=3`,
and `readings_service_1_1_2_sv_2023.txt` the same counts under `sv_2023`.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_20_sv_2023.txt`: `USAGE-COMMENT-TOTAL: profile=sv_2023 texts=6 readings_with_no_expanded_text=2 readings_that_expand_a_usage_inside_a_comment=3`
- `readings_service_1_1_2_sv_2023.txt`: `USAGE-COMMENT-TOTAL: profile=sv_2023 texts=6 readings_with_no_expanded_text=2 readings_that_expand_a_usage_inside_a_comment=3`
