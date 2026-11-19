# Knowledge Map (KM) bundle

A self-contained, **project-agnostic**, git-tracked bundle provides a **question-keyed,
machine-derived index** of established repository facts for humans and AI agents,
avoiding re-derivation from code or runtime.

An **additive extension** to `MEMORY_ARCHITECTURE.md` and task-trees: **no replacement
or conversion** of existing docs. See `FAQ.md`.

## Adopt it in another project (copy the bundle)

```bash
cp -r knowledge-map /path/to/other-repo/        # copy the whole self-contained bundle
cd /path/to/other-repo
bash knowledge-map/install.sh                    # create fact dir, gen first map, print wiring
git config core.hooksPath .githooks             # if not already set
# then apply the hook + CI snippets the installer prints
```

The main per-project knobs (env, or a repo-root `.knowledge_map.conf`) are
`KM_SCAN_DIRS`, `KM_OUTPUT`, `KM_SHARD_DIR`, `KM_QUERY_CACHE_DIR`, `KM_TITLE`, and
(this repository's addition, below) `KM_TOPIC_FIELD` with `KM_TOPIC_REGISTER`. Defaults keep
canonical and generated data repository-relative; disposable query data lives under the
configured cache directory (`.artifacts/` by default; `rust/target/knowledge-map/query` here).

## This repository's copy

- **Provenance.** `scripts/knowledge_map.pl` is the policy repository's file (the commit and
  checksum are in `canonical_core.tsv`) plus ONE recorded change, `core_delta.patch`. The check
  takes the patch back out of the local core and compares the result with that checksum, on
  every commit: the copy is the canonical file plus the patch, and nothing else. To take a new
  version of the bundle: copy its core, re-apply the patch, record the new commit and checksum.
- **The change: a card may declare its topic.** `KM_TOPIC_FIELD` names a front-matter key. A card
  that has it is filed in the shard of that name; a card that has not keeps the canonical rule
  (the first two words of its id). With the variable unset the core writes what the canonical
  core writes, byte for byte. The canonical rule suits ids that begin with a subject; the ids
  here are sentences, and it gave 315 shards for 362 cards against a limit of 256.
- **Topics are a closed register**, `topics.tsv`: a topic and what its cards are about. Every card
  declares one (`topic: <a row of the register>`). The check refuses a card whose topic is not
  a row, a card with no topic, and a row no card uses. To add a topic, add its row with its
  first card.
- **The wrappers find the repository from their own path**, not by asking Git, so a copy of the tree
  with no `.git` of its own is read as itself. Their shared settings are `scripts/knowledge_map_env.sh`.
- **The root and the shards are local views**: ignored, never staged. The commit hook regenerates
  them, and the check writes them where there are none (a fresh clone, CI).
- `scripts/check_knowledge_map.sh --self-test` drives the check's arms on a scratch repository.

## What's in the bundle

| Path | What it is |
|---|---|
| `KNOWLEDGE_MAP_ARCHITECTURE.md` | the standard: the model, the fact format, what to index / what NEVER to convert, enforcement, the read path |
| `FAQ.md` | plain-language explainer (no conversion, the ceiling, costs, sizing) |
| `scripts/gen_knowledge_map.sh` | derives the deterministic map from fact front-matter |
| `scripts/query_knowledge_map.sh` | searches unique question rows with cached/direct parity |
| `scripts/knowledge_map.pl` | shared dependency-free parser, projection, query, and bounds core |
| `scripts/check_knowledge_map.sh` | validates bounded cards/root/shards, freshness, coverage, and query parity |
| `scripts/knowledge_map.conf` | bundle-default config (`:=`, so env / repo override win) |
| `templates/FACT_TEMPLATE.md` | copy this to author a fact |
| `hooks/pre-commit.snippet` | lines to add to `.githooks/pre-commit` |
| `ci/knowledge-map-gate.yml` | the CI backstop |
| `install.sh` | idempotent adoption helper |

Fact files live in the first configured scan directory (default `docs/knowledge/`).
Copy `knowledge-map/templates/FACT_TEMPLATE.md` there and rename it `<id>.md`.

## The model in one breath

A **fact** is one `.md` with a non-empty `answers:` list in its YAML front-matter (the
questions an agent would search for) plus `id`/`title`/`date` and `evidence`/`reverify`. The
generator derives a bounded root and deterministic topic shards. The pre-commit hook
regenerates the projection as ignored local files and stages nothing; the check holds it fresh.
A card is a **signpost** to the canonical home (book/code/decision record), without
copying its contents. Facts are added **lazily**, one at a time, whenever you establish a durable fact or catch
yourself re-deriving one. **No migration project.**

## How a future agent uses it

1. Run `knowledge-map/scripts/query_knowledge_map.sh 'question words'`.
2. Follow the returned card path. 3. Trust the dated fact or run its `reverify`
command. 4. Only investigate if the fact genuinely is not there — then write a
card so it never has to be investigated again.

> Read `KNOWLEDGE_MAP_ARCHITECTURE.md` and `FAQ.md` before authoring facts.
