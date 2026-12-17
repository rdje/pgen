# PARALLEL-LANGUAGES: several agents, one language each, on one neutral engine

## Metadata

- Tree ID: `PARALLEL-LANGUAGES`
- Status: **`parked`** (created and parked 2026-12-17 on the director's word, after a brainstorming: "we need more time decide whether or not to adopt
  it. Let's park it for now, this will give us time to think more about it." ⛔ Nothing here is adopted. No leaf starts without an explicit GO of the director.)
- Roadmap lane: the horizon goal, a parser for every language ([[project_horizon_universal_parser]]), under engine neutrality
  ([[feedback_no_parser_hooks_full_neutrality]])
- Created: `2026-12-17`
- Owner: repo-local workflow

## The question

Adding a language can ask the engine for something it does not have. Today one agent does everything, two parsers at a time at most: one with its full attention,
the second while long checks of the first run. How can several agents each develop one language at the same time, while one engine stays neutral, coherent
and correct for all of them?

## What is written down

| Document | What it is |
| --- | --- |
| [`shared_core_doctrine_v1_5_proposal.md`](artifacts/parallel_languages/shared_core_doctrine_v1_5_proposal.md) | the doctrine, neutral of any project: Codex's version 1.4, which the director brought, with the changes proposed by PGEN's agent |
| [`pgen_profile_draft.md`](artifacts/parallel_languages/pgen_profile_draft.md) | what is true of PGEN only: values, proposals, and the readings behind the changes |

The idea in four lines: one agent for each language; one steward who alone writes the engine and receives requests, not patches; one script that alone publishes to
`main`, after the checks passed on exactly what it publishes; every language tested on its behaviour before an engine change lands.

## What the director said (2026-12-17)

- The steward may decide new directives and reports them: "I trust the process. As a today, I do not look into the code. you are the driver. I do not mind letting the steward (you ?) taking decisions to the full benefit of PGEN".
- A finished engine change waits for its batch: "ok with 1 day max."
- The text: "In fine the doctrine is supposed to be project neutral, agnostic."

## What is open

1. Whether to adopt it at all.
2. Whether parallel agents gain anything on one host of 24 GB: one heavy job runs at a time, and the last engine validation took more than ten hours. Nobody has tried it.
3. The outside reference that says what is correct for each of SystemVerilog, VHDL and the two RTL parsers.

## Leaves, all `parked`

### `.1` — Decide: adopt, change or drop

- **Done when.** The director has said which. If dropped, the tree closes and the two documents go.

### `.2` — The starting set

- The five controls of the proposal (SC-1.3): the map of who owns which files, an enforced limit on every job, one list of engine requests, one publishing script, and no
  record file that every change has to edit. Not before `.1`.

### `.3` — The pilot

- One steward and one language agent, on VHDL or `rtl_const_expr`, after JSON `1.0.0` and `ENGINE-UNIVERSAL-SERVICES.163`.
- **Done when.** There are figures for how long a request waits, how often the agent is blocked, and the peak memory; and a decision on them.

## Log

- 2026-12-17 (`PGEN-PARALLEL-LANGUAGES-0001`): tree opened and parked. Documents only.
