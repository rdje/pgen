# The Enforced Doctrines

This chapter is the roster of every rule PGEN enforces mechanically, with what each one
proves and which script proves it. It exists because a count is not a description: the
book published *"33 registered doctrines"* for months while **14 of those 33 appeared
nowhere in this book at all** — enforced on every commit, and invisible to the person
reading the book to find out what the project guarantees.

> ⛔ **The roster below is DERIVED and machine-checked, not typed.** It is rendered from
> `scripts/check_doctrines.sh`'s registry (the single source of truth for *which*
> doctrines exist) and `DOCTRINE_ENFORCEMENT.md` §10 (the reviewed description of *what
> each proves*), **each time this book is built**: the page's source in Git holds only the
> two marker lines of the roster's block, and the book's preprocessor runs the renderer
> between them (see [Derived blocks](documentation-model.md#derived-blocks-rendered-when-the-book-is-built)).
> What you read here is therefore a fresh derivation of the tree the book was built from.
> A doctrine registered tomorrow appears here on the next build, and
> `scripts/check_doctrines.sh` refuses a commit whose roster could not be built.

## What a doctrine is

A **doctrine** is a rule about this repository that is *provable by a script*. The
director's founding instruction, 2026-06-22, was that compliance be *"provable, trackable
… so we do not have to trust your words — rule enforcers that literally force the rule, no
matter what."* A rule nobody can check is a preference; a rule a script checks on every
commit is a doctrine.

Each one is one entry in a registry inside `scripts/check_doctrines.sh` — an ID, what it
proves, and the path to the script that proves it — and one executable `check_*.sh` that
returns a verdict as its exit code.

## The three archetypes, and how much each is worth

Not every doctrine gives the same strength of proof, and the registry says which kind each
one is rather than letting them all look equally strong:

| Archetype | What it does | How strong |
|---|---|---|
| **structural** | Re-derives an invariant from the files in the tree. | Strongest for facts *about the repository*: pass/fail is a fact about the files, not an opinion. |
| **oracle** | Re-runs the real tool at fixed inputs and compares against a recorded result. | Strongest overall — a claimed number that does not reproduce **fails**. |
| **evidence** | Requires a re-checkable artifact (pasted tool output, a named leaf, a recorded disposition) in the owning task file. | Weakest, and honestly so: a hook cannot prove an author *reasoned* from the evidence, only that landing the change without it is impossible. |

Several doctrines carry a combined archetype (`structural + oracle`) because they do both:
they check the shape of an artifact *and* re-run the tool that produced it.

## Where they run — four layers, and only one is automatic

```text
E1  discovery   the doctrine docs — README.md, TOOLBOX.md, docs/decisions/, this book
E2  self-check  scripts/check_doctrines.sh + each registered scripts/check_*.sh
E3  git hook    .githooks/pre-commit calls the driver     ← every commit, no human decides
E4  CI          the same driver runs server-side          ← un-bypassable backstop
```

Activate E3 once per clone — it is not automatic on a fresh checkout:

```bash
git config core.hooksPath .githooks
```

Then run the whole roster any time; it takes about a minute and a half:

```bash
bash scripts/check_doctrines.sh
```

**E4 must invoke the driver, never individual enforcers.** It named five of them
individually until 2026-07-29, so 8 of the 13 doctrines registered at the time had no
automatic lane at all — and a doctrine added the next day would silently have got none.
Calling the driver makes a new doctrine inherit the lane by construction. `FLOW-INTEGRITY`
invariant (8) enforces exactly that.

## Three honest limits, stated here rather than discovered later

**A local hook can be bypassed** with `--no-verify`. E4 is the backstop for that, which is
why the two layers are not redundant.

**Some doctrines judge the staged diff**, so on a hosted push — where the index is empty —
they evaluate nothing and exit 0. A green tick would imply they were satisfied, so the
driver prints a scope note naming exactly which ones were vacuous on that run. That list
is *derived from each enforcer's own source*, so a staged-scope doctrine added later is
named by construction.

**A doctrine can be green at every commit and red at the push.** E3 runs in the working
tree, where the tools are built and the parsers generated. E4 runs in a new checkout,
where nothing is. A check that needs one of them, and does not say so when it is absent,
passes at E3 and fails at E4, and the hosted run reports it after the commits are
published. It happened twice, in October and in December 2026. Since the second time
the push asks first: Git's *pre-push hook* clones the commit it is about to publish, runs
the driver in that clone, where nothing is built (`scripts/replay_doctrines_fresh_clone.sh`,
about a minute), and stops the push if a doctrine fails there. This is the *fresh-clone
replay*. Two rules keep an enforcer green in both places. One that cannot judge without a
built tool prints `NOT EVALUATED` and names the tool, and the driver's scope note lists
the doctrines that name a tool this checkout has not built. And a self-test brings its own
inputs instead of reading what the working tree happens to hold. The replay runs on this
machine's system, so a failure that needs the hosted runner's Linux tools is still seen
only by E4.

## Meta-checks: the driver checks itself

Three checks in the driver are about the registry rather than about the repository, and
each was added after the corresponding failure actually happened:

- **`<meta:registry-escaping>`** — a registry description is prose inside a double-quoted
  bash string, where `` ` ``, `$`, `\` and `"` stay live. Four unescaped backticks once
  made bash run `` `match` `` as a command substitution *at array-definition time*, so the
  published description silently lost those exact words while still reading as grammatical
  English, and the driver exited 0. The guard reads the driver's **unexpanded source**,
  because by the time the array can be inspected the substitution has already happened.
- **`<meta:mirror>`** — holds the registry's ID set equal to `DOCTRINE_ENFORCEMENT.md`
  §10's, in **both** directions. It was added after §10 was found missing three registered
  doctrines and naming one that no longer existed.
- **`<meta:book-count>` and `<meta:book-content>`** — hold *this book* to the registry.
  The count arm compares the published number (the book once said **19** against a registry
  of **20**); the content arm reads this page as the book builds it and holds its doctrine
  sections equal to the registry in both directions, then checks that the roster's block is
  empty in the tracked page (a rendering pasted back would be a generated file in Git), that
  the book runs the preprocessor, and that the roster renders. The count arm was green for
  months while 14 doctrines were missing from the book entirely, which is why both arms
  exist: **a number that is right is still worth holding, and it is not coverage.**

## Adding a doctrine

1. Write `scripts/check_<thing>.sh`. Exit `0` = holds, `1` = breached, `2` = could not
   evaluate. **A check that cannot inspect its subject must say so, not pass.**
2. Prove it can go **red** before you trust its green — construct the breach and watch it
   fail. A check that has never been seen to fail is an untested check.
3. Register it in `scripts/check_doctrines.sh` (`ID|what it proves|path`), escaping any
   `` ` `` `$` `"` in the description.
4. Add its row to `DOCTRINE_ENFORCEMENT.md` §10 — `<meta:mirror>` blocks the commit
   otherwise.
5. Update the count in `docs/book/src/gate-flow.md`. This chapter needs nothing: its roster
   is rendered from the registry and §10 when the book is built. To read it before a build,
   `python3 scripts/mdbook_derived_blocks.py expand docs/book/src/the-enforced-doctrines.md`.

Steps 4 and 5 are enforced, not suggested. That is the whole point.

---

## The roster

<!-- BEGIN DERIVED: scripts/report_doctrines.sh --markdown -->
<!-- END DERIVED -->
