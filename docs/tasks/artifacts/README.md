# What an evidence bundle holds, and what it does not

A directory under `docs/tasks/artifacts/` is an **evidence bundle**: the material a task leaf in `docs/tasks/` cites
for what it measured or decided.

## What Git holds of a bundle

What a person wrote:

- **its scripts**: the recipe that produced the evidence, and the probes that test a gate;
- **its hand-written pages**: a pre-registration, an analysis, a result, an adjudication;
- **its inputs**: test texts, lists of files, the cases of a bank;
- **its registers**: a table a person keeps, one row per decision (a ceiling, an accepted rise, a list of cases);
- **its records**: one line per event, appended by the command that makes the event and never rewritten (an adopted
  baseline, the readings a release left).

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

The commit hook asks the question at the moment a file is added. A new file here whose name ends like data (`.txt`,
`.tsv`, `.csv`, `.json`, `.jsonl`, `.log`, `.out`, `.sha256`, `.dat`, `.dump`, `.trace`) is refused unless
`scripts/tracked_inventory.py` names its path. So there are two ways to commit a bundle that has such a file, and the
author chooses by reading it:

- **a tool wrote it**: add its line to [`.gitignore`](.gitignore); Git then no longer offers it;
- **a person keeps it** (a register, a note, an input): add its path to the inventory's rule `bundle-register`,
  `bundle-note` or `bundle-input`, with a few words saying what it is, and stage the inventory with it.
