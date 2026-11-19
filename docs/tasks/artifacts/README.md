# What an evidence bundle holds, and what it does not

A directory under `docs/tasks/artifacts/` is an **evidence bundle**: the material a task leaf in `docs/tasks/` cites
for what it measured or decided.

## What Git holds of a bundle

What a person wrote:

- **its scripts**: the recipe that produced the evidence, and the probes that test a gate;
- **its hand-written pages**: a pre-registration, an analysis, a result, an adjudication;
- **its inputs**: test texts, lists of files, the cases of a bank;
- **its registers**: a table a person keeps, one row per decision (a ceiling, an accepted rise, a list of cases);
- **its notes**: a person's words kept as a data file (a summary of a run, an analysis written under a pasted
  output, one line saying which two programs were compared);
- **its patches**: a person's code change kept in the form of a diff;
- **its records**: one line per event, appended by the command that makes the event and never rewritten (an adopted
  baseline, the readings a release left, a re-derivation of a published table). A record is what Git holds INSTEAD
  of the files such an event writes.

### The data files a person keeps are declared one by one

A register, a note or an input often has a data file's name (`.txt`, `.tsv`, `.json`), and a note with pasted output
opens with a tool's line. Nothing in its name or its first line says a person keeps it. So each such file has one
row in [`HAND_KEPT.tsv`](HAND_KEPT.tsv) in this directory: its path, its kind (`register`, `note`, `input`, `patch`
or `record`) and what it is, in a few words. A person writes the row after reading the file. Two tools read the rows: the commit
hook, which refuses a row whose file is not in Git and a row for a file it calls an output; and by the inventory of
tracked files, which classes each file by the kind of its row. A row goes when its file goes.

Writing those few words is a check in itself. When the first twenty rows were written (2026-11-19), one file kept as
a note turned out to be printed line for line by a script of its own bundle. It is a saved output, and it left Git.

A patch is asked like any other data file. Of the 18 patch files the bundles held, 17 were a person's code change (a
change that was refused or reverted, a trial grammar, an arm a script applies for one measurement and takes back).
One was the output of `diff` run over two generated parsers: a tool's output with a patch's name. It left Git too.

## What Git does not hold

What a run of those scripts wrote: a benchmark's output, a corpus sweep, a profiler's capture, a log, a table or a page
a script derives. These are **saved outputs**. They stay on the machine that ran the experiment, in the bundle's own
directory, and Git ignores them (the director's rule of 2026-11-18: a file a command writes is never tracked;
`docs/decisions/project_generated_artifacts_stay_out_of_git.md`).

They are declared one by one in [`.gitignore`](.gitignore) in this directory. That file is read three times: by Git,
as an ignore file; by the commit hook (`scripts/check_generated_artifacts.py`), which refuses such a path added by
force; and by the inventory of tracked files (`scripts/tracked_inventory.py`). A line is added there when a bundle's
files have been read and found to be a tool's output. No file is declared by its extension.

## A leaf cites a file that is not here

A task leaf written before the rule may cite a saved output by its path. Three places to look, in this order:

1. **The machine that ran the experiment.** The file is where the leaf says it is.
2. **Git's history**, as long as the history that held the file exists:

   ```bash
   git log --diff-filter=D --format='%h %ad %s' --date=short -- <path>   # the commit that removed its tracking
   git show <that commit>^:<path>                                        # the file as it was
   ```

   This route does not close. The history of this repository is never rewritten, the part that is not published yet
   included (decided 2026-11-19, `docs/decisions/project_unpublished_history_is_published_as_it_is.md`). In a clone
   made with `--filter=blob:none` the second command fetches the file from the server at that moment.
3. **Nowhere.** Then the capture is not available, and it is not made again to look like the old one. The bundle's
   script can be run again; a benchmark run today gives today's numbers. The numbers a leaf quotes remain a record of
   what was measured on its day, and the bundle's hand-written pages keep the judgment that was drawn from them.

## Writing a new bundle

Keep the scripts, the pages and the inputs here. A run's outputs may be written into the bundle's directory; when the
bundle is committed, each output is added to [`.gitignore`](.gitignore) with a comment line naming the leaf, and it
is not staged. What a check needs on every checkout is never a saved output: it is an input, a register, or one line
of a record.

The commit hook holds every tracked file here whose name ends like data (`.txt`, `.tsv`, `.csv`, `.json`, `.jsonl`,
`.log`, `.out`, `.sha256`, `.dat`, `.dump`, `.trace`) or like a patch (`.patch`, `.diff`) to the two declarations, at
every commit: such a file is refused unless
[`HAND_KEPT.tsv`](HAND_KEPT.tsv) has a row for it. That covers a file being added, and it also covers a row being
removed while its file stays (since 2026-11-19; before, only an added file was asked). So there are two ways to commit a bundle that has such a file, and
the author chooses by reading it:

- **a tool wrote it**: add its line to [`.gitignore`](.gitignore); Git then no longer offers it;
- **a person keeps it** (a register, a note, an input, a patch): add its row to [`HAND_KEPT.tsv`](HAND_KEPT.tsv), in the
  place its path has in the order of the rows, and stage that file with it. The row is read from what is staged: a
  row written and not staged does not count.

```bash
python3 scripts/check_generated_artifacts.py    # what the commit hook will answer for the staged files
python3 scripts/tracked_inventory.py --list bundle-note    # the files of one kind (bundle-register, bundle-input, bundle-patch)
```

The hook stops with exit 2 on a row it cannot read: fewer or more than three cells, a kind that is none of the five,
a path that is a pattern or leaves this directory, rows out of order, a path written twice.
