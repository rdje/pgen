# Inside the Parser: Termination & Performance

> **Part II · Inside PGEN.** This chapter is for contributors who want to understand
> how a PGEN parser stays fast and bounded before they change the engine. It explains
> mechanisms in prose; it does not paste Rust. For the last 100% of detail, follow the
> [Source Map](source-map.md) into the code.

## The promise

A generated PGEN parser must **terminate in bounded, near-linear time and bounded
memory on every valid input**. A parser that hangs, or that exhausts the host's RAM,
is treated as a *correctness defect* — not as "slow." Everything in this chapter
exists to make that promise true, and — just as importantly — to make it *checkable*.

The running stress case throughout is `uvm_pkg` (the Accellera UVM library,
~3 MB of preprocessed SystemVerilog). It is the hardest input PGEN parses today, so
its numbers are the honest upper bound.

## Why a PEG needs a memo — and why that is the whole tension

PGEN parsers are **PEGs** (ordered-choice grammars). A naive PEG can backtrack
exponentially: the same rule can be re-attempted at the same position an exponential
number of times across different alternatives. **Packrat** parsing fixes this by
*memoizing* every `(rule, position)` outcome, so each is computed at most once —
turning exponential time into linear time.

That memo is therefore the source of both PGEN's speed **and** its appetite for
memory. Most of this chapter is about keeping the memo (and the work around it)
bounded without giving up the linear-time guarantee.

## The stateful twist (why "packrat = linear" is not free here)

Textbook packrat assumes a **pure** parse function. PGEN is not pure: its
[semantic store](semantic-store.md) lets the grammar consult parse-time state
(*"is this identifier a type?"*) to make decisions. That makes the parse function
*stateful*, and a stateful packrat parser is **not** automatically linear
(Chida & Kawakoya, CC 2020).

We did not assume — we measured. A scaling probe over store-gated inputs of growing
size showed parse time trending **quadratic (~N¹·⁶ and rising)**, while a stateless
baseline stayed linear. So the statefulness was a real, measured super-linearity that
had to be cured, not hand-waved.

## Four mechanisms that keep it bounded

### 1. O(1) state snapshot/restore instead of cloning

Every speculative step (a branch, an optional, a quantifier) must be able to *undo*
the semantic-store changes it made if it fails. The original engine did this by
**cloning the entire semantic state** on every rule transaction and restoring the
clone on failure. That is O(state) per rule call × O(rule calls) = **O(N²)** — and on
uvm it ballooned the parse to ~26 GB and an apparent hang.

The cure is an **efficient snapshot/restore**: a *checkpoint* records only where the
state currently ends (a few integers, O(1)); a *rollback* truncates back to that point
and undoes exactly the changes made since (O(changes)). This is the published-correct
technique (Laurent & Mens, SLE 2016). Result: the O(N²) clone disappeared and the uvm
peak dropped from ~26 GB to ~12–14 GB.

### 2. Anchored terminal matching

Terminals are matched with regular expressions. The original matcher searched the
*whole remaining input* for the pattern and then checked it started at the cursor —
so every *failing* terminal attempt (the common case in ordered choice) scanned up to
the entire 3 MB tail. That is O(remaining input) per attempt = another O(N²).

The cure: compile each terminal pattern **anchored to the cursor**, so a match attempt
only ever looks at the current position — O(match length), never a haystack scan. This
was the single biggest *time* win: uvm parse time fell **~2.5×** (≈181 s → ≈71 s) with
identical output.

### 3. A bounded, outcome-split memo

On uvm the memo records ~26 million `(rule, position)` probes, and **~81% of them are
failures** — "this rule does not start here." A failure needs to remember nothing
except *that* it failed at that position (so the parser can backtrack immediately);
the position is already the key. So the memo is **split by outcome**: failures live in
a lean set (no per-entry payload), and only successes carry a full cached result.

A cautionary note that lives here on purpose: two *other* memo reshapes were tried
first — sharing subtrees by reference, and boxing the entry's optional fields — and
**both were rejected because the measurement said so**, not because they sounded wrong.
Profiling (below) showed the memo's per-entry *shape* was never the memory bottleneck;
the split is kept because it is a cleaner representation and ~20% faster, not because it
saved memory. Which leads to the most important lesson in this chapter.

### 4. A resource guard that fails loud, never silent

No bound is perfect, so a runaway must become a *classified error*, never a silent
hang or a host-OOM. The corpus harness runs every parse under a memory cap and a
timeout (auto-sized to the host), so a pathological input is reported as a bounded,
named failure and the machine stays usable. The longer-term plan adds the same budget
*inside* the parser as an always-emitted severity (a hang is an error, regardless of
how quiet the logs are set).

## Where the memory actually goes (profile, not guess)

For a long time the residual ~12 GB on uvm was *assumed* to be the memo. It is not.
A `vmmap` profile of the uncapped parse tells the real story:

| Quantity | Value |
|---|---|
| Live (allocated) data | ~13.7 GB |
| Number of live allocations | ~71.8 million |
| Allocator fragmentation | ~13.4 GB (≈50%) |
| Physical footprint (uncapped peak) | ~27 GB |

So the cost is **(a)** ~13.7 GB of live data spread over ~72 million *small*
allocations, and **(b)** roughly as much again in allocator fragmentation that so many
small allocations induce. Shrinking the memo's entry shape cannot move either number —
which is exactly why the boxing and split experiments left peak RSS unchanged. (Under
the resource guard's cap the parse is forced tight to ~14.7 GB and still succeeds, so
uvm already fits a safe host; this is a peak/headroom concern, not a "it doesn't fit"
one.)

The two levers that *do* target this, each its own future work:

- **A different global allocator.** Allocators such as mimalloc or jemalloc are built
  for many-small-allocation workloads and fragment far less than the platform default;
  this is a parser-agnostic, build-level change aimed squarely at the ~50% fragmentation.
  For the regex *speed* campaign this has now been measured and banked: a mimalloc-class
  global allocator is **−29.2%** on regex cold-parse (RGX-0078·5.i.7, scoreboard row
  *mimalloc*), and a never-free bump-arena ceiling probe priced the whole `malloc`/`free`
  axis at **−40.0%**. Because a library must not impose a `#[global_allocator]` on its
  consumers, it is recommended to embedders (the regex integration contract) rather than
  forced in the lib.
- **Fewer allocations.** The ~72 M live allocations are the real floor. Driving them
  down (arena/bump allocation for parse nodes, fewer transient clones per rule) is the
  architectural path below ~14 GB.

### How much RAM does parsing an *N*-byte file need? (measured, per file, over the real corpus)

The section above profiles one pathological input. The question an embedder actually asks is
the opposite one — *given a file of this size, how much memory should I budget?* — and it is
answered by a census rather than by a single profile.

Measured with `docs/tasks/artifacts/eus67/measure_parse_rss.sh` (one process per file, peak
RSS from `/usr/bin/time -l`, profile `sv_2017`) over **all 487 SystemVerilog corpus files
≥ 20 KB**, repeatable to **0.03 %–0.48 %**:

| verdict | n | min | p25 | p50 | p75 | p90 | max |
|---|---|---|---|---|---|---|---|
| accepted | 59 | 1 042× | 2 181× | **2 595×** | 4 334× | 5 889× | **8 158×** |
| rejected | 428 | 874× | 935× | 982× | 1 431× | 3 140× | 4 535× |

Read that as *bytes of peak RSS per byte of input*, above a **14.7–18.9 MB process floor**.
So a 330 KB accepted file measured **1 961 MB**, and a 1.3 MB one **3 178 MB**.

Two consequences worth planning around:

- **Budget from the shape, not from the size.** Peak RSS is linear in the *number of
  repeated constructs*, not in bytes, and the per-construct cost spans **14×** — 29.5 KB for a
  module port against 412.3 KB for a flattened netlist instance. A 100 KB port list and a
  100 KB netlist are not the same parse.
- **A 16 GB host tops out at roughly 1.7 MB – 16 MB of SystemVerilog source**, depending on
  which of those shapes dominates (≈5.4 MB at the accepted median). Flattened gate-level
  netlists are far larger than that, and closing the gap is tracked work, not a settled
  property — see `ENGINE-UNIVERSAL-SERVICES.67`.

⚠️ **The ratio is not measurable for small files, and PGEN's own instrument says so rather
than reporting a number.** The median corpus file is 826 bytes; its whole parse costs less
than the ~19 % run-to-run spread of the process floor it would have to be separated from.
`parse_rss_distribution.py` therefore excludes such rows by a named rule and *counts* the
exclusion on every run, because the alternative — quietly dropping the rows whose
floor-subtracted value comes out negative — silently biases the surviving distribution
upward. That is a general lesson about subtracted baselines, not a SystemVerilog one.

### And where does that memory actually sit? (measured — and the first answer was too confident)

The obvious assumption is that a parse's memory is the tree it builds. Measured, it is not.
`PGEN_REPORT_PARSE_FOOTPRINT=1` (TOOLBOX §3.3b) prints the arena leg — every `ParseNode`,
shaped value, shaped pair and interned string the parse allocated — beside the process's
peak RSS. Over ten inputs, real and synthetic, spanning 30 KB to 1.2 MB:

| input | peak RSS | arena items | share |
|---|---|---|---|
| `br_gh330.v` (36 KB) | 300 MB | 79.6 MB | 27.9 % |
| `t_math_synmul_mul.v` (322 KB) | 1 961 MB | 523.0 MB | 26.9 % |
| `pinmux_reg_top.sv` (1.2 MB) | 3 043 MB | 702.3 MB | 23.2 % |

Those arena items account for **14–36 %** of the footprint (median 27 %), at **5–43
`ParseNode` allocations per input byte**. `typed_arena` allocates chunks that grow and frees none
until the arena drops, so for one revision this chapter could only bound the arena's share by
*28–71 %*; that bound is now measured, and the section below is where it goes.

⚠️ **What that does *not* license is the conclusion "so the memory is not the AST", and this
chapter said exactly that for one revision before it was corrected.** A `ParseNode` is 48
bytes, but `ParseContent::Sequence` is a `Vec<&ParseNode>` and `Quantified` carries one too:
**every such node owns a separate heap allocation of 8 bytes per child, outside the arena**,
and `TransformedTerminal` owns a `String`. The number above therefore measures **node
headers**, not the AST.

### The omission that forced that correction turned out to be worth 0.2 points

Those out-of-arena bytes are now measured. `NodeArena` accumulates them as it allocates —
a post-parse walk is structurally unavailable, because `'input` is unified to the arena's own
scope, so the borrow the parser holds lives as long as the arena and `&mut` is never
reachable (all three escapes compile to `E0502`, `E0502`, `E0505`). Over the same ten inputs:

| | node headers only | + AST-owned heap outside the arena |
|---|---|---|
| share of the floor-subtracted peak | 14.1 – 35.6 % | **14.8 – 36.2 %** |
| median | 27.4 % | **27.6 %** |

**The AST-owned heap is 0.0 – 1.5 % of the arena's item bytes** (median 0.4 %), and the string
payloads — `TransformedTerminal` and the interned rendered strings — measured **exactly zero on
all eleven inputs**. Child vectors are the whole of it.

The reason is worth knowing if you are ever tempted to slim the node representation. Between
53 % and 91 % of all nodes carry a child vector, and on a synthetic `case` with 10 000 arms
**at least 99.999 % of those vectors are empty** — 3 941 540 of them holding 40 pointer slots
between them. That file holds **the same 40 slots the 2 500-arm version holds**: seven thousand
five hundred more arms cost zero resident slots.

⚠️ *Why* they are empty is not measured, and the honest version of this paragraph says so. Two
mechanisms are plausible — a quantifier that matched nothing holds a `Vec::new()`, which allocates
nothing; and a list that *did* grow is handed to the shaped-value arena and freed. What is measured
is that the per-item content does land in the shaped arenas, at **+2 shaped values and +148 shaped
pairs per case arm** — as `PgenValue::Object` pairs rather than the `Array` values an earlier
revision of this chapter named.

So the honest statement is narrower than the withdrawn one and barely wider than the
correction: **the AST — headers and everything a node owns — is a minority of the footprint on
every input measured**. What the remainder *is* was, for three revisions of this chapter, a list of
three guesses. It has since been measured, and two of the three were wrong; the section below is
where that goes.

⚠️ For one revision, closing that omission still did not license the withdrawn conclusion back.
One exclusion was doing all the work: the arena allocates in chunks that grow and frees none, so
the bytes it takes from the allocator exceed the bytes its items occupy — putting the arena
anywhere in **28 – 71 %**. The omission that triggered the withdrawal (the child vectors nobody had
thought to look for) moves the answer by two tenths of a point; the boring one written down from
the start is what kept the question open.

### That exclusion turned out to be about address space, not memory

`typed-arena` exposes no capacity accessor, so PGEN models its chunk arithmetic
(`arena_chunk_model.rs`), driven by the real call sequence — a model rather than a formula, because
for the two arenas fed by `alloc_extend` the resident capacity depends on the *order* the extends
arrived in, not on how many items they carried. The model is not trusted: a probe drives a real
`typed_arena::Arena` under a counting global allocator and demands **exact** byte equality. 230
cases, 0 mismatches; a model perturbed by a single 48-byte item is rejected by all 230.

⭐ **And then measuring it showed the band was never a band about RAM.** The model reports what the
arena took from the *allocator*. A freshly allocated chunk is untouched anonymous memory, and its
pages enter a process's resident set only when written. The experiment that settles it needs no
calibration: run the same workload at `N` items and at `N + 1`, where `N` fills the last chunk
exactly.

| | items | allocated | written | peak RSS |
|---|---|---|---|---|
| fills the last chunk | 22 020 075 | 1 008 MB | 1 008 MB | 1 063 174 144 B |
| one item more | 22 020 076 | **2 016 MB** | 1 008 MB | **1 063 206 912 B** |

One gigabyte of extra allocation costs **32 kilobytes** of resident memory. Chunk slack is address
space, not RAM — and on the ten-input ladder it runs from 2.5 % to **45.7 %** of the arena's
allocated bytes.

⇒ **the 28 – 71 % band was an artifact of bounding allocation when the question was residency.**
Written slots equal live items on 44 of 44 arena measurements, so the item-bytes figure above was
already the resident figure. The honest statement is the one the withdrawal had removed: **the AST
is a minority of the parse footprint on every input measured — 15.6 % to 36.3 %, median 28.6 %**.

### So what *is* the rest? (measured — and two of the three guesses were wrong)

For three revisions this chapter answered that with a list: *the packrat memo, the derivation tape
and allocator overhead*. PGEN now counts the allocator directly (`PARSE-ALLOC-CENSUS:`,
TOOLBOX §3.3c — a counting global allocator that keeps the high-water mark of live requested bytes
and a size-class table taken at that mark). Every structure is identified by its exact byte size,
derived from its construction site: hashbrown's table layout for the memo maps, `typed-arena`'s
chunk growth for the arenas, `Vec` capacity arithmetic for the tape. Over eight inputs, as shares of
near-peak live bytes:

| structure | min | median | max |
|---|---|---|---|
| memo tables (successes) | 18.3 % | 34.5 % | 46.3 % |
| AST arena chunks | 15.6 % | 31.4 % | 47.0 % |
| **thin-memo scratch** | **10.4 %** | **12.7 %** | **44.6 %** |
| failure-memo tables | 4.2 % | 5.5 % | 9.5 % |
| derivation tape | 0.00 % | 0.00 % | 0.55 % |
| not attributed | 3.0 % | 6.1 % | 9.2 % |

Three things there are worth planning around.

**The derivation tape is not where the memory goes.** It is capped at 40 960 words and never reached
a megabyte on this ladder — under 1 % on every input, exactly zero on six of eight. It had been
named as a suspect for three revisions on no evidence.

**Allocator overhead is not either, on this workload.** Requested live bytes and floor-subtracted
resident bytes come out the same size to within a quarter in both directions (ratio 0.584 – 1.230,
median 0.974), which leaves no room for the ~50 % fragmentation the `vmmap` profile above measures
on the uvm input. That profile is a different input on a different instrument; it is not refuted,
but it does not describe this ladder.

**The largest single structure was on nobody's list.** Every generated parser sizes a dense
direct-address memo — `THIN_RULE_COUNT × (input length + 1)` slots of `u64` — before the parse reads
a token, and independently of what the file contains. That is `THIN_RULE_COUNT × 8` bytes per input
byte: 48 for JSON, 232 for VHDL, **872 for SystemVerilog**, which has the most fused-cascade rules.
On a 1.2 MB SystemVerilog file that is 1 029 MB, byte-for-byte as predicted from the source
constant.

⚠️ **And it outlives the parse.** The scratch is leased from a thread-local and its `Drop` puts it
*back* rather than freeing it, so it is still resident after the parse has returned and everything
the parse built has been dropped. Measured: live bytes after return, minus the predicted scratch
size, is a flat 1.6 – 3.8 MB on all eleven inputs — against scratch sizes from 18 KB to 1 029 MB. If
you embed PGEN and parse a large file on a long-lived thread, budget for that table staying put.

### And is that table actually used? (measured: almost not at all)

That was a cost, not a verdict, for exactly one revision: a dense direct-address memo is what makes
the fused-cascade path fast, and a sparse replacement only pays if most of those slots are never
written. So PGEN now counts them (`PARSE-THIN-OCCUPANCY:`, TOOLBOX §3.3d). Over ten real and
synthetic inputs, **occupancy is 0.07 % – 4.58 %, median 3.7 %** — the table is **95.4 % – 99.93 %
never written** — and `store_calls / distinct_slots` is **exactly 1.00 on every input**, so it is a
write-once scatter rather than a working set being churned.

⚠️ That is an *allocation*-side ratio, and the question that decides anything is whether the
never-written pages cost RAM. The ladder's own aggregate cannot answer it — an attempt to bound it
from requested-live-bytes against resident-bytes leaves an unmeasured allocator-overhead term, and
produced a confident, saturated, meaningless result before it was discarded. What answers it is an
isolating shape: a file that is almost entirely *comment* makes the table huge while the parse does
essentially nothing.

| input (synthetic, comment-only) | table size | slots written | peak RSS |
|---|---|---|---|
| 262 KB | 218 MB | 14 | 241.5 MB |
| 524 KB | 436 MB | 14 | 463.6 MB |
| 1 049 KB | 872 MB | 14 | **906.0 MB** |

The slope is **886 bytes of resident memory per input byte**, against a table costing 872 — so the
table is 98 % of the marginal cost, and a lazily-backed table would have shown a slope near zero.
**914 MB allocated, 112 bytes written, 906 MB resident.** `Vec::resize(need, 0)` faults in every
page.

⚠️ **Those three rows are a SYNTHETIC shape, and that is what makes them useful and what bounds
them.** A file that is 99.998 % comment isolates the table by construction, which is the whole point
— and it is not a claim about what any real file does. The population claim is the occupancy above,
measured on real inputs.

If you are budgeting a parse, that is the practical form of it: a large SystemVerilog file costs
roughly 872 bytes of resident memory per input byte before the parser has looked at a single token,
and it is still holding them when the parse returns — measured now on two independent instruments,
the live-bytes subtraction and the allocation lifetime tape, which reports the table's release event
as `NEVER` on all eleven inputs. ⚠️ *How long* after that it survives is a property of the thread's
lifetime and is not measured; the lease's `Drop` puts the table back in a thread-local, so nothing
frees it, but no experiment here has run past the end of a parse.

⛔ **What this does *not* license is a sparse rewrite.** Peak speed is the non-negotiable here, and
trading the dense table's O(1) for hashing is a trade, not a fix. The direction that is not a trade
is to stop faulting in what is never written — the generation stamp already makes an unwritten slot
invalid whatever it contains, so the zero-fill is redundant to correctness. That is tracked work,
not a settled design.

### The memo's peak is partly an artifact of *when* it doubled

The memo tables are the largest named leg above, and a third of what they contribute to peak on some
inputs is not the memo at all — it is the copy. `hashbrown` grows by allocating the new table before
freeing the old, so for the duration of a rehash both are live. PGEN measures this with a **lifetime
tape** (`PARSE-ALLOC-TAPE:`, TOOLBOX §3.3e): one row per allocation above a threshold, carrying the
event at which it was made and the event at which it was released.

Over eleven inputs, at the exact instant the allocation high-water was set:

| | inputs | memo peak ÷ steady | rehash overlap, share of peak |
|---|---|---|---|
| a doubling straddles the peak | **5 of 10** | **exactly 1.5000** | **8.2 % – 15.4 %** (median 15.0 %) |
| it does not | 5 of 10 | exactly 1.0000 | 0 % |

There is nothing in between, because the table doubles and the old one is exactly half the new one.
Whether a given parse pays the spike is decided by where its last doubling falls relative to its
peak — a property of the input's shape, not of the engine.

⛔ **This is not a bug with a fix waiting.** Removing the spike means the final table has to be
allocated once, which means pre-sizing the memo from the input. Measured, the final bucket count per
input byte spans **1.08 to 8.03 — a factor of 7.45** across the same eleven inputs (bucket counts are
powers of two, so quantisation accounts for up to 2× of that; roughly 3.7× is real shape variation).
A pre-size only helps if it lands at or above the final size, so a single length-derived factor large
enough for the worst input would over-allocate the best by more than seven times — against a spike
that costs half. **The spike is priced and accepted.** What *would* scale the memo down is its
296-byte per-entry payload, which is a different question.

⚠️ **Budget for it anyway.** If you are sizing a host for a parse, the memo's contribution to peak
can be 1.5× what the finished table measures, and you do not get to know in advance which inputs pay.

### And a cost no high-water instrument can see

Every memory number above is a *high-water mark* — the arena census, the size-class snapshot, peak
RSS. An allocation that is made and freed between two high-water marks contributes to none of them.
The lifetime tape is the first instrument here with a time axis, and the first thing it found was
traffic:

| input | file size | allocation size | count | freed | mean lifetime |
|---|---|---|---|---|---|
| `br_gh330.v` | 36 673 B | 8 192 B | **220 773** | 220 771 | 29 events |
| `br_gh330.v` | 36 673 B | 16 384 B | **30 561** | 30 560 | 598 events |
| `comp1000.v` | 69 795 B | 8 192 B | **43 437** | 43 435 | 862 events |

**A 36 KB file makes 251 334 heap allocations of two exact sizes — 6.85 per input byte — and frees
all but three.** They cost nothing in memory and they are not in any footprint figure in this
chapter; what they cost is time, in `malloc` and `free`. ⚠️ Which allocation site produces them is
*not* identified — the tape carries a size and two timestamps, not a backtrace — so this is a
measured symptom with a named next instrument, not a diagnosis. It is tracked, and it is parked
behind correctness work rather than fixed on sight.

One qualification survives on the AST side and is not in that conclusion's favour: a quantifier
collects into a temporary vector that is freed once its contents reach the shaped arenas, so those
bytes can be in the *peak* and are resident nowhere by the time anything reports. They are still not
identified individually — but they are now *bounded*, because everything else in the snapshot is
named byte-exactly: whatever they are, they lie inside the 3.0 – 9.2 % that is not attributed.

⚠️ One caveat that applies to every peak-RSS number in this chapter: a ladder run alongside a 10 GB
build read peak RSS up to **28 % low** on the largest inputs, because the kernel reclaims pages under
pressure. The allocation-side figures were byte-identical across the same two runs. Measure RSS on
an idle machine; nothing in the tooling enforces it.

If you are budgeting a parse, this is the practical form: PGEN prints both ends —
`arena+AST touched X MB .. allocated Y MB` — and it is the *touched* end that competes for RAM.

## How we keep it honest

Three habits make the numbers above trustworthy, and they are the rules a contributor
should follow before claiming any performance win:

1. **Measure the global metric, not a hypothesis.** Peak RSS and wall-clock on the real
   stress input decide — not "this struct looks smaller." The boxing experiment *looked*
   like a 5 GB win and was a small *regression*; only the measurement caught that.
2. **Profile before you reshape.** The memo was "obviously" the memory hog for months;
   one `vmmap` run showed it never was. Build the instrument (PGEN has an opt-in memo
   census and a complexity-scaling probe) and read it first.
3. **Change one thing, then re-measure.** Determinism makes deltas meaningful: the same
   input must produce byte-identical output before and after, so any change in time or
   memory is signal, not noise.

These mechanisms are parser-agnostic: they live in the engine and the code generator,
so every grammar PGEN compiles — SystemVerilog, VHDL, regex, the RTL front-ends —
inherits the same bounded-time, bounded-memory behavior for free.

### A fourth habit, learned the hard way: never price a grammar change from today's profile

Rule 2 above says *profile before you reshape*. There is a trap inside it, and PGEN walked
into it in August 2026 while closing a SystemVerilog over-acceptance.

The fix needed a reserved-word exclusion. There were two places to spell it: inside the shared
`identifier` rule, or at the 45 call sites that were missing it. The profile answered
immediately — `identifier` was ~90 % memo hits (so a guard in its body would run only on the
misses), while the wrapper rule `non_keyword_identifier` took **zero** hits on 5.5 M calls (so a
guard there runs every time). Put the guard in `identifier`. The reasoning was written down as a
numeric prediction before the fix, which is the good habit; the prediction was **−8,958,174 rule
entries** and the measured result was **+7,588,879**.

Both profile numbers were correct. The conclusion was backwards, for a reason no profile of the
*old* parser could show:

> **A rule's memo-hit rate is not a property of the rule. It is a property of how many places
> call it** — because that is what the code generator's inlining decision keys on, and an inlined
> reference gets a full frame with **no memo lookup at all**.

Every candidate spelling *moved references between rules*, so every one changed the inlining, so
every one invalidated the profile it was priced from. Building the parsers and measuring them
settled it:

PGEN's code generator will *state* its decision if you ask it — `ast_pipeline
--report-fusibility-census` prints `INLINE-DECISIONS … duplication_cap` and then, per rule,
`refs=<n> body_nodes=<n> INLINED|over-budget`. A rule stays inlined, and therefore takes **no memo
lookup at all**, while its reference count × body size stays under that budget:

| spelling | `identifier` | the wrapper `non_keyword_identifier` | `entries` | `committed` | verdict |
|---|---|---|---|---|---|
| baseline | refs **47** → over-budget ⇒ memoized | refs **7** → INLINED ⇒ 0 memo hits | — | — | shipped before |
| guard moved inside `identifier`, wrapper a bare alias | refs 47 → over-budget | refs 7 → INLINED | **+1.78 %** | −0.00 % | ⛔ refused — entries rose |
| wrapper keeps the guard and **delegates** to `identifier` | refs **2** → INLINED | refs **52** → over-budget ⇒ memoized, 94.5 % hits | −0.89 % | **+0.72 %** | ⛔ refused — committed rose |
| wrapper **matches the token itself** | refs **1** → INLINED | refs 52 → over-budget | **−1.07 %** | **−5.11 %** | ✅ shipped |

**Moving 45 references carried both rules across the budget in opposite directions**, and the memo
boundary followed them. That is why the two spellings that move references are cheaper than the
parser that shipped before: the repeated question is answered one level higher instead of paying a
full frame and *then* re-entering the memoized rule underneath.

But the first of those was still refused, on the *other* binding counter: delegating adds one
committed frame per committed identifier at all 45 rewritten sites. Making the wrapper match the
token directly deletes `identifier`'s committed frame outright — 415,534 → **0** — which is why
`committed` ends up 5 % *below* baseline.

⛔ **The middle row is also where this chapter was wrong, and the correction is the more useful
lesson.** It first explained that arm's +1.78 % as an inlining effect, citing the count of inlined
call sites in the *generated parser* (46 at baseline, 341 for the bare alias). Those counts are
real — but inlining is transitive, so they are emitted sites, not the decision, and the census above
shows that arm changed **neither rule's decision**. Its cost was redirected speculation all along.
⇒ **when a compiler will state its decision, never reconstruct it from the code it emitted.**

⭐ **Two of three candidate spellings were refused on cost, each on a different counter, and neither
reason was visible without building the arm.**

So the fourth habit is: **when a change alters the call graph, the arms are the measurement.**
Build both parsers and compare them per rule and per file. The tooling for that is
[Diagnostic & Debug Toolbox](diagnosing-unknowns.md) §3.7b, and the two rules it enforces are
worth stating on their own:

- **Compare verdicts before comparing costs.** Two arms that accept different languages have
  incomparable costs. In the measured case `committed` moved `+51,611` between arms and looked
  like a regression; the per-file verdicts were identical across all 192 sampled files, and a
  per-rule split attributed the move exactly — one extra committed frame per committed identifier
  at the 45 rewritten sites, minus the reserved words that no longer commit anywhere.
- **A "prohibitive" cost is a claim about one spelling**, never about the fix.

### A fifth habit: when the cost is real, the acceptance must be a predicate the gate re-derives

The habits above assume a cheaper spelling exists. Sometimes one does not — the construct is
required for the grammar to derive its standard's language, every candidate has been built and
measured, and the cheapest is still dearer than the parser that shipped before.

PGEN's parse-cost ratchet refuses a rise by default, so for a while the only outcomes were
*eliminate the cost* or *skip the gate*. An instrument that leaves a legitimate outcome
unrepresentable teaches people to route around it. The fix was a typed acceptance: one row naming
the **exact** from/to integers, plus an `invariant` that is **code in the gate** and is
re-evaluated against the fresh measurement. A row therefore cannot cover a different rise, cannot
cover a rise of a different shape without a code change, and cannot outlive its own justification.

Three of the sixteen coded invariants are exact arithmetic identities over the three binding totals —
rule entries, memo hits, committed entries. The other ten are per-rule or per-file predicates that read
the measured grammar's own reference graph: a rise confined to an introduced sub-graph, a profile
split that only moves work, a host rule's memo eviction, a rule split by caller, a rise on files that
parse *further*, keyword alternatives admitted net of the work a re-spelling retired,
`introduced_wrapper_frames` (release `1.0.213`) — a `committed` rise that sits purely on the frames of
a rule the change introduced as a lifted wrapper, bounded by the commits of the rules it wraps, with
no pre-existing rule committing more; since release `1.0.221` (`ENGINE-UNIVERSAL-SERVICES.99`) the same
predicate admits a LEAF TWIN — a terminal split by edition under a profile dispatcher, which references
nothing but `trivia` and is bounded instead by the commits of the rules that dispatch it — `scope_gated_arm` (release `1.0.214`): one arm
of a pre-existing rule goes behind a scope, so the hosts whose bodies were re-spelled (derived from the
two reference graphs) are asked, answered and committed exactly as before, no pre-existing rule commits
differently in either direction, the run's `committed` rise is exactly the scope markers' own frames,
every pre-existing entry rise sits inside the gated construct and is bounded by the entries of the rules
that consult it, and every pre-existing entry fall is at most the memo hits the introduced memoized
wrappers gained — shadowing, never lost work — and, the newest, `typed_replacement_of_opaque_terminal`
(release `1.0.217`): a construct the baseline consumed with ONE opaque terminal (the compiler directive,
a regex swallowing the line) is now derived by typed productions, and every position where the opaque
terminal was tried and failed is guarded by one positive lookahead on the same line shape; every
pre-existing rule that commits or is entered more sits inside the typed sub-graph (the tokens the typed
derivation now consumes one by one), those consumed commits are at most the introduced frames, the
`committed` rise is exactly the introduced frames plus the consumed commits net of what was lost
elsewhere, the pre-existing entry rises are covered by the entries the guard retired, and the memo rise
is at most the typed attempts — the unguarded spelling, which tried seven directive productions at
71 972 item positions holding no directive, is exactly what its coverage clause refuses; and
`lookahead_replay_occurrences` (release `1.0.223`, `ENGINE-UNIVERSAL-SERVICES.100`): a change un-gates an
alternative and fronts its twin with a lookahead on a sibling the engine already memoizes at that position
(`!interface_instantiation`), so the guard is a pure lookup — the sibling's entries and memo hits rise by the
same count and it commits nothing — and no sampled file moves its verdict or furthest; yet `committed` rises,
because it is an OCCURRENCE count that counts a memo replay and a successful-but-losing branch with
multiplicity (C3-B), and the predicate admits exactly that artefact: the sibling a pure lookup, no file
advanced, every `committed` riser reachable from the guard, the un-gated or the introduced rules (or an
ancestor of the un-gated rule within its own rise — a losing success is counted on its callers), every
`entries` riser from the introduced or un-gated ones (or a loop-continuation try, the continued body loop
trying the parent's siblings once more, bounded the same way) — while its honest bound says the number is inflated and
routes a work-only counter beside the occurrence count. Its second shape (release `1.0.225`, `SV-CORPUS-GRAD.3.54`) has
no lookahead in the spelling: an ORDERED choice whose alternatives share a prefix replays that prefix from the memo
wherever the first alternative fails — `!package_scope` the shared prefix, `~non_typedef_package_scope` the un-gated
host — and the same clauses read the same artefact; and `guarded_typed_reading` (release `1.0.230`,
`ENGINE-UNIVERSAL-SERVICES.105`): a POSITIVE lookahead added to a reading the grammar always offered — `data_type
&( declaration_identifier | hash )`, the typed arm admitted only where a declarator follows, so a visible typedef
name that is the declarator falls to the implicit sibling — moves a RENAME (the copied reading rises by exactly what
the reading it replaces falls), the guard's LOOKUPS (parsed once, replayed by the declarator: entries and memo hits on
the subjects and their sub-graph) and the KEPT PUSHES of a successful positive lookahead (`committed`, counted again on
replay), and the predicate admits exactly that: the rename exact on every metric, no sampled file regressed (a
widening's own rows may advance), every riser an introduced rule, inside the guards' sub-graph or a declared host's own frames (a
guarded arm answered from the memo instead of re-parsed), and the committed rise
outside the introduced reading at most the guards' own entries — the clause that refuses the twin-ALTERNATIVE spelling
of the same widening, which the tournament re-derives (`committed +3.41 %`, measured and refused); and
`reached_files_and_contained_guards` (release `1.0.239`, `ENGINE-UNIVERSAL-SERVICES.110`, `SV-CORPUS-GRAD.27`): a
widening that ALSO guards a pre-existing site everywhere — files ADVANCE (accepted `no → yes`, or `furthest` strictly
forward: their trees commit) while every file that opens a wildcard import pays the guard's lookups — so neither
`advanced_files_only` (every other file identical) nor containment (committed flat) can hold. Every cost column is
additive over files, so the predicate derives the advanced set from the run's own per-file numbers, takes a per-leaf
subset artifact with the per-rule costs of exactly the files the change REACHED (advanced, or a rule new to the
measurement committed in it, or a declared reach marker entered in it — the instrument's per-file `new_rule_commits`
and `reach_marker_entries`, the markers tracked in `reach_markers.tsv`) under both parsers (bound to the run
twice: file list = derived set, per-rule sums = per-file sums on every metric), subtracts it from the whole sample,
and requires every rule NOT reachable from the introduced set to do no more work on the files the change did not reach (entries and committed
byte-identical, memo hits not fallen) (reached: advanced, or a rule new to the measurement committed in it, or a declared reach
marker committed in it — `reach_markers.tsv`); its evaluations caught the `net_port_header` split running its second
arm at every directed port and a shape tainting the memo of keyword-typed ports, and its honest bound says confined
is not unavoidable. Each has
refusal arms in its self-test, so a row cannot
borrow an invariant whose shape it does not have. For example, admitting one more keyword alternative into
an ordered choice costs, at every position the choice is attempted, exactly two entries (the
terminal's own body, plus one *memoized* lookup of the shared whitespace prefix an earlier
alternative already resolved). Hence `Δentries == 2 · Δmemo_hits`, with `Δcommitted == 0` saying the
added alternatives never actually matched. The day one of them matches, `committed` moves, the
identity fails, and the acceptance correctly stops covering the rise.

**The fourth invariant is not an identity, and the reason is the interesting part.**

Restoring a `randomize_call` alternative that IEEE 1800 gives `primary` — without which
`std::randomize(a, b) with { … }` is unreachable from every expression — measures
`Δentries +1,917,021`, `Δmemo +1,012,779`, `Δcommitted 0`. The ratio is **1.893**. No identity
fits, and inventing a fourth one over the same three numbers would be numerology.

> **Three totals cannot distinguish *"the added alternative speculates inside its own sub-graph"*
> from *"the parser now speculates everywhere"* — and that distinction is the whole question.**

So the fourth invariant asks a structural question instead, over evidence the instrument had been
collecting and discarding on every run: the **per-rule** entry counts.

```text
containment(introduced) :=
    Δcommitted <= 0                    no accepted derivation got dearer
  ∧ no rule's entry count FELL         the change is purely additive
  ∧ every rule whose entries ROSE is reachable, in the GRAMMAR's own reference graph,
    from one of the `introduced` rules the rise cannot escape its subtree
```

It discriminates on real, measured arms rather than constructed ones — and the RED one is a fix a
real doctrine really refused:

| arm | introduced | risers | fell | escaped | verdict |
|---|---|---:|---:|---:|---|
| a `data_type` alternative in an assignment-pattern key | `data_type` | 54 (+173,715) | 0 | **0** | ✅ contained |
| a reserved-word guard moved into the shared `identifier` rule | `reserved_non_keyword_identifier` | 82 (+17,864,852) | 238 | **82** | ⛔ not contained |

The second names its own escapees — `identifier +9,003,436`, `non_keyword_identifier +8,816,751` —
which is the grammar-wide redirection of the search that the row above it does not have.

Three design points are worth stealing:

- **The scope lives in the row, not in the gate.** `introduced` is a column of the acceptance
  record, checked two-sided: a scoped invariant with no scope refuses, and an unscoped invariant
  carrying one refuses too. Putting the scope in the gate would let one code change quietly
  re-scope every past acceptance.
- **The reference graph is derived in the run that took the measurement**, from the same parsed
  envelope the grammar's identity digest is taken over, and it carries that digest so a consumer can
  refuse a graph describing a different grammar. Reading it from a build artifact once produced a
  containment verdict computed against the wrong arm entirely.
- **An acceptance the gate cannot evaluate is a breach, never a pass.** If the per-rule evidence is
  missing, the gate fails and says so. The alternative is a measured rise that nobody checked,
  reading green.

⚠️ **And the honest bound is stated in the invariant's own docstring, where it will be read.**
Containment says the rise is *confined* to the construct that caused it. It does **not** say the
rise was *unavoidable* — the table above is itself the proof that a contained-looking cost can still
have a strictly cheaper spelling. Only another arm can settle that.

### A sixth habit: a rise the release does not wait for still has an owner

The five habits above end in one of two places: the cost goes away, or a coded invariant explains
it. A functional release can end in neither, and the director's ruling says it must not wait:
functionality first, then speed with functionality locked
(`docs/decisions/feedback_correctness_before_speed.md`).

SystemVerilog `1.0.256` is the first such case. It reads the expression as the standard writes it,
and it spells ports, hierarchical paths and class types the way the standard does. On the gate's 192
sampled files:

| Counter | `1.0.255` | `1.0.256` | Change |
| --- | --- | --- | --- |
| `entries` | 407,894,592 | 417,806,747 | +2.43 % |
| `memo_hits` | 174,739,392 | 175,248,748 | +0.29 % |
| `committed` | 7,129,342 | 6,904,353 | −3.16 % |

No sampled file changes its verdict. The rise has no single shape: 90 rules are new to the
measurement, 6 are retired, and the rules that were already there move both ways.

The sixteenth invariant, `deferred_by_functionality_first` (`ENGINE-UNIVERSAL-SERVICES.182`), gives
that outcome a form without turning the gate into a waiver. A row under it holds only while:

- the row names the exact from/to integers, as every row does;
- the row's leaf is an **open** leaf of its task tree (here `SV-SPEED.5`), so the cost has an owner;
- that leaf's own text records the metric and both integers, so the tree, and not only the gate's
  file, says which rise waits on it.

When the leaf closes while the row is still live, the row refuses: the owner went away and the cost
stayed. The gate also prints a per-rule reading for the owner, and the reading decides nothing:

```text
owned by an open leaf (`pending`) that records `entries` 407,894,592 -> 417,806,747; the reading for
the leaf: 90 rule(s) new to the measurement (+9,520,101), 6 retired (-2,102,572), pre-existing rules
+6,685,637 up and -4,191,011 down, of the rise +2,313 on 22 rule(s) outside the sub-graph the new
rules reach
```

SystemVerilog `1.0.257` is the second case. It reads names, indices, calls and lists as they are written
(`SV-AST-SHAPE-FIDELITY.19` to `.25`), on an engine whose inline groups no longer take their rule's template
(`ENGINE-UNIVERSAL-SERVICES.189`). On the same 192 files:

| Counter | `1.0.256` | `1.0.257` | Change |
| --- | --- | --- | --- |
| `entries` | 417,806,747 | 426,290,493 | +2.03 % |
| `memo_hits` | 175,248,748 | 177,343,760 | +1.20 % |
| `committed` | 6,904,353 | 6,812,582 | −1.33 % |

Again no sampled file changes its verdict. 12 rules are new to the measurement (+10,427,869 entries) and 6 are retired (−366,587). Of the rise on rules that were
already there, all but +28,565 entries falls inside the sub-graph the new rules reach. The two rises are rows under
the same invariant, owned by `SV-SPEED.6`. Counted on the two release probes, a parse retires +0.18 % more instructions on
80 files of the corpus (geometric mean), between −0.67 % and +1.46 % per file.

⚠️ **The honest bound:** this invariant explains nothing about the rise. It records who owns it. The
owning leaf still has to attribute the rise to the changes that caused it, then remove it, prove it
irreducible under a coded invariant, or show it is the price of the language.

---

## The latency campaign: closing the gap to PCRE2 (small-input speed)

The section above is about the *big* input (uvm, ~3 MB) staying **bounded**. This section
is about the opposite end — the *small* input being **fast**. They are different problems
with different profiles, and this is the story of the second one, told as a running
scoreboard so it can be watched as it improves.

> The campaign's full narrative — the method, the refuted roads, the named lessons, and
> how it ended — is told in its own chapter,
> [The Speed Journey: 496 µs → sub-1 µs](speed-journey.md).
> This section is the *mechanics* record: what each lever is, how it works, and what it
> measured.

### Why it matters, and what "fast enough" means

PGEN's regex parser is the compile front-end for [RGX](parser-families.md). When a tool
compiles thousands of regular expressions, PGEN's *parse time per pattern* is that tool's
*compile time per pattern* — so it is measured not against "is it linear?" but against the
industrial baseline for the same job: **PCRE2's compiler**. The closure target is a
**relative** one:

> geomean( PGEN-parse-time / PCRE2-no-JIT-compile-time ) **< 5×** over the PCRE2 test corpus.

Correctness is the floor, never the trade: in this campaign **any** optimization that flips
a single conformance verdict or breaks parity is rejected outright, no matter how much
faster it is. Speed is earned only on top of a parser that stays exactly as accurate as it
was. (This is the operational form of *correctness before speed*.)

### The systemic thesis

The slowness is **not** a regex quirk — it is hypothesized to be inherent to the *shared*
parse machinery every PGEN grammar uses, so it slows JSON, VHDL and SystemVerilog too. That
thesis is testable, and we test it rather than assume it: every profile below is taken
across **regex + JSON + VHDL**, and a lever only counts as a real win if the cost it removes
lives in **shared engine code** (so all parsers benefit), measured globally.

### Where the small-input time actually goes (profile, not guess)

Same discipline as the memory story: profile first. A release-build `sample` profile of a
hot regex parse (macOS, 1 ms) attributes the self-time like this:

| Cost centre | Share of self-time | What it is |
|---|---|---|
| `libsystem_malloc` (alloc/free/memmove) | **~59%** | the *symptom* — the parser allocates a great deal |
| Backtrack/rollback path | ~24% (call-graph) | work done on **every failed speculation** |
| Per-rule annotation-table lookups (SipHash) | ~6% | a hash lookup per rule entry, even when the table is empty |
| String formatting | ~4% | trace-context strings built and discarded |

The headline is that the dominant cost is **allocation**, and the dominant *source* of that
allocation is the **backtracking itself**. PGEN's `|` is a longest-match tournament: at each
position it tries *every* viable alternative and keeps the longest. Parsing a 4-character
literal like `"test"` therefore tries ~30 `atom` alternatives per character, and **most of
them fail and backtrack** — so the per-backtrack overhead is multiplied by a very large
number. That is why a trivial pattern still costs ~130–160 µs: it is not the matching, it is
the machinery around each speculative attempt.

A red herring worth recording (the chapter's recurring lesson): the parser rebuilds a
per-grammar directive table in its constructor, and that *looked* like an obvious ~160 µs
fixed cost. The profile refuted it — construction is **~0.7%** of the time; the parse
dominates. We did not act on the guess.

The systemic check held: JSON (a predicate-free grammar) and VHDL (a predicate-carrying one)
show the *same* shape — the same allocator dominance, the same shared `RecursionGuard` and
backtrack-path costs — confirming the cost is in the engine, not any one grammar.

### The scoreboard

Regex 8-pattern micro-bench, release build, geomean of per-pattern parse time. Because the
bench machine is often shared, the **noise-floor minimum** per pattern is the reported
statistic (it is immune to unrelated CPU contention and reproduces exactly run-to-run);
every delta is proven by a *decisive baseline* — stash only the change, rebuild, re-measure
back-to-back, so the difference is caused by the change and nothing else.

| # | Lever | Layer | Regex geomean | Δ | Status |
|---|---|---|---|---|---|
| RGX-0073 | Optim #1–#16 (rule-names `&'static`, `FxHashMap` memo, anchored terminals, borrow-in-place, predicate-free fast-paths, worker cache, …) | engine + codegen | — | ~2–3× under the pre-optim reference | landed |
| 6.0 | Memo split by outcome | engine | — | ~20% faster (uvm) | landed |
| RGX-0078 · 1 | **Rollback scope-restoration guard** — skip the active-chain clone + `scopes` rebuild on the backtrack path when no scope state changed | engine (shared runtime) | 422 µs → **344 µs** | **−18.6%** | **landed** ✓ |
| RGX-0078 · 4.a | **Free AOT build flags** — `[profile.release] lto="fat" + codegen-units=1` (was cargo defaults: no LTO, 16 codegen units) | build config (parser-agnostic) | 332 µs → **310 µs** | **−6.7%** | **landed** ✓ |
| RGX-0078 · 4.b | `target-cpu=native` (on top of 4.a) — commonly assumed a free win | build flag (machine-specific) | 313 µs → 324–327 µs | **+4% (worse)** | **rejected** ✗ |
| RGX-0078 · 4.c | PGO (profile-guided optimization, on top of 4.a) | build process | 308.6 µs → 305.4 µs | −1% (lower bound) | **not landed** ✗ |
| RGX-0078 · 5.a | **FxHash the per-rule annotation-table lookups** — swap the two per-rule-entry directive maps (`directives_by_rule` + `branch_directives_by_rule`) from the std SipHash to `FxHashMap` *(completed by the `-0207` store swap on the 1,038 ns floor: the semantic store's three remaining std-`RandomState` maps — the fact index's `by_kind`/`by_scope_and_name` and the state's `predicate_defs` — went FxHash too, removing the last SipHash rounds from the parse path; −0.69% corpus geomean, zero flips, determinism strictly increased — fixed-seed hashing replaces per-process-random)* | engine (shared runtime) | 320 µs → **303 µs** | **−5.4%** | **landed** ✓ |
| RGX-0078 · 5.c | **First-set predictive dispatch** — before a top-level branch tournament evaluates a branch, peek the next input byte and SKIP any non-nullable branch whose sound FIRST-set can't begin a match there | codegen (parser-agnostic) | 303 µs → **76 µs** | **−75% (~4×)** | **landed** ✓ |
| RGX-0078 · 5.d.2 | **Lazy winner-only materialization** — defer each branch's return-annotation transform + clone and run it once, for the winner only (explore in lockstep, don't re-do work per candidate) | codegen (parser-agnostic) | 75.5 µs ≈ 75.9 µs | **~0% (neutral)** | **reverted** ✗ (idea preserved) |
| RGX-0078 · 5.d.4 | **Node arena** — allocate every child `ParseNode` in a per-parse bump arena (`typed-arena`) and hold children as `&'input` references instead of `Box`/`Vec<ParseNode>`, so the profiled ~55% construction-`malloc` collapses to a handful of arena growths freed in one shot | codegen + engine (parser-agnostic) | 75.0 µs → **58.6 µs** | **−21.9%** | **landed** ✓ |
| RGX-0078 · 5.g | **Construction cache** — the post-arena re-profile found ~12% of every parse was spent REBUILDING the grammar-constant compiled annotation tables (std-map SipHash inserts, ~92 small strings, every key hashed twice, full drop at parse end); they are now built once per process and every parser instance shares the one table | codegen + engine (parser-agnostic) | 58.6 µs → **56.8 µs** | **−3.8%** | **landed** ✓ |
| RGX-0078 · 5.e | **GLL + graph-structured stack** (the research-grade general lockstep form) — adjudicated by a literature-first design spike instead of a build: the engine is already a memoized, first-set-pruned, near-deterministic recursive-descent parser (backtrack residue ~2.2%), exactly the regime where the literature shows GLL's descriptor/GSS/SPPF bookkeeping costs orders of magnitude more than adaptive top-down parsing buys | (not built — design spike only) | — | predicted net-negative | **refuted** ✗ |
| RGX-0078 · 5.i.1 | **Cost-decomposition census** (the planner rung's step 0) — six measurement-only strip-variants of the generated parser, each byte-identity-proven, pricing every piece of per-entry machinery; discovered that ≈32% of the parse is unconditional bookkeeping waste (trace-naming strings, tournament allocs, context strings) and fixed the planner pass order (see the census section below) | (measurement only — nothing landed) | 56.7 µs → 38.7 µs with all strips applied | **−31.7% measured ceiling** | **measured** — P0 landed as 5.i.2 |
| RGX-0078 · 5.i.2 | **P0 — lazy/no-alloc protocol hygiene** (the census's V1+V2+V3 surfaces made permanent, observability-preserving): rollback labels travel as a cheap `Copy` enum materialized into text only inside the trace-enabled branch (was: two `String`s per failed speculation + a `format!` per successful tournament branch, consumed only under trace); the branch tournament iterates its rotated order as `(step + offset) % n` instead of collecting a `Vec` per execution, and the partition-group string is built only when partitioning is enabled; the rule-context stack stores `Cow<'static, str>` pushed borrow-only from rule-name literals (generated parsers) and interned names (interpreter). Trace output with tracing ON is byte-for-byte unchanged — proven by a 923-line trace-payload diff | engine + codegen (parser-agnostic) | 56.7 µs → **42.0 µs** | **−25.8%** | **landed** ✓ |
| RGX-0078 · 5.i.3 | **P2 — degenerate-tournament byte-switch dispatch**: where FIRST-set analysis PROVES a rule's top-level branch tournament degenerate (every branch's admissible first bytes decided and pairwise DISJOINT, terminals whitespace-sensitive, no branch predicates or branch-start effects), the generated rule dispatches with ONE `match` on the next byte straight to the only branch that could match — eliding the per-branch guard-scan loop, the tournament semantic checkpoint, the winner's delta-extract/rollback/replay round-trip, and the `should_take` cascade (the sole candidate still runs under `try_parse`, so failure restores state exactly as before). 41 of regex's 112 top-level choice sites qualify (the single-char alternation leaves — `letter`'s 52-arm tournament becomes one byte switch); a new DEGENERACY census (`--report-fusibility-census`) measured the surface and predicted −3–7% before any code | codegen (parser-agnostic; census-verified gate) | 42.0 µs → **39.7 µs** | **−5.3%** | **landed** ✓ |
| RGX-0078 · 5.i.4 | **P1a — cascade/wrapper inlining, memo preserved**: a call site of a provably collapsible wrapper rule (on no reference cycle, no semantic directive in any phase, not the entry rule, not dialect-gated — the inline census's gates) receives the rule's BODY inline under a new emitted `inlined_frame_call` engine helper instead of a method call. The helper preserves the per-frame observability verbatim (entry counter, transactional coverage push, furthest-position, `memoized_call` with the memo intact, the method-identical exit trace lines), so rule-entry counters, outcome dumps, ASTs, and certification pins stay byte-identical BY MEASUREMENT; elided per frame: recursion-guard enter/exit, rule-context push/pop, the `--trace-rules` scope probe, the two needs-raw annotation probes (statically folded for every directive-free rule — a ride-along that applies to rule methods too), and the call frame itself. A measured code-size budget (capped-transitive body weight ≤ 12 gen-AST nodes, weight × reference-sites ≤ 192, shared with the census's `INLINE-DECISIONS` report) bounds the duplication: 128 of regex's 204 eligible rules are inlined; a tighter budget variant was built and measured — and lost | codegen + one emitted helper (parser-agnostic; census-shared gate + budget) | ≈39.7 µs → **≈36 µs** | **≈−4–7%** (alternated sessions −3.5/−3.9/−6.7%) | **landed** ✓ |
| RGX-0078 · 5.i.4 | **P1b — memo elision at inlined frames**: the inlined-frame helper runs the body DIRECTLY instead of through `memoized_call` — eliding, per inlined entry, the packrat probe cascade (fail-set, tainted-map, success-map) and, per inlined success, the memo insert (`node.clone()` + semantic-delta/coverage extraction + map insert). Result-neutral by the memo's own soundness contract (a pure, taint-gated cache — replay ≡ re-execution wherever a replay was legal; the inlined subgraph is additionally acyclic and directive-free by the census gates); a former cached hit re-executes the budget-capped body, whose non-inlined children keep their own memoized methods. ASTs, per-rule COMMITTED counts, and certification pins stay byte-identical BY MEASUREMENT; raw-entry counters change *truthfully* where former hits re-execute (the census priced 324 lost hits at the budget, ceiling ≈−6–18%, recorded before emission) | codegen (one emitted-helper hunk; parser-agnostic) | ≈36 µs → **≈32 µs** | **≈−7–12%** (five alternated rounds −7.2…−12.2%, all 8 patterns faster; best-mins −10.3%) | **landed** ✓ |
| RGX-0078 · 5.i.5 | **P3c-i — the store's epoch fast path**: a re-profile of the harvested benchmark refuted the remaining "selective machinery" paper ceilings (the whole packrat cache now costs ~3%, the recursion guard ~0.5%) and named the real residue — the C3-B tournament's checkpoint/delta/rollback protocol, paid in full even when the semantic store never changed (98.8% of all rollbacks and 93.6% of all delta extractions, measured by a four-counter census). The fix is one engine-side O(1) proof: the checkpoint stamps the store's monotone write epoch, and when the epoch and the deferred-obligation count are both unchanged, the delta extraction returns a canonical empty delta (skipping its two unconditional clones) and the rollback returns immediately (skipping the index walk, truncations, and chain compares) — counters, traces, and every parse output byte-identical | engine (`semantic_runtime.rs` only; every parser + the interpreter inherit it, no regeneration) | ≈35 µs-era → **≈31 µs** | **−11.2%** (five alternated rounds 0.870–0.899, all 8 patterns faster; best-mins 34.51 → 30.63 µs) | **landed** ✓ |
| RGX-0078 · 5.i.6 | **P4-i — the `@constraint` constant-fold**: the fresh profile's top named symbol (6–8% of the parse) was the generated rule exits re-evaluating grammar-constant `@constraint` strings — every live one descriptive prose like "produces control character" — through the full relational-expression machine (~9 byte-walks + ~9 allocations per evaluation, ≈1 µs each) to conclude, every time, that non-empty prose means "true". The generator now runs the same classification once, at code-generation time, under a gate strictly narrower than the runtime evaluator (every banned character maps to one evaluator feature; bare identifier chains are excluded because a `$`-less reference resolves against parse content), and emits *nothing* for a provably constant-true check — dead code by construction, no observable surface; real relational expressions keep the runtime path verbatim | codegen only (`ast_based_generator.rs`; regenerated parsers, engine + grammars untouched) | ≈31 µs-era → **≈27.4 µs** | **−12.1%** (five alternated rounds 0.868–0.887, all faster; best-mins 31.30 → 27.38 µs; the evaluation-heavy patterns −26…−31%) | **landed** ✓ |
| RGX-0078 · 5.i.7 D0 | **FIRST-set resolution through regex-literal terminals** — the shared FIRST analysis learns to derive a regex terminal's admissible first bytes from the pattern's own syntax tree (character classes — negated included — map to UTF-8 lead-byte ranges, literals contribute their first byte, an exactness-licensed subtraction handles the negative-lookahead idiom, anything undecidable keeps the conservative "always try"); pure analysis — the two already-landed emissions (prune guards + byte-switch dispatch) simply see more at the next regeneration (byte-switch sites 41 → 60, the literal-matching spine guarded) | analysis only (`first_set.rs`; parsers regenerate, engine untouched) | ≈27.4 µs → **≈24.7 µs** | **−10.0%** (all 5 rounds, all 8 patterns faster; 346 discarded entries killed, committed counts exactly unchanged) | **landed** ✓ |
| RGX-0078 · 5.i.7 D1 | **Second-byte (FIRST₂) prune guards** — the per-branch prune guard learns to refuse on the *second* byte too (a `\Q` branch skipped outright when the input reads `\b`), licensed branch-by-branch by a furthest-position-parity proof (only branches that provably enter no rule past offset 0 earn the sharper guard); the guard form needs no pairwise disjointness, so it fires beyond the sketched nested-switch model | codegen analysis + guard emission (parser-agnostic) | ≈23.6 µs → **≈18.9 µs** | **−19.8%** (all 5 rounds; 541 of 1,540 residual discards killed, committed exactly unchanged — over-delivered the −6–12% ceiling) | **landed** ✓ |
| RGX-0078 · 5.i.7 Q | **Quantifier attempt-elision guards** — min-0 quantified/optional sites skip their element's doomed attempt when the next byte cannot start it, under an exact one-line furthest-position emulation emitted only where the counterfactual is decidable (bare-reference elements; terminal-only sites need none; mixed frontiers stay unguarded rather than guess) | codegen (parser-agnostic; census-priced) | ≈19.0 µs → **≈18.2 µs** | **−4.3%** (all 5 rounds; 285 of 999 residual discards killed, `class_zero_width` 134 → 0; character_class −12.7%) | **landed** ✓ |
| RGX-0078 · 5.i.7 D2-A | **The observability twin & the fused cascade graph** — every acyclic, provably effect-free grammar region is emitted twice: the untouched protocol methods (memoization, counters, coverage, trace — everything the diagnostic surfaces read), and a compact fused `cascade_` function per region rule with the per-rule protocol frame elided; a parse with no diagnostic consumer runs the fused graph, and any consumer routes to the protocol graph automatically, so every observable pin stays byte-exact by construction (see the twin section below) | codegen (parser-agnostic; census-planned, all 11 parsers) | ≈17.8 µs → **≈15.4 µs** | **−13.6%** (all 5 rounds; every pattern faster; character_class −27.6% = the planned anchor; fused execution proven by live-stack profile) | **landed** ✓ |
| RGX-0078 · 5.i.7 D2-B | **The cyclic-spine fold + the thin memo** — the fused graph extends through the grammar's recursive core (for regex: pattern/alternation/concatenation/piece/atom and the group families), so a bare parse descends the whole spine in fused code; cycle-participating rules keep exactly the protocol parts that are load-bearing on a cycle, in lean form: the recursion-guard check (infinite/left-recursion detection is exact only if every cyclic rule participates) and a thin memo whose entries carry the protocol memo's own taint classes — a pure entry (no store read, no store write) replays at any store state, a store-reading entry replays only while the store is provably unchanged (the write-epoch license), and a store-mutating body is never cached, re-executing honestly instead (a value-only replay would skip effects the protocol re-applies from its stored delta) | codegen + one engine type (parser-agnostic; census-planned at the cyclic-spine increment, all 11 parsers) | ≈15.8 µs → **≈14.0 µs** | **−11.4%** (all 5 rounds; every pattern faster; the first cut validated entries against a global store-unchanged check and *regressed* the two fact-writing patterns +3/+15% — the per-entry taint classes are what fixed it, proven by a controlled A/B) | **landed** ✓ |
| RGX-0078 · 5.i.7 mimalloc | **A mimalloc-class global allocator** — the parse builds and drops many short-lived value nodes, so the platform allocator (`malloc`/`free`) is on the hot path. A measurement-only ceiling probe (a never-free bump `#[global_allocator]` — every `malloc` a pointer bump, every `free` a no-op) priced killing that cost at **−40.0%** of the min-metric time; a mimalloc swap captures 73% of it. The **library** deliberately sets no global allocator (that stays the embedder's choice), so this is banked as the *recommended production configuration* (documented in the regex integration contract) and the campaign's baseline — not a lib code change. Correctness-neutral by construction (an allocator cannot change program semantics for a program with no allocation-address dependence — the 4.a build-profile precedent) | allocator / build config (embedder-selected; recommended) | ≈13.8 µs → **≈9.77 µs** | **−29.2%** (fat-LTO alternated 5×2000 geomean-of-mins, deterministic, every pattern faster; the never-free-arena ceiling that priced it was **−40.0%**) | **landed** ✓ (recommended) |
| RGX-0078 · 5.i.7 P-env | **Hoist the per-parse `getenv` to a process-once cache** — every generated `parse()` read `std::env::var("PGEN_REPORT_MEMO_STATS")` *twice per parse* (the observability-twin fused-vs-protocol routing compute + the post-parse memo-report gate), and each call is a `getenv`/`__findenv_locked` locked linear scan of the whole `environ`. A `sample` profile of the malloc-free build (RE-PROFILE #12) priced it at ~3% of the parse; because the read is codegen-emitted, *every* generated parser paid it *every* parse. The flag is a process-launch diagnostic switch (nothing sets it mid-process), so it is now read once into a process `OnceLock<bool>` (`report_memo_stats_enabled()`) and the per-parse syscall is gone. Correctness-neutral by construction — the fused-vs-protocol routing decision is a process-level constant, so every parse output is byte-identical (proven: the differential-equivalence gate stays green over all 11 regenerated parsers) | engine helper + codegen (parser-agnostic) | ≈9.77 µs → **≈9.54 µs** | **−2.3%** (fat-LTO alternated 5×2000 geomean-of-mins, every round *and* every pattern faster; `literal_simple` −5.4% — the cheapest pattern, where the fixed syscall is the largest share) | **landed** ✓ |
| RGX-0078 · 5.i.7 MTB-B | **Match-then-build: the derivation-tape fold** — no fused rule constructs a value during matching anymore. The match pass runs the same control flow (guards, speculation, tournament islands) but appends POD *events* to a derivation tape (which branch won, how many iterations committed, where a dynamic terminal ended); failed speculation truncates its tape segment, and only the committed derivation gets one value-construction walk at the end — so the doomed values that dominated allocation traffic (≈91% of in-metric alloc events, ≈96% of bytes) are truncated un-built. The cyclic spine joins the fold with memo protection intact: the cycle-participant thin memo's payload becomes the derivation segment itself, spliced back onto the live tape on a hit. Byte-identical by the full oracle battery — including the differential-equivalence gate, which caught (and forced the fix of) a subtle build-side `$text` slicing defect before landing | codegen (parser-agnostic; the fused bare-parse graph) | ≈9.54 µs → **≈8.90 µs** | **−8.8%** (fat-LTO alternated 5×2000 geomean-of-mins, mimalloc, every round and every pattern faster; the directional ceiling said −45…−53% — the honest record is that sampled-share models keep over-pricing, and the land gate is the measurement) | **landed** ✓ |
| RGX-0078 · 5.i.7 REPRESENTATION | **The committed-value representation: serde `Value`/`BTreeMap` → the arena-`Copy` `PgenValue`** — the values a parse *commits* (return-annotation objects, arrays, property accesses, typed literals) were eagerly-built `serde_json::Value` trees: a `BTreeMap` node per object, a cloned `String` per template key, and a DOUBLE deep-clone per nested reference (`content.clone()` then `.to_json_value()` cloning the subtree again — 912 such sites in the regex artifact; RE-PROFILE #13 priced the machinery at CONSTRUCT ≈23.3% + TEARDOWN ≈13.3% of the sampled window). Now every committed value is a `PgenValue` — a `Copy` enum over arena slices owned by the same `NodeArena` as the parse nodes: putting a child under a key copies machine words; template object keys are sorted at *codegen* time so an emitted object is ONE arena bump of a stack-built array (no runtime map, no key allocs, no binary search); property access is a sorted-slice binary search (the byte-exact `Map::get` equivalent); teardown is the arena's mass free. The wire format is untouched: `Shaped` serializes under the same `"Json"` tag through a `Serialize` mirror of `Value`'s formatter, proven byte-identical by a dedicated oracle suite, the all-11 differential-equivalence gate (run BEFORE the land decision), a 16/16 dump tripwire, and the typed-hook differential gate | engine value type + codegen (parser-agnostic; all 11 parsers regenerated) | ≈8.90 µs → **≈6.11 µs** | **−32.0%** (fat-LTO alternated 5×2000 geomean-of-mins, mimalloc, every round 0.673–0.681 and every pattern 0.598–0.749 faster; the sampled-share model said ≈25–30% — the first slight *under*-price of the class) | **landed** ✓ |
| RGX-0078 · 5.i.9 D3 BOUNDARY SCANNERS | **Direct-coded frameless scanners at the protocol boundaries** — the fused cascade graph (D2) still called its token-shaped boundary rules (`digit`, `letter`, `name`, the digit-run `@transform` carriers, the predicated `numeric_backreference`, …) as FULL protocol methods: recursion guard, entry counter, coverage/trace checks, rule transaction, and a packrat memo probe per entry — a census cost model fitted on per-pattern bench minima priced a boundary entry at ≈4× a fused-internal one, and recorded a falsifiable −9…−15% expectation band BEFORE emission. Now a SHARED census gate (`compute_boundary_scanner_plan`, the same function the report prints) qualifies each boundary rule into one of three value classes — matched-span `Terminal`, span-fallback `@transform`, or a static-key object template with a read-only post-`@predicate` tail — and codegen emits a frameless `scan_<rule>` per plan rule (19 in the regex artifact), dispatched at bare-path call sites only: fused bodies call it in place of the boundary method, protocol bodies dispatch on `bare_parse`, and every diagnostic consumer keeps the untouched protocol twin. Furthest-position parity is exact by shared implementation (the scan emitter reuses the protocol emitters' own byte-switch/FIRST-prune/Q-guard helpers), and the all-11 equivalence oracle — run BEFORE the land decision — caught and fixed an SV span-vs-token fold divergence the regex tripwire could not see | codegen scan emitter + shared census gate (parser-agnostic; all 11 parsers regenerated) | ≈6.11 µs → **≈5.22 µs** | **−15.5%** (fat-LTO alternated 5×2000 geomean-of-mins, mimalloc, every round 0.845–0.856 and every pattern 0.744–0.904 faster; INSIDE the pre-recorded −9…−15% band — the census model's first confirmed landing) | **landed** ✓ |
| RGX-0078 · 5.i.12 TERMINAL-LITERAL FAST PATH | **`match_lit_ascii` — const-width compares for constant terminal literals** — RE-PROFILE #15 measured `match_string`+libc `memcmp` as the hottest coherent primitive: the literal arrives as a runtime `&str`, so every constant-literal attempt pays a real `memcmp` call, a trace probe, and two UTF-8 boundary checks, even though codegen knows the literal at emission. The STEP-0 census measured the population (regex: 2862 sites, 78.5% one-byte, 100% ASCII; 4852 platform-wide, 95.8% eligible) and priced it on bench minima at −4…−7% bench-wide — the profile window's 14.5% share was digit-pattern-weighted, an over-price the census caught BEFORE emission. Codegen now emits a single `#[inline(always)]` const-generic `match_lit_ascii::<N>` helper per parser and swaps every eligible call site (all-ASCII, ≤8 bytes — for which a successful byte-match PROVES both slice boundaries, since an ASCII byte is never a UTF-8 continuation byte): a cold `logger_enabled` fallback to the verbatim `match_string` keeps every trace byte-exact, then a bounds-guarded const-width compare replaces the libc call. Non-ASCII and long literals keep `match_string` unchanged — Unicode input support is untouched (it flows through the `match_regex`-class terminals) | codegen literal-emission gate + emitted runtime helper (parser-agnostic; all 11 parsers regenerated; ONE shared eligibility fn at every emission site) | ≈5.22 µs → **≈5.05 µs** | **−4.8%** (fat-LTO alternated 5×2000 geomean-of-mins, mimalloc; INSIDE the pre-recorded −4…−7% band, falsification bar −1.8% cleared ~2.7×; rounds 2–5 = 0.936–0.964 with round 1 a named transient outlier; `digit_sequence`/`character_class` −12.8/−12.7% as the attempt-density model predicted, `anchor_complex` +5.1% the one named counter-mover) | **landed** ✓ |
| RGX-0078 · 5.i.14 THIN-MEMO SPINE MACHINERY | **Three compounding machinery elisions on the fused cascade's cycle-participating `atom`/`piece` spine** (the STEP-0 census measured it at 18.8% of parse entries). **C1** — the recursion guard's per-entry cycle check scanned the parse stack with a `&'static str` content (length + `memcmp`) compare; a **parallel dense `rule_id_stack`** carries each frame's `RuleId` + position beside the unchanged name stack, so `check_cycle_id` scans by a single integer compare, verdict-byte-identical by the id↔name bijection and cache-denser (the design's 3-tuple was refined mid-slice to this parallel stack after the mandated compile check revealed three emitted sites read the name stack's shape directly — the parallel form is additive and avoids a forbidden cold-bootstrap). **C2** — the thin memo, its failure sets, and the derivation tape were default-sized while the protocol memo was pre-sized; adaptive `(input.len()+1).min(256)` + small-const capacity hints remove the reserve/rehash. **C3** — each committed sub-derivation allocated a `Vec` pair for its event + boundary segments; inline-small `SmallVec` storage (`ThinDerivSegMemoEntry`, caps 4/2) elides the malloc pair (and its free) for the common short segment *(this era's two-segment entry was later superseded when the `-0203` carrier-core fix merged the two tape lanes into one packed 8-byte `TapeWord` stream — the memo entry is now the one-segment `ThinTapeMemoEntry`, inline cap 6 — and the `-0205` direct-index fix then replaced the memo's `FxHashMap` CONTAINER itself with a thread-recycled generation-stamped row table (`ThinMemoScratch`) over a dense entry vector: a probe is one slot load + generation compare, an insert is a push + slot store, and the entry type/taint doctrine carried over unchanged)*. All three are probe/validate/insert byte-identical — only the guard algorithm, container capacities, and segment storage change | engine (`RecursionGuard` + memo constructor + memo-entry type) + codegen emit sites (parser-agnostic; all 11 parsers regenerated; `smallvec` added as a transitive-only pgen dep) | ≈5.05 µs → **≈4.40 µs** | **−12.0%** (fat-LTO alternated **15×2000** geomean-of-best-mins, mimalloc; base = the preserved `-0115` floor probe, VALIDATED to reproduce the recorded 5046.8 ns floor within −0.9% over 15 rounds; all 8 patterns + all 15 rounds faster; falsification bar −2.0% cleared ~6×. Honestly named: −12.0% EXCEEDS the census-fit HIGH ceiling −9.5% — an over-delivery vs a conservative additive lower-bound, most plausibly a super-additive alloc/cache compound of the three components on mimalloc, flagged for a future re-profile) | **landed** ✓ |
| RGX-0078 · 5.j.4 RESULT-CARRIER SLIMMING | **`ParseNode` 72 → 48 bytes — slimming the by-value committed-result carrier itself** — a per-symbol + per-mechanism decomposition of the last big unowned profile population (203.7 ns with NO symbol above noise) named the mechanism: the carrier `{rule_name, content, span}` travels by value through an out-pointer at EVERY rule boundary — callee-frame build, sret write, caller copy, then an argument-slot/`Vec`/arena copy — with 83% of the population pure memory traffic. Three zero-machinery moves shrink it: `rule_name` and the `Quantified` kind label become THIN `&'static &'static str` refs (static promotion supplies the outer `&` at every emitted literal for free; serde's reference delegation keeps the JSON byte-identical; a u16-id+table design was refuted — same 48 B by alignment, strictly more machinery), and the span becomes a `Copy` `Span{start: u32, end: u32}` serializing exactly like the `Range` it replaced, with a new HONEST bound: inputs over 4 GiB are refused at parse entry (one branch per parse). Compile-time `const` size asserts pin 48/32/8 so the layout cannot regress. A core-type change ⇒ the artifacts regenerated via the proven cold-bootstrap recipe; an explicit wire oracle proved 44/44 base-vs-candidate typed-AST dumps byte-identical | engine core type + all live emitters + interpreter (parser-agnostic; all 11 parsers regenerated via cold bootstrap) | corpus geomean 1,018 ns → **994 ns** (pooled-paired) | **−2.36%** (the hardened interleaved corpus A/B — the first pair was invalidated by tool-pinned foreign-host-load contamination and the rerun protocol pre-registered before numbers; flips 0/2,189, MAX 372,542 ≤ 425,000, EVERY band improved 0.985–0.972 — proportional, no flat add; the THIRD consecutive fix inside its priced band; floor of record → 1,004.4 ns, the campaign's first sub-1 µs raw geomean readings) | **landed** ✓ |
| RGX-0078 · CAMPAIGN CLOSE | **The campaign is CLOSED at the honest floor (2026-07-21, sessions #186–#187).** The exhaustion record is complete: every remaining ≥14 ns mass on the 1,004.4 ns corpus-geomean floor carries a measured verdict (closed measured-refuted / refuted-by-law / un-ownable / required content / sub-noise), the last licensed road (protocol-zone value-ization) was priced **NO-GO** on a pre-registered paper gate (≈52 ns honest eliminable vs the ≈78 ns the margined bar required — short even at impossible 100% delivery), and the closing confirmation sweep of the preserved floor probe read **991.7 ns — raw sub-1 µs, independently reproduced** (verdicts identical to the floor sweep on all 2,189 corpus cells; corpus MAX 355,750 ns under the settled 425,000 ns guardrail). The margined `(geomean + 50 ns) ≤ 1 µs` form is recorded as out of designed reach. Standing after closure: the corpus-MAX ≤425,000 ns non-regression guardrail, the strict same-session corpus-geomean ratchet for any future perf-touching change, the preserved floor probe (`preserved_probes/regex_perf_probe_carrier48_8d392176`) as the one-command re-proof instrument, and the byte-identical correctness battery. This scoreboard is the campaign's permanent record | campaign adjudication (no code) | corpus geomean floor **1,004.4 ns** (≈494× from 496 µs); bench ≈1,579.7 ns (≈314×) | confirmation sweep **991.7 ns** raw sub-1 µs; flips 0/2,189 | **closed** ✓ |
| RGX-0078 · AFTER THE CLOSE | **The guardrail, read again on a larger corpus (2026-11-23, regex release `1.1.108`).** The reader of the PCRE2 oracle was corrected in November and the corpus grew from 2,189 to 2,309 patterns. Two things showed when release `1.1.108` was measured, and neither comes from that release. **One added pattern is over the bound.** It is 200 nested groups; it takes about 0.84 ms, on the July parser as on today's. The bound of 425,000 ns was settled on a corpus that did not hold this pattern, and it holds on every pattern the campaign measured. **The parser of `1.1.107` is between 4.2 % and 4.3 % slower than July's** on the same patterns, and no sweep ran in between to say which change cost it. Both are owned by leaf `RGX-0078.9`. **The instrument changed with them**: it holds the bound pattern by pattern (a pattern already over it may not get more than 10 % slower) and it refuses a geomean move above a ceiling the release declares, +1.0 % by default. Two early forms of `1.1.108` showed why a printed number is not enough: each passed every other gate, and they cost 12.8 % and 6.5 % on every pattern that holds a character class. | the guardrail's instrument (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`) | 1,103.6 ns on the 2,309-cell corpus (release `1.1.108`); 1,055.0 ns on the same cells for the July probe | +0.28 % for release `1.1.108` against its parent; 4.2 % to 4.3 % between `1.1.106` and `1.1.107`, unattributed | **open** (`RGX-0078.9`) |
| RGX-0078 · AFTER THE CLOSE | **The July parser and release `1.1.112`, compared directly (2026-12-01).** The comparison the row above owed. Three runs, each with the July parser's own two sweeps within 0.9 % of each other, on a host that other projects were using. **Release `1.1.112` is not slower than July's parser**: over the 2,309 patterns it reads 0.8 % to 1.1 % under it. The two give a different verdict on 75 patterns (71 that today's parser refuses as PCRE2 does, 4 it now accepts); on the 2,234 others they read the same, within 0.3 %. So the 4.3 % of the row above is gone: releases `1.1.111` and `1.1.112` took it back. **It is not the same parser, though.** A pattern with neither a backslash nor `(?` is 2.0 % faster than in July. The 839 patterns that hold `(?` are 2.5 % slower, in each of the three runs, and the pattern of 200 nested groups is 4 % to 6 % slower. Counted in instructions, which the host's load does not move, today's parser does 2.7 % more work than July's on the patterns without a backslash and 1.9 % more on those with one: a capture group costs about 300 instructions more, a named group about 700. Since release `1.1.111` a group records a fact for the checks PCRE2 makes on references, and a rule that records one is entered through a transaction. That is the first suspect, not an established cause. | the guardrail's instrument, read by `perf_ab/read_releases.py`; `perf_ab/instructions.py` | 1,055.6 to 1,058.1 ns for release `1.1.112`; 1,066.8 to 1,068.9 ns for the July probe, on the 2,309 cells | -0.8 % to -1.1 % on all patterns; -0.0 % to -0.3 % where the verdict is the same; +2.5 % on the patterns with `(?` | the geomean: **answered**; the groups' share: **open** (`ENGINE-UNIVERSAL-SERVICES.136`) |

**Lever RGX-0078·4.a in plain terms.** The release build was using cargo's *defaults* — link-time
optimization off, and the crate split into sixteen independently-optimized units. That fragments the
generated parser and the shared engine (which span many modules) into pieces the optimizer never
inlines across. Turning on **fat LTO** and collapsing to a **single codegen unit** lets the whole
program optimize together — a classic win on branchy, compute-heavy native code. It is the cheapest
possible lever: *zero* source or grammar change, it applies to every release binary and every grammar
(parser-agnostic), and it is reproducible on any machine (unlike the machine-specific `target-cpu` and
PGO levers that follow it). Measured decisive delta: **−6.7%** geomean at the noise floor, every one
of the eight patterns improved, proven by a drift-controlled back-to-back (both binaries built, then
measured alternately so shared CPU load cancels out). A build-profile setting cannot change program
semantics, so the correctness floor is even more robust here than for an engine change — and it was
still proven: the fat-LTO release binary returns **byte-identical** PCRE2-compile-oracle verdicts to
the unchanged reference across all 2 188 corpus cells (`1878/310/262/48`, `diff` empty — not a single
new false-accept or false-reject), and certificate-coverage stays `fully_certified` (UNKNOWN=0).

**Lever RGX-0078·4.b (`target-cpu=native`) — measured and rejected.** The obvious next build flag is
`target-cpu=native`, which lets the compiler use the host CPU's full instruction set. It is *commonly
assumed* to be a free win — so it is worth stating plainly that, measured decisively (built on top of 4.a,
compared alternately against the fat-LTO-only binary), it made the regex parse **~4% slower**, uniformly
across seven of the eight patterns. The reason is the shape of the workload: PGEN's parser is branchy,
control-flow-bound, and runs on tiny inputs — there is nothing data-parallel to vectorize, so the
native-codegen SIMD setup only bloats the code and hurts instruction-cache locality. It is a good reminder
that a build flag's reputation is no substitute for a measurement: this one was rejected, and it is also
machine-specific (a `native` binary is not portable), so it is left off entirely — downstream consumers
should not assume `target-cpu` helps their workload without measuring it.

**Lever RGX-0078·4.c (PGO) — measured modest, not landed.** The last build-flag lever is profile-guided
optimization: build an instrumented binary, run it on a training workload to record which branches are hot,
then rebuild using that profile so the compiler lays out and inlines for the real execution pattern. It is
the closest AOT analog to what a JIT does. Measured on top of fat-LTO, it came in at about **−1%** (a
conservative lower bound — the instrument and optimized builds inlined differently, so the profile only
partially applied). It is a small, real win, but it is *not landed*, for two reasons that hold regardless of
the exact number. First, its ceiling is bounded: the profile shows the dominant cost is allocation (59%),
and PGO improves code layout, not allocation volume — so it structurally cannot be a large win here. Second,
unlike a drop-in flag, PGO is a build *process* — it would require baking an instrument→train→rebuild
pipeline (and a representative, reproducible training corpus) into how the parser ships, a real complexity
cost that a low-single-digit gain does not justify when the engine levers below attack the actual bottleneck
directly.

**Lever RGX-0078·1 in plain terms.** Every failed speculation calls the semantic runtime's
*rollback*, which restored scope bookkeeping by cloning a vector and rebuilding another —
*unconditionally*. But the overwhelmingly common backtrack changes no scope at all, and the
restored state is provably already correct in that case (the bookkeeping is kept in lockstep
as scopes open and close). Guarding the restoration on "did scope state actually change?"
removes that per-backtrack work on the hot path. It is a pure engine change (no grammar, no
regeneration), it benefits every parser and the interpreter identically, and it changes no
observable output — a correctness-neutral skip. Measured decisive delta: **−18.6%** at the
noise floor across all eight patterns.

That "changes no observable output" claim is not asserted — it is *proven*, gate by gate, at
the change's pre-optimization value. The PCRE2 compile-oracle over the real corpus returns
**byte-identical** verdicts with and without the change (a decisive fix-vs-no-fix diff:
`1878/310/262/48` either way — not a single new false-accept or false-reject); the
certificate-coverage generator↔parser duality is unchanged (identical sample-parse-failure
counts with and without); the duality-hunt gate finds no new break signature; the interpreter
and generated parser stay byte-identical to each other; and the generated-AST shape contract
still holds against the running parser. Correctness is the floor here, never traded for the
latency — so a speed lever only lands once every one of those oracles is re-proven green.

**Lever RGX-0078·5.a in plain terms.** The parser keeps its semantic-annotation directives in a
table keyed by rule name, and it consults that table on *every* rule entry — "does this rule have a
pre-predicate? a post-predicate that needs the raw text? any branch directives?" — and on every
backtrack, of which the per-character alternative tournament generates a great many. Those tables were
std hash maps, which default to **SipHash**: a cryptographically strong, deliberately slow hash chosen
to resist denial-of-service attacks on hash tables exposed to untrusted keys. But these keys are the
grammar's own fixed rule names — there is no adversary — so the DoS resistance buys nothing and the
hashing cost is pure overhead (the profile put it at ~6% of parse self-time). Switching the two
per-rule-entry tables to **FxHash** (`rustc_hash`, the same fast non-cryptographic hash already used
for the packrat memo) removes it. The public constructors still take a std map and convert once at
construction, so the *generated* parser is untouched — no regeneration. And because those two tables
are only ever read by point lookup (never iterated in a way that reaches the output), swapping the
hash function cannot change what the parser produces: it is byte-identical *by construction*, and then
proven so by the same full oracle battery — PCRE2 compile-oracle `diff`-empty (`1878/310/262/48`),
certificate-coverage `fully_certified`, interpreter↔parser equivalence, the semantic suite, the
duality-hunt gate, and the AST-shape contract all green at their pre-optimization values. Measured
decisive delta: **−5.4%** geomean of the noise-floor minimums (drift-controlled, both binaries built
and measured alternately), every one of the eight patterns faster in every round.

**Lever RGX-0078·5.c (first-set predictive dispatch) — the deepest lever, and the biggest single
win.** The bulk of regex parse time is one rule: `atom`, a ~24-way branch tournament tried at every
input character. Under longest-match semantics the engine evaluates *every* alternative and keeps the
longest — so at a plain `a` it still sets up, tries, and rolls back the `.`-branch, the `[`-branch,
the `(`-branches, the `\`-branch, and twenty more, each paying a try + delta-extract + a rollback
label `format!` + the per-attempt allocation. That is the profiled 59%-malloc / 6%-string cost seen
twice: *"evaluate every branch, then discard most."* The fix is classic predictive parsing (LL(1)
director sets, re2c/flex first-char dispatch): compute, at codegen time, a sound **over-approximation
of the first bytes** that can begin each branch, and emit a one-byte guard — if the next input byte is
not in a non-nullable branch's first-set, skip that branch's whole body. At `a`, twenty-three of the
twenty-four `atom` branches are pruned; only the branches that could actually match are tried.

It is a **prune, never a commit**: a skipped branch is one that would have failed at character 1, so
it contributes nothing to the tournament — the longest-match winner is *identical*. Soundness rests
entirely on the first-set being a superset (when uncertain — a regex token, an unresolved reference, a
nullable branch, a `.`/lookahead/anchor — the branch is *always* tried, never pruned). It is
parser-agnostic (a codegen primitive, gated only on the grammar's declared `@whitespace_sensitive`
policy so the raw next-byte peek is sound, and restricted to a rule's top-level tournament so pruning
is `furthest_position`-neutral), so every whitespace-sensitive grammar inherits it. Measured decisive
delta: **−75%** geomean (≈303 µs → 76 µs, a ~4× speedup), stable across three alternated rounds, with
the parse output proven **byte-identical** — the interpreter↔generated differential-equivalence gate
(verdict + AST + `furthest_position`, every grammar, seeds 0/7/42), the 27-combinator suite (including
the `a|ab` longest-match discrimination), the 36-construct semantic suite, certificate coverage
(`UNKNOWN=0`, unchanged), and the byte-identical regen of all nine non-regex parsers all green at their
pre-optimization values. This is the sound *first mile* of a fuller lockstep-simulation road
(Thompson-NFA / RE2 / GLL — advance all live branches together, no backtracking, no per-branch
allocation); it ships the big regex win now while that engine work is scoped.

### What is left, and the honest gap

After the −75% first-set lever landed, the profile was *re-taken* — because pruning 23-of-24
branches per character changes the shape, and a stale profile would steer the next lever wrong.
The re-profile is decisive: **allocation is still the dominant cost.** malloc holds at **~56%**
(barely moved from 59% — the win removed losing-branch work *proportionally*), and together with
the parse-structure *clone* (~7%) and *drop* (~8%) it is roughly **70% of self-time spent building,
cloning and freeing parse structures** (`ParseNode`, `ParseContent`, the JSON value, the small
maps). The per-character matching work of the *surviving* branches is only ~14%; the string
formatting that was 6% has collapsed to ~2% (its losing-branch `format!`s are no longer evaluated,
exactly as predicted). The measurement points straight at the planned destination — so the ranked
work ahead is:

1. **The lockstep-simulation automaton — the agreed next direction, and where parity is reached.**
   Advance all live branches together, dead ones drop in place, the survivor moves the cursor
   forward: no backtracking, and the winner's AST built *once* and shared — so the ~70%
   allocate/clone/free is *eliminated at the root*, not merely pooled. This is exactly how the
   hand-tuned C engines this campaign races (re2c, Hyperscan) work, which is why it is the road whose
   ceiling reaches PCRE2 parity. It is built by composing three pieces the engine *already holds*:
   the packrat memo as a shared parse forest (build-once, share by the `(rule, start, end)` key), a
   copy-on-write overlay for the semantic store (per-branch deltas, not per-branch clones), and a
   single arena freed en masse. The tractable-now first step is the **lexical DFA** for the regular
   sub-language (the `atom` choice, keyword sets, any terminal choice), which captures the bulk of
   the regex win; the fully general recursive form (a GLL graph-structured stack) follows as a
   research-grade engine effort. Each step starts with a design spike and lands only once the
   `parse_harness_*` differential proves it byte-identical.
2. **Nested-tournament first-set pruning.** Extends the landed top-level prune (lever 5.c) into
   *nested* alternations. Deferred deliberately: it attacks only the ~14% matching bucket, and needs
   the `furthest_position` bookkeeping worked out first — a smaller, later increment than the
   lockstep road.
3. **The per-rule annotation-table lookups (remaining half).** The faster-hasher half is landed
   (lever 5.a, FxHash instead of SipHash); *generating the lookup away entirely* for annotation-free
   rules is still open as a codegen change — small (a few percent), a cheap parallel slice.

The standalone "arena / bump allocation" idea from the technique menu is **not** a separate lever
here: on its own it would only make each allocation cheaper while leaving the backtracking and the
build-then-clone pattern in place — a bounded win. It is instead one of the three composing pieces of
the lockstep road above, which is why the allocation is *eliminated* rather than pooled.

### An elegant tool that didn't pay off yet — and why (lever 5.d.2, the *substitutes* lesson)

Lever **5.d.2 (lazy winner-only materialization)** is worth recording *because* it was reverted — it
is a clean example of a discipline this campaign keeps. The idea is elegant: in a branch tournament,
the naive code builds each successful branch's return value (a JSON fold + a clone) and then throws
all but the winner's away — *"fold twenty-four, keep one."* But the winner is chosen from cheap
metadata alone (how far it matched, its priority), never from the built value — so you can **decide
the winner first and build only the survivor's value**, once. It is the *parallel-not-sequential*
principle in miniature: explore the candidates in lockstep, defer each one's expensive work, and
materialize once for the one that wins. It was implemented, and proven **100% byte-identical** (the
interpreter-vs-generated differential across all eleven grammars, the 27 structural combinators
including the `a|ab` longest-match tie-break, the 36 semantic constructs, and a PCRE2 per-case diff
that came back *empty* over 2 188 corpus cells).

And it made **no measurable difference** — a decisive seven-round, drift-controlled measurement put
it at ~75.5 µs against the ~75.9 µs baseline: heavy overlap, no separation. The reason is the useful
lesson: **first-set dispatch (lever 5.c) and lazy materialization are two different solutions to the
*same* observable problem — the cost of the losing branches — so they are *substitutes*, not
complements.** First-set removes a losing branch *before* it is ever tried; lazy removes its build
work *after* it is tried. Since the −75% first-set lever already deletes those branches up front,
lazy materialization arrives to find almost nothing left to defer. The durable rule: *before landing
a speed lever, ask whether an already-landed lever attacks the same cost — and measure the marginal
gain against the current baseline, not the original one.* The decisive before-vs-after measurement is
exactly what caught a lever that "obviously should help" delivering nothing.

The tool is **kept, not thrown away.** Its worked design and the full lesson live in the decision
record *lazy winner-only materialization* and the `RGX-0078.5.d.2` task leaf, and the tool is in fact
*structurally required* by the lockstep DFA advance above (item 1) — a lockstep automaton **cannot**
build per-branch values as it advances all branches together, so it *must* materialize the winner
only. Lazy materialization returns there, where it composes with the DFA advance into a real win
rather than standing alone as a substitute for a lever already landed.

### The same discipline, applied one step earlier (lever 5.d.3, the memo-clone premise)

The very next queued lever — **5.d.3 (memo subtree sharing)** — was to replace the packrat memo's
deep clone (it copies a rule's whole parse subtree both when it caches a result and when it replays
one) with a cheap shared handle, on the theory that *those* clones were the "~70% allocate/clone/free"
the re-profile saw. That theory was an **inference**, and the lesson from 5.d.2 is precisely *don't
infer — measure the marginal gain against the current baseline first.* So before building the change
(which is genuinely invasive — it entangles a shared-ownership handle with the parser's input
lifetime), the memo-clone cost was profiled *specifically*.

It does not hold up. A memo-footprint report shows the cache is **tiny and flat** — the busiest
pattern caches under four hundred subtree-nodes across the whole parse, averaging under two nodes per
entry, and most of those are string-slice leaves whose "clone" is a pointer copy that allocates
nothing. And the sampled self-time puts the two clone operations the lever targets at **1.27% of the
total** — the same speed-neutral territory 5.d.2 turned out to occupy. The biggest *clone* in the
profile is not the memo at all; it is the winner's JSON return value (a `serde_json` object, which is
a small map, cloned and dropped) — which this lever does not touch. The real ~55% is broad
*construction* allocation spread across every parse structure, and the only thing that removes it is
the arena-plus-lockstep advance (item 1 above), not sharing the memo's node.

So 5.d.3, like 5.d.2, is a **composing piece of the lockstep road, not a standalone win** — and this
time the discipline caught it *before* a day of invasive lifetime surgery rather than after. The
profile did surface two genuinely separable levers to weigh, though: the arena/lockstep advance
itself (the only lever that moves the 55%), and a smaller, byte-identical one outside that road —
**precompiling the predicate expression.** A semantic predicate like `a == b || c != d` is today
re-parsed from its source string on *every* evaluation (split on `||`, then `&&`, then each
comparison operator, recursively); parsing it once into a small tree and evaluating that tree instead
would reclaim the ~3% the string-splitting costs, with the same result byte-for-byte. Which of these
comes next was a sequencing decision for the director, since it touches the agreed lockstep plan — and
the call was to **advance to the lockstep road itself**, the only lever that moves the dominant ~55%,
folding the memo-sharing and the lazy-materialization tool in as the pieces they turned out to be.

The design of that lockstep advance then cleared its first and hardest correctness hurdle. The worry
with advancing all branches together and dropping the dead ones in place is that the parser's
"furthest position" — the deepest byte any branch reached, which is what turns a parse failure into a
precise error locus rather than a shrug — might come out different from the honest serial version that
tries every branch to its end. It does not: that value is written in exactly one place in the whole
generated parser (the moment a rule is entered), it only ever moves forward, and it is never rewound.
So a terminal branch can only ever push it to the choice's own start, which is already recorded, and a
grouped branch hands off to ordinary recursion the instant its opening marker is recognized — which
records the same positions it always did. The lockstep advance is therefore *furthest-neutral by
construction*, for the same reason the earlier first-set prune was, and the byte-identical differential
gate checks that position explicitly as a backstop.

The second and last design question was then worked out too: how a build-once-and-share arena coexists
with the borrow the parse tree already holds on the input. The key observation is that the borrowed
parse tree never leaves the parser — every public entry point returns *owned* output (a JSON value, or
its serialized string), produced by walking the tree once at the boundary — so an arena is a purely
*internal* detail that no consumer can observe. That frees the design to pick the cheapest shape rather
than the one that appeases the public API. Three were weighed: reference-counted shared handles (cheap
to share, but still one heap allocation per node — so it does not touch the dominant *construction*
cost); a bump arena of self-referential borrows (moves the cost, but at the price of a second lifetime
threaded through the internals); and a single growable vector of nodes addressed by small integer
indices (moves the same cost with *no* second lifetime and no new dependency, paying instead a
mechanical "pass the node vector to the tree-walkers" refactor). The third is the recommended shape: it
allocates all nodes in one contiguous, cache-friendly block freed en masse, lets the memo share a
subtree by handing back an index instead of deep-copying it, and keeps the single input lifetime the
tree already has.

One more measurement gated the invasive surgery before it began — the same discipline that caught the
two earlier levers. The concern: that "construction malloc" bucket is *all* parse-structure
allocation, and it includes the return-annotation's serde_json output — which an arena over *parse
nodes* does not touch (the parser builds JSON objects during the parse, at a couple of dozen sites,
and those live in the standard allocator regardless). So before a change that threads a node-index
through more than a dozen files, the allocation was profiled *by caller* to split the arena-movable
part from the irreducible part. The result is decisive: of all the allocation time, **~44% is parse-node
and vector construction (arena-movable), ~26% is serde_json output, ~20% is the semantic-runtime
backtrack path, and the rest is hashing and formatting.** Since allocation is ~55% of the total, the
arena's real target is about **a quarter of the whole parse** — comfortably the biggest single lever
left, so the surgery is justified. It also draws the map for *after* the arena: the serde_json output
(a quarter of allocation) and the semantic-runtime path (a fifth) are the next two levers, because the
arena, by design, leaves them untouched. The arena will not reach PCRE2 parity by itself — but it is
the biggest single lever left, and now a measured one. It landed as a **standalone** step (the
reference-arena migration recorded below), decoupled from the lockstep advance it was designed to
compose with — that advance is the step that follows.

A final pre-code scoping pass then settled the ownership shape — and, along the way, corrected the
first instinct. The tempting shape is an *index* arena (a single vector of nodes, children referenced
by small integers): it needs no second lifetime and no dependency, which is exactly why large,
long-lived syntax-tree codebases (rust-analyzer among them) favour it. But scoping surfaced a decider
that outranks that convenience. The parser's *authoritative* typed-AST — the exact bytes every
equivalence check compares — is produced by serialising the node tree **directly** through the
standard derive. An index arena would make that derive emit bare *integers* where the subtree used to
be (the serialiser has no way to reach the arena and resolve them), which would force the team to
re-implement the serialiser — the very oracle correctness is judged against — **by hand**, byte for
byte. That is the single most dangerous kind of change to attempt against a strict byte-identity floor.
A *reference* arena avoids it entirely: a borrowed child serialises identically to an owned one, so the
derive keeps producing the same bytes for free, and the most correctness-sensitive generated code (the
return-annotation transform, which moves child nodes between accumulators and builds fresh wrappers
mid-transform) barely changes because a borrowed child is still directly usable. Its price is a second
lifetime threaded through the internals — but that is *mechanical, compiler-checked* churn (a slip is a
build error, never a silent output difference) and it stays purely internal, since every public entry
point already returns owned output. The last constraint — the tree's leaves carry heap-owned values
(transformed strings, typed JSON), so the arena **must** run their destructors when it is freed — rules
out the naïve bump allocator (which never runs destructors and would leak on every parse) in favour of
a destructor-running reference arena. That is the shape chosen: a small, standard reference arena that
frees its whole block (and runs every leaf's destructor) at the boundary, lets the memo share a subtree
by handing back a cheap borrowed handle, and keeps the derived serialiser byte-identical by
construction. The whole change is proved byte-identical by the cheap differential gates *before* any
expensive optimized build, so a slip is caught early and cheaply.

### The arena landed — −21.9%, byte-identical

The reference arena is **in**. Every child `ParseNode` is now allocated in a per-parse
destructor-running arena and held as a borrowed `&'input` reference (`Sequence`, `Alternative`,
`Quantified` all carry references, not owned boxes/vectors); the arena is threaded through the
generated parser's constructor and freed in one shot at the parse boundary. The single feared risk —
a *viral second lifetime* — did not materialize: reborrowing collapses the arena's lifetime onto the
input's, so the tree keeps the **single** `'input` lifetime it always had. And the decisive design
bet paid off exactly as scoped: because a borrowed child serialises identically to an owned one, the
`#[derive(Serialize)]` that produces the authoritative typed-AST kept emitting the same bytes **for
free** — no hand-written serialiser, no oracle to re-prove by hand.

The measurement is decisive and drift-controlled — both binaries built at release fat-LTO with
distinct hashes, measured alternately five rounds of 2 000 parses so shared CPU load cancels out. The
arena parses the 8-pattern corpus at a **58.6 µs** geomean against the owned baseline's **75.0 µs** —
a **−21.9%** win, arena faster in *every* round (per-round ratios `0.79 / 0.78 / 0.78 / 0.78 / 0.78`,
clean separation with no overlap). That makes it the single biggest lever since first-set dispatch,
and it validates the by-caller profile above: moving just the parse-node construction allocation off
the general allocator reclaimed almost exactly the share the profile predicted.

Correctness held to the byte: the full ⛔ hard-constraint battery is green — the interpreter-vs-generated
equivalence gate byte-identical across every grammar and seed, combinator and semantic differential
gates `2/0`, the regex certificate `fully_certified` with `UNKNOWN=0` and an identical spurious-failure
profile, the PCRE2 compile-oracle verdicts unchanged, and the AST-shape contract `18/0`. The arena is a
*parser-agnostic* codegen-plus-engine primitive, so SystemVerilog, VHDL, JSON and every other grammar
inherit the same allocation win from the same change — the founding doctrine, once more: tune the
compiler, and every language it compiles gets faster.

### After the arena: the re-profile that found the construction floor

The discipline after every landed lever is the same: **re-profile on the new baseline before
choosing the next one** — each big win reshapes the cost landscape, and yesterday's "too small to
matter" can become today's dominant bucket. The post-arena re-profile confirmed the arena did
exactly what the by-caller profile predicted (allocation fell from ~55% of self-time to **under
18%**) — and then surfaced something genuinely new.

The single largest coherent cost is now **parser construction**: ~12% of the whole timed parse is
spent *before the first input byte is examined*, rebuilding tables that never change. The generated
constructor assembles the grammar's compiled annotation tables — scope directives, fact emissions,
predicate specs — into hash maps, allocating nearly a hundred small strings, hashing every key
*twice* (once into the standard library's map, then again while converting to the faster map the
engine actually uses), and then drops the whole structure at the end of the parse. All of it is
**grammar-constant**: every parse of every input builds and destroys the identical tables. At the
496 µs baseline this was ~0.7% and correctly dismissed; after an 8.5× speedup, the same fixed cost
is the top item on the board — a textbook illustration of why the re-profile step is not optional.

The indicated lever — agreed with the director as the next slice, ahead of the research-grade
lockstep/GLL rung — was a **construction cache**: build the compiled annotation tables *once per
process* and hand every parser instance a cheap shared handle. Same values, same lookups,
byte-identical by construction; just built once instead of on every parse. It landed the same
day: **−3.8%** (58.6 µs → 56.8 µs), faster in every measured round, with the full byte-identity
battery green — the differential-equivalence gate is a particularly pointed oracle here, since the
interpreter side still builds its tables fresh per parse while the generated side shares one, and
the outputs must (and do) match to the byte. The honest note: the win is smaller than the profile
bucket, because the constructor also does genuinely per-parse work (memo pre-sizing, runtime-state
init) that the cache correctly leaves alone. The remaining map: the distributed rule-call
machinery (~12%, the lockstep/GLL target), the semantic-runtime residue (~8%), and the
return-annotation JSON output (~6%).

### The measured distance — and why the next lever is architectural, not another bucket

With the profile now flat (no bucket above ~12%), the campaign measured, for the first time, the
actual distance to its destination. On the same machine and the same eight patterns, PCRE2 10.47
compiles each pattern in **0.34–0.86 µs** (`pcre2test -t`); PGEN parses them in 11.8–150.8 µs.
Geometric-mean ratio: **≈99×**, against the campaign's closure bound of **<5×**. Five landed levers
have already closed 8.76× (496 µs → 56.8 µs); reaching the bound needs roughly **20× more** — and
every named bucket left on the board sums to ~32%, worth at most ~1.5× even if it all vanished.
Bucket-shaving is over as a road to the destination.

Where the 20× actually lives is visible with one small tool run: parsing the four-character
pattern `test` makes **45 rule entries** (the `piece → atom → literal → literal_char → letter`
cascade plus the per-character quantifier/escape probes — about eleven entries per input
character), at ≈262 ns per entry. PCRE2 compiles the *entire pattern* in roughly the cost of
*one* PGEN rule entry. The dominant cost is the **rule-cascade-per-character execution model**
itself, and it is addressable only by executing *fewer rule entries*, not cheaper buckets:
either don't parse at all (a persistent pattern→AST **parse cache** — real regex workloads
recompile the same patterns constantly, so amortized cost collapses), or make the generator emit
*fused* code for the cascades and token-shaped sublanguages (collapse eleven entries per
character toward one or two — the direct-coded-scanner form that re2c and Ragel emit).

This measurement is also what retired the long-queued **GLL rung** (the scoreboard's `5.e`).
GLL generalizes recursive descent to arbitrary context-free grammars with a graph-structured
stack and a shared parse forest — machinery whose value is taming *nondeterminism*. But after
first-set dispatch and packrat memoization, this engine's measured backtracking residue is
~2.2%, and the parsing literature's own comparison is unambiguous: adaptive top-down prediction
(ANTLR's ALL(\*)) outperforms GLL and GLR *by orders of magnitude* on real, near-deterministic
grammars. Adopting GLL here would add descriptor and stack bookkeeping to every one of those
~262 ns rule entries in exchange for removing almost nothing — a predicted net *slowdown*,
adjudicated and refuted by a design spike for the cost of a document instead of a rewrite. That
is the land-iff-faster discipline working exactly as intended: the same gate that reverted a
byte-identical-but-neutral optimization also refuses a plausible-sounding research rewrite that
the numbers do not support.

### The gap is generator maturity, not "generated vs hand-tuned"

It is tempting to frame this as "a *generated* parser can never catch *hand-tuned* C." That
framing is wrong, and it is worth being precise about why, because it sets the ceiling for the
whole campaign.

**Code generation is a *superset* of hand-writing, not a weaker cousin.** Anything a
performance-obsessed engineer would write, a generator can emit — there is no expressiveness
barrier. And it can go *further*: no human will hand-specialize hundreds of parse rules into
individually inlined, unrolled, allocation-free functions and then *maintain* them — a
generator emits exactly that, uniformly, without tiring. This is not theory. The fastest
scanners and parsers in the wild are *generated* — Ragel, re2c, flex, protobuf/Cap'n Proto
codegen — and they routinely match or beat hand-written equivalents. **Generated is not slow;
generated-but-naive is slow.**

So the real gap is not "generated vs hand-tuned." It is **"the generator currently emits a
naive pattern vs the fast pattern it could emit."** Today codegen emits generic
recursive-descent packrat with per-backtrack allocation and try-every-alternative tournaments.
Teach the generator to emit the *fast* pattern — arena allocation, first-set dispatch,
specialized per-rule code, no per-speculation overhead — and the **output is the same native
code a hand-tuner would write**. That is a *maturity* gap, and maturity gaps close.

**A correction worth stating plainly: we are not racing a JIT.** PCRE2's JIT is its *matching*
engine. What this campaign races is PCRE2's **compile** step (RGX's compile time = our parse
time), and PCRE2's compiler is *just hand-written C* — no JIT on the other side of the parse-time
race. The only thing genuinely reserved for hand-code-plus-JIT is *runtime, data-dependent*
specialization to a specific pattern, and that is a *matching* concern — irrelevant to a
one-shot parse. So for the goal that actually matters here, **there is no intrinsic barrier.**

This reframes the campaign and — not by accident — aligns it with PGEN's founding doctrine:
**every speed lever should land as a codegen or shared-engine-primitive capability** (teach the
generator to emit the fast pattern), so every win is *parser-agnostic* — SystemVerilog, VHDL,
JSON and the RTL front-ends all get faster from the same change. That is strictly better than
hand-tuning one parser: we tune the *compiler*, and every language it compiles inherits the win.

Honest about effort, not about ceilings: reaching hand-tuned quality is real work — arena
allocation, predictive dispatch and per-rule specialization are non-trivial codegen changes,
landed one measured step at a time. But the ceiling is *hand-tuned-C parse speed*, not "5× is
the best a generator can do." The scoreboard exists so the distance to that ceiling is always
visible, and so every step toward it is a *measured* step, not a hopeful one.

### The optimizing-compiler rung: where the 236 ns per rule entry actually goes

After the derived-scanner rung's speed claim was refuted by its own step-0 measurement (the
fusibility census showed the killable share of rule entries caps the win at ~1.5–1.8× — far from
the estimated 3–5×), the campaign's road converged on its real destination: PGEN today has a
full-strength *spec* half (the EBNF and annotations — the sole source of truth) and a
full-strength *proof* half (byte-identity oracles, certificate seeds, the interpreter as
reference), but its *compiler* half is a **transliterator** — it maps every construct 1:1 onto
maximally-defensive generic machinery (every rule a guarded, memoized method; every `|` a full
tournament; every `?`/`*` a snapshot-speculation) regardless of what the grammar needs at that
site. The agreed next rung is an **optimizing middle-end** ("the planner") between the grammar's
AST and code emission — mixed-mode and capability-gated per region, deriving every speed decision
from grammar analysis so grammar authors never think about speed.

Its step 0 decomposed the measured ~236 ns per rule entry into named buckets — not by guessing,
but by building six *measurement-only* variants of the generated parser, each with exactly one
piece of machinery stripped, each proven byte-identical on the bench before its time was trusted
(none of them landed; they exist to price the machinery). The result was a genuine surprise:

**About a third of the entire parse is unconditional bookkeeping waste.** The single biggest
bucket (−14.7% when stripped) is *naming strings for a trace that is off*: every failed
speculation heap-allocates two strings ("which rule failed, for the rollback trace"), and every
*successful* tournament branch allocates a formatted cleanup label — payloads that are only ever
read when high-verbosity tracing is enabled. Next come the tournament's per-choice bookkeeping
allocations (an evaluation-order `Vec` built just to iterate `0..n`, plus a partition-group
string built even when partitioning is disabled — −6.5%), and a per-entry rule-context string
pushed for error context (−4.3%). Stripping those plus the observability counters (−3.4%) and
the recursion guard (−3.8%) all at once measures **−31.7%** — more than the five individually,
because relieving allocator pressure compounds. The remaining two-thirds decompose into memo
machinery (~17–22%: four hash probes per entry plus per-success node/delta capture), the
return-annotation JSON output (~5–6%), annotation-table probes (~4–6%), parse-time re-parsing of
constraint expressions (~2–4% — the annotation *table* is cached since lever 5.g, but expression
*payloads* are still interpreted from source text on every evaluation), node construction, and
finally the structural parse work itself.

That measurement fixes the planner's build order. A new pass zero — **lazy, allocation-free
protocol hygiene** — comes before all the analysis-driven passes: build the trace-naming payloads
*only when trace consumes them*, iterate branch orders without materializing them. It needs no
grammar analysis at all, preserves every observability feature, applies to every parser, and its
measured ceiling is ≈−25% of the whole parse.

**Pass zero has now landed (scoreboard lever 5.i.2): measured −25.8%, ≈56.7 µs → ≈42.0 µs —
the census's prediction confirmed almost exactly.** The rollback-owner labels now travel as a
cheap copyable value (a couple of pointers and integers) that is turned into text only inside the
trace-enabled branch; the tournament iterates its rotated branch order arithmetically instead of
building a `Vec` per choice execution (and computes the partition-group string only when
partitioning is actually enabled); and the rule-context stack borrows the rule-name literals the
generated parser already carries (`Cow<'static, str>`) instead of copying them on every entry.
Nothing observable changed: the typed ASTs are byte-identical, and with tracing *enabled* the
rollback/backtrack trace lines are byte-for-byte the same as before (proven by diffing 923
normalized trace-payload lines across the old and new builds) — the strings are simply no longer
built for the overwhelmingly common case where nobody reads them. Every parser inherits the win.

**Predictive dispatch — the first analysis-gated pass — has now landed too (scoreboard lever
5.i.3): measured −5.3%, ≈42.0 µs → ≈39.7 µs.** Its step 0 extended the census with a
*degeneracy* classification: for every rule-top-level choice site, can the compiler PROVE the
longest-match tournament degenerate — every branch's admissible first bytes decided by the same
sound FIRST-set analysis the prune guards trust, the byte sets pairwise *disjoint* (so at most
one branch can begin a match at any next byte), terminals whitespace-sensitive (so peeking the
raw byte is sound), and no branch predicates or branch-start effects (which would need the
tournament's rollback-and-continue machinery)? Where the proof holds — 41 of regex's 112
top-level sites, the single-character alternation leaves like `letter`'s 52-way tournament — the
generated rule is now a single `match` on the next input byte that jumps straight to the only
branch that could match. The tournament *protocol* vanishes at those sites: no per-branch
guard-scan loop, no tournament checkpoint, no delta-extract/rollback/replay round-trip for a
winner that provably has no competitors (the candidate still runs under the speculation wrapper,
so a failed parse restores state exactly as before). An honest modeling note the census forced:
a first-byte switch skips exactly the branches the landed prune guards already skip, so this
pass kills *protocol*, not rule entries — the census measured the exposure (12.8% of bench
entries, 36.9% of all tournament loop iterations) and predicted −3–7% before a line of emission
code was written; the measurement landed at −5.3%, with the typed ASTs, rule-entry counters, and
certification pins all byte-identical, and every non-regex parser regenerating byte-identically
(regex is today's only terminal-whitespace-sensitive grammar; the gate is a declared capability,
never a grammar name).

Next in the fixed order: cascade inlining, then selective machinery (emit memo/guard/snapshot
wrappers only where analysis says they can matter), and compile-time value folding (pre-compile
constraint expressions, fold `$text`-class shapes). Each lands under the same hard constraint as
every lever before it: measurably faster *and* byte-identical under the full oracle battery, or
it does not land.

**Cascade/wrapper inlining's step 0 — the inline census — has now been measured.** The census
gained a per-rule *inline-eligibility* verdict: a rule's call frame is provably collapsible into
its call sites when the rule sits on no reference cycle (so its recursion guard can never fire),
carries no semantic directive in any phase (so its frame's transactional role is trace-naming
only), is not the entry rule, and is not dialect-gated. On regex, **204 of 274 rules qualify,
and 70% of all bench rule entries (1 672 of 2 389) are entries into such collapsible wrapper
frames** — each paying the full guard/context/annotation-probe/memo-dispatch/call protocol to do
essentially nothing. The blockers on the other 70 rules are named per rule (38 sit on the
recursive grammar spine; the rest carry real directives, dialect gates, or transforms). The
outcome dump also gained a per-rule *memo-hit* counter (recorded only under the coverage opt-in,
so ordinary parsing pays nothing): 568 of the bench's entries are answered from the packrat
cache, 399 of them on eligible rules — the honest price tag for the variant of inlining that
also drops the memo at inlined frames, since each such hit would become a body re-execution.
(Direct counting also corrected an earlier derived figure: the cost census's "613 memo hits" was
an upper bound that silently included 45 recursion-machinery cycle-break entries on the two
group-bearing patterns; the true hit count is 568, reconciled per-pattern against the memo-stats
occupancy.) The recorded falsifiable ceilings, priced from the measured cost buckets before any
emission code: ≈−9–11% for the counter-preserving frame collapse, a further ≈−10–18% if the memo
is elided at inlined frames — and unlike predictive dispatch, this surface is *cross-grammar*
(SystemVerilog: 844 of 1 466 rules eligible; VHDL 186/216; every family has one), so a landed
emission is a platform-wide primitive. The emission itself is the next slice; the ceiling dies
or survives by measurement, like every number on the scoreboard.

**The memo-preserving emission (P1a) has now landed (scoreboard lever 5.i.4): measured ≈−4–7%
across three alternated benchmark sessions, ≈39.7 µs → ≈36 µs.** At a call site of a *decided*
rule, the generated code no longer calls the rule's method: the rule's body is emitted inline
under a new `inlined_frame_call` engine helper that performs, verbatim, exactly the per-frame
work that must survive — the rule-entry counter, the transactional coverage push, the
furthest-position update, the memoized dispatch (the packrat memo is fully preserved in this
increment), and the method-identical exit trace lines. Because the helper exists once per
generated parser and the inlined body is produced by the *same* body generator the rule method
uses, the collapse is identical-by-construction — and the identity was then verified by
measurement, not asserted: per-pattern outcome dumps (raw, committed, and memo-hit counts),
all eight typed-AST dumps, and the certification pins at three seeds are byte-identical between
the baseline and the inlined parser. What each collapsed frame stops paying: the recursion-guard
push/pop (the census only admits rules that can never re-enter themselves), the rule-context
push/pop and the `--trace-rules` scope probe (both proven to feed trace output only), the two
needs-raw annotation-table probes (statically folded to a constant for every directive-free
rule — a fold that legally rides along in every rule *method* too), and the call frame itself.
Two honest structural notes, recorded as documented deltas: inside an inlined frame, a rollback
trace label and the recursion-guard error stack name the nearest *enclosing* method frame (the
wrapper no longer appears — trace-payload only), and `--trace-rules <wrapper>` no longer
activates scoped tracing at inlined sites of that wrapper. Code size is governed by a measured
budget shared with the census's `INLINE-DECISIONS` report (capped-transitive body weight ≤ 12
gen-AST nodes and weight × reference-sites ≤ 192): 128 of regex's 204 eligible rules land under
it (the emitted source grows ×1.86), the 76 over-budget rules are logged by name, and the budget
itself was chosen by measurement — a tighter variant (105 rules, ×1.28) was built, benchmarked
head-to-head in the same alternated session, and *lost* (−3.8% vs −6.7%), so the wider budget
stayed. The memo-eliding variant (P1b), whose counters change truthfully where the 399 cached
hits would re-execute, was landed as its own separately-priced increment — next paragraph.

**The memo-eliding increment (P1b) has now landed too: measured ≈−7–12% across five alternated
rounds, ≈36 µs → ≈32 µs — cumulatively 496 µs → ≈32 µs, ≈15.5× since the campaign opened.**
First the price was re-measured at the *landed* budget rather than the eligibility ceiling: the
census exposure join gained the budget-decided subset (`INLINE-EXPOSURE-DECIDED`), which showed
the emission plan covers 1 179 of the bench's 2 389 rule entries (49.4%) and that 324 of the 568
packrat-cache hits sit on inlined frames — the honest lost-hit population, recorded with a
falsifiable ≈−6–18% ceiling *before* any emission code. The change itself is one hunk in the
emitted helper: the inlined frame runs the rule body directly instead of through the memoized
dispatch, shedding the three-way cache probe on every inlined entry and the success-path insert
(a node clone plus semantic-delta and coverage extraction) on every inlined success. Dropping a
cache can never change a correct parse — a cache miss re-executes, and re-execution is the
definition of the right answer — and the identity was verified by
measurement anyway: all eight typed-AST dumps and the certification pins at three seeds are
byte-identical, and the per-rule *committed* counts are unchanged on every pattern (the coverage
system already counted replayed children under P1a, so live re-execution produces the identical
committed record). What changes, truthfully: raw entry counters grow where former hits now
re-execute (+114 on the bench, concentrated under the hit-heavy character-class leaves), the
cache-hit counter at inlined frames drops to zero by construction, and re-executed bodies now
probe their children's still-memoized methods. The measured result — every round faster, every
pattern faster at best-mins — confirmed the census's leaf-dominated hit population re-executes
cheaper than the replay clone it replaced. A post-landing re-run of the degeneracy census also
answered the standing question of whether collapsing wrappers would open new predictive-dispatch
surface: it does not (the 41 qualified sites and their committed exposure are unchanged).

One incidental find from the same session is worth recording for transparency: the census's
byte-identity oracle caught a *regeneration-path* divergence — parsers regenerated through a
bootstrap-mode shortcut had silently degraded annotation `null` literals to the *string*
`"null"` (the bootstrap annotation parser predates the `null` literal). The affected parsers
were regenerated through the canonical path, the equivalence gate — whose interpreter side always
uses the canonical annotation pipeline — is exactly the tripwire for this class, and a loud-refusal
fix for the bootstrap parser is queued. The incident is a small, useful proof of why every
measurement here insists on the byte-identity check first.

### The re-profile that killed a pass before it was written

With P0, P2, and both P1 increments landed, the planner's next pass on paper was **P3 —
selective machinery at method frames**: stop paying the recursion guard at rules that provably
cannot re-enter themselves, and stop paying the packrat cache at rules where a census shows the
cache no longer earns its keep. A census over the existing instruments had priced those two
increments at roughly −2% and −4–8% — but every number in that estimate was a *per-event cost
model* (nanoseconds per probe, per insert, per guard push) carried forward from microbenchmarks
taken when the benchmark was almost twice as slow. So before any code, the discipline that opened
the campaign was repeated: profile the real binary and let the wall clock adjudicate.

The setup made drift impossible to hide: the freshly rebuilt release probe reproduced
**byte-identical** (same SHA-256) to the binary that had measured the P1b landing, and its sanity
rounds reproduced the pinned ≈32 µs geomean. Two 30-second sampling windows — the benchmark runs
its eight patterns sequentially, so a single window cannot see them all — covered the full corpus
between them, agreed on every headline bucket, and put 99.5% of samples inside the timed parse.

The profile refuted both paper increments outright. The *entire* memoization machinery — every
cache probe, every insert, the hit-replay path, and all its allocation traffic, on every rule
including the recursive spine — now costs 2.8–3.2% of the parse. The recursion guard costs
0.4–0.5%. The addressable slices of those numbers sit well below the benchmark's own ±1–3% round
noise, so both increments were closed *refuted by measurement*, with no emission built and
nothing to revert. This is the planner's scout protocol doing precisely what it exists to do: a
pass priced on a stale cost model dies at the profile, not after a week of emission work.

What the profile found instead is where the next real levers live. Half of all samples are still
allocator traffic — but no longer parse-node traffic (the arena already moved that): it is
**JSON value traffic**. Building, cloning, and dropping the `serde_json::Value` trees that
return annotations shape costs ≈26–29% of the parse, and the single largest site is the output
boundary itself, which *re-clones* the winner's value tree rather than moving it; the
string-splitting re-parse of value-constraint expressions, priced at 2–4% by an earlier census,
is now a named 1.9% leaf symbol of its own. That is the **P4 — value folding** surface, and it
is now the dominant addressable bucket. The second find is the **C3-B tournament delta
protocol** at ≈8–10%: every multi-branch choice that succeeds pays a store-delta
extract → rollback → re-apply round-trip so branches compete from identical semantic state — paid
even when the store is untouched, which on this benchmark is six of the eight patterns (the
protocol's rollback routine is the profile's single hottest named symbol). That is a real
*selective-machinery* target — the P3 idea, aimed at the piece of machinery the profile says
actually costs something — and it can be gated two ways, both to be priced before any emission:
statically (elide the protocol where analysis proves the subtree cannot touch the store) or
dynamically (an O(1) "store unchanged since checkpoint" fast path, the same write-epoch idea the
memo already uses for its soundness validation). The scoreboard's next rows are those two
pricings — each of which will land, or die, by measurement, like everything else in this
chapter.

The first pricing is already in: a four-counter classification added to the store's own
operation counters (recorded inside the rollback routine from values it already computes, and
reported through the same outcome-dump JSON the earlier censuses used) measured, on the
benchmark, that **98.8% of all speculation rollbacks and 93.6% of all tournament delta
extractions happen with a provably unchanged store** — every one of those extractions paid two
unconditional vector clones and a delta drop to describe *nothing* — and that every checkpoint
clones a non-empty scope chain, because the root scope is always open. The instrument's totals
reproduce the previous landing's counter pins byte-exactly, and a unit test pins the one case an
epoch check alone would miss (a deferred `phase: final` obligation deliberately does not bump
the write epoch, so the fast path must also compare the obligation count — both checks are
O(1)). The priced increment, recorded before any code: an engine-only fast path with a
falsifiable ceiling of ≈−5–8%, the checkpoint-side clone explicitly logged as the margin a later
static elision could still claim.

**The fast path has now landed (scoreboard lever 5.i.5): measured −11.2%, ≈35 µs-era → ≈31 µs —
cumulatively 496 µs → ≈31 µs, ≈16× since the campaign opened.** The change is confined to three
places in the engine's semantic-runtime module — the checkpoint records the epoch, and the two
protocol entry points check it — so every generated parser and the interpreter inherited it with
no regeneration. It measured *above* its own ceiling, and the record explains why honestly: the
pricing had counted only the tournament's delta extractions, but the packrat cache's
success-insert path extracts a delta for every memoized entry too, and that second — uncounted —
population rides the same fast path; the rest is the familiar compounding of relieved allocator
pressure. Every proof obligation was discharged before the number was trusted: the full library
suite, all eight per-pattern outcome dumps byte-identical between the fast and slow paths (with
the fast path's own state-equality assertions live in the debug build), the certification pins
at three seeds, the shape/duality/PCRE2-oracle gates, and — because the benchmark baseline was
deliberately the *pre-instrument* binary — the measurement also proved the scout's counters cost
nothing that the fast path did not pay back many times over.

### The re-profile after the harvest — and the claim that did not survive it

The discipline repeats after every landing: profile the new binary before pricing the next
pass. The fresh profile (two sampling windows over the exact binary that measured the −11.2%
landing — provenance by SHA-256 identity, so build drift is impossible rather than merely
controlled) confirmed the harvest precisely where the fast path predicted it: the
checkpoint/delta/rollback bucket fell from ≈10% to ≈4.4%, the delta-extraction routine from
≈4.5% to ≈1%, and the rollback routine lost its place as the profile's hottest named symbol.

The same pass also caught — and corrected — a defect in the *measurement method itself*. The
sampling report ends with flat summary sections after the call tree; the analysis script had
been parsing those as tree nodes, inflating its totals by half and mis-attributing about 15% of
allocation samples to the timing harness. Re-run with the call tree alone, the script reproduces
the previous profile's headline table *exactly* — so every bucket number and every steering
decision taken from it stands — but one subsidiary claim does not survive: the output-boundary
value conversion, previously described as "the largest single site" on the strength of a clone
count taken over the whole file, actually bounds at ≈4% of the parse. The correction matters
because it re-orders the value-folding pass's targets. What the clean profile names, in order:
**dropping `serde_json::Value` trees** (16–18% — the parser teardown cascading the memo's stored
values, the end-of-parse result teardown, and discarded speculation trees), **cloning value
trees during the parse** (≈11–14%, spread class-wide across the shaped-view capture closures
with no dominant site), and the **value-constraint expression re-parse** (6–8%, now the
profile's top named symbol — the cleanest single-mechanism increment, since the expressions are
grammar constants that can be compiled once). The residual store protocol prices at ≈4.4% and
is parked until value folding lands; the guard and the packrat cache remain refuted at under 1%
and ≈3%. The next scoreboard row will be the value-folding pricing scout — ceilings recorded
before code, as always.

That scout is now in, and its headline find is almost comic: the profile's top named symbol —
six to eight percent of the whole parse — turns out to be the parser *re-reading its own
documentation*. Grammar authors can attach a `@constraint:` annotation to a rule; its payload
may be a real relational expression, but every live use in the regex grammar is descriptive
prose like "produces control character". The generated rule exit cannot know that, so on every
successful parse of such a rule it feeds the constant string through the full expression
machine — two structural splits, up to six operator probes (each a fresh byte-walk and a vector
allocation), a reference probe, a number probe, and a lowercasing pass that allocates a string —
all to conclude, every time, that non-empty prose means "true". Measured: eighteen evaluations
per benchmark pass at roughly a microsecond each — a quarter of an entire `literal_simple`
parse, per evaluation, spent re-deriving a compile-time constant. The fix is the planner's
cleanest kind: the constraint string is a grammar constant, so the *generator* can run the same
classification once, at code-generation time, and simply emit nothing for a provably
constant-true check (it has no observable surface — no trace line, no store effect, an error
branch that can never fire). The pricing, recorded before any code: ≈−5–8% for that fold; the
deeper value-ownership work behind the remaining drop/clone churn (≈−9–13% for capture-clone
folding, ≈−4–6% for memo-value ownership, ≈−3% at the boundary) queues behind it, pending a
design spike. The fold is next on the scoreboard.

**The fold has now landed (scoreboard lever 5.i.6): measured −12.1%, ≈31 µs-era → ≈27.4 µs —
cumulatively 496 µs → ≈27.4 µs, over 18× since the campaign opened.** The change never touches
a grammar or the engine: the generator classifies each `@constraint` string once, under a gate
deliberately narrower than the runtime evaluator it mirrors, and simply declines to emit a
check that cannot fail. One subtlety earned its place in the gate during verification: the
runtime evaluator accepts a *bare* identifier (no `$` sigil) as a capture reference, so a
one-word "constraint" like `validated` is not documentation — it resolves against parse
content and can reject the rule; the gate therefore excludes anything shaped like an
identifier chain, and the truth-table test pins both directions. The proof obligations were
discharged the same way as every landing before it: the regenerated parser diff touched the
regex family alone, the full differential suite held the folded parser byte-identical to the
interpreter, the eight benchmark ASTs and outcome dumps reproduced bit-for-bit against the
previous landing's preserved binaries, and certification stayed pinned at all three seeds. The
per-pattern deltas read like the population census predicted: the escape-heavy patterns gained
26–31%, and the two patterns that never evaluate a constraint moved only within noise. What
remains of the value-folding surface — the drop churn and capture-clone class behind the
remaining ~30% — now waits on the next re-profile and the value-ownership design spike.

The post-landing re-profile is in, and it closes the loop cleanly: the folded mechanism
registers **zero** samples in both windows — not merely cheaper, *gone* — and what remains is
now a one-item list. Building, cloning, and dropping the JSON value trees that return
annotations shape is the only cost bucket left above five percent of the parse; the store
protocol's residue, the packrat cache, and the recursion guard all sit in low single digits,
exactly where the previous landings left them. The next step is therefore not another point
fix but a design question — who *owns* a shaped value as it crosses capture boundaries, lives
in the memo, and leaves through the output boundary — and it will be priced the way every
pass in this chapter was: a falsifiable ceiling against the fresh profile, recorded before any
code is written.

### The design spike: cutting one bucket by who-pays-when

The ownership question was answered not by choosing a clever value representation but by
re-cutting the existing profile along two axes nobody had separated yet: *which code path*
holds each value operation, and *whether the benchmark's stopwatch is still running when it
happens*. The second axis sounds pedantic and is anything but. The benchmark times exactly the
parse call; the parser and its node arena are torn down after the clock stops. Re-attributed
that way, nearly all of the profile's headline "dropping value trees" cost splits three ways:
about six percent is the benchmark discarding its own finished output (real, timed, and
untouchable without changing what the benchmark means), seven to ten percent is teardown after
the clock — CPU the profiler sees but the reported number never contains — and under two
percent is genuine in-parse churn. That one cut refuted an entire planned increment before a
line of it was written: re-homing the memo's stored values had been priced at four to six
percent, but its surface lives almost wholly after the clock. The same mistake the profile
killed twice before — pricing against a bucket the metric doesn't actually contain — now has a
name in this campaign: the stale-window ceiling.

What survived the cut is a single, precisely named mechanism, and it is the best kind of
finding: a structural one. When a rule's result passes through unchanged — an explicit `-> $1`,
or the implicit default every bare alternation gets — the generated code does not *pass it
through*: it deep-copies the child's entire shaped JSON subtree and makes the copy this rule's
own content. Every level of the grammar's spine repeats this on the whole accumulated tree,
and in a tournament every *losing* branch that parsed successfully performs its copy before
being discarded. The copies then outlive their usefulness inside the arena and the memo, which
is exactly the teardown the profiler was pointing at after the clock. Nine to twelve percent
of the timed parse goes to these copies alone.

The priced fix is the oldest idea in the functional-compilation literature — deforestation,
eliminating intermediate trees between a producer and its consumer — expressed in one line of
the generator: where extraction means "the child's value, unchanged," emit a *reference* to
the child node instead of a copy of its content. The output boundary already knows how to
follow such references, so the final JSON is equal by definition; a value gets deeply built
once per genuine object or array template rather than once per level passed through. The
ceiling, recorded before any code: ten to thirteen percent, with the teardown shrink as an
unclaimed bonus. The heavier designs the spike was expected to choose between — reference-
counted values, copy-on-write, an arena tape à la simdjson — were surveyed and declined with
reasons: their surfaces are mostly after the clock here, at many times the blast radius.

### The fold that was right about everything except the stopwatch

The fold was built exactly as designed — a borrowed value carrier that serializes
indistinguishably from the owned one, so a dumped tree cannot tell whether a copy or a
reference sits inside it — and it earned every proof the campaign demands: all eight
benchmark ASTs and outcome dumps reproduced byte-for-byte, all nine-hundred-odd differential
and certification oracles stayed pinned, and the generated parsers shed every one of the six
thousand pass-through deep copies they used to perform. Landing it even surfaced and fixed a
real piece of technical debt: two generated helper functions match exhaustively over the
engine's content type, which means *any* future addition to that enum would have broken the
regeneration toolchain against its own previous output; the emitted code now carries an
unreachable fallback arm, so the next such change will not need the staged two-pass
regeneration this one did.

And then the stopwatch said no: two independent five-round benchmark sets measured the fold
at under half a percent and just over two — against a ten-to-thirteen percent ceiling. The
pre-registered falsifier fired, and the campaign's constitution is unambiguous about what
happens next: no landing, full revert, and the restored parsers were proven bit-identical to
the pre-fold generation by hash. What makes the episode worth its place in this chapter is
*why* the ceiling was wrong, because the reason is now a permanent rule of the pricing
discipline. A sampling profiler charges each mechanism with its share of *all* CPU time; the
campaign's metric is the geometric mean of per-pattern *minimums*. Allocator churn — the
malloc-and-free traffic of building and dropping copies — concentrates in the iterations
*above* the minimum, where the allocator hits its slow paths; the minimum iteration, the one
the metric keeps, barely contains it. So a mechanism that is nine to twelve percent of
sampled time can be worth one to two percent of the reported number. The passes that
*over*-delivered — the constant-fold and the checkpoint fast path — were the mirror image:
fixed compute paid identically in every iteration, minimums included. The rule, recorded
where every future scout will trip over it: a sampled share prices a fixed-compute mechanism;
for allocator-churn surfaces it prices only the profile, not the metric.

With that, the optimizing-compiler rung is complete. Five passes landed (protocol hygiene,
predictive dispatch, two rounds of wrapper inlining, the checkpoint fast path, the
constant-fold), four were refuted by measurement before or at the land gate — and the
scoreboard reads 496 µs to about 27.4 µs, better than eighteen times, with every landing
byte-identical to its predecessor. What remains between here and the cold-parse target is
not another bucket to shave but a change of altitude: the deep-specialization extensions,
where the generator stops trimming the interpreter-shaped machinery and starts emitting
code specialized to what each rule actually is.

## The deep-specialization scout: three quarters of the work is thrown away

The deep-specialization campaign opened, as every rung before it, with a scout — and the
scout's first finding was about evidence, not speed. A host crash had wiped the previous
sessions' scratch directories, taking the byte-identity reference dumps with them, so the
first order of business was re-deriving all of them from the canonical artifacts and
transcribing their hashes into the durable task tree. In the process, a hash check caught
the on-disk benchmark binary claiming to be something it wasn't: it was the reverted fold's
*candidate* build, left behind when the session that meant to rebuild it was killed. The
canonical probe was rebuilt from the verified tree, and it reproduced the era on cue. The
lesson is worth a sentence in a book about performance: a benchmark number is only as
trustworthy as the identity of the binary that produced it, and identity is a hash, not a
recollection.

The measurement itself reframed the residual. Counting every rule entry across the
benchmark and splitting it into work that survived into the final parse versus work that was
attempted and rolled back, **just over three quarters of all rule entries — 1,886 of 2,503 —
are discarded speculation**, and the share is highest in exactly the patterns that parse
slowest. The parser is not slow because the surviving work is expensive; it is slow because
for every entry that contributes to the answer, three are tried and thrown away — along with
their share of checkpointing, rollback, and allocator traffic.

And the reason so much is tried turned out to have a single, named address. The shared
FIRST-set analysis — the one that already powers the landed predictive prune and the
byte-switch dispatch — deliberately gives up on any branch that begins with a regex-literal
terminal, classifying it as "unresolved, always try." That is sound, but it blinds both
consumers to precisely the branches that matter: the literal-matching spine of the regex
grammar reaches such a terminal, so the busiest choice site in the grammar attempts its
literal branch at every metacharacter position, knowing nothing about what bytes could
possibly begin it. A regex literal's admissible first bytes are perfectly computable from
the pattern itself. Teaching the analyzer that one thing — with the conservative fallback
intact for genuinely undecidable patterns — lets the two already-landed emissions prune and
dispatch dozens of additional sites at the next regeneration, with no new machinery at all.
That analysis increment, followed by a re-census and then a subset-dispatch emission for the
sites whose branches genuinely share a first byte (the parenthesis and backslash families,
where the *second* byte discriminates), is the priced, ordered road; region fusion and
memo-necessity analysis were priced honestly against the fresh numbers and parked. Every
ceiling was recorded against the metric's own basis — the discipline the refuted fold paid
for — and every one is falsifiable by the same alternated benchmark that will judge the
emissions.

## Seeing through regex literals: another 10% from pure analysis

The first deep-specialization increment landed exactly where the scout pointed, and it is
the campaign's purest example of analysis paying for emission that already exists. Nothing
about the generated parser's *machinery* changed: the FIRST-set analyzer simply learned to
derive the admissible first bytes of a regex-literal terminal from the pattern's own
syntax tree — character classes (negated ones included) map to ranges of UTF-8 lead bytes,
literals contribute their first byte, and anything genuinely undecidable keeps the old
conservative "always try" answer. References to the built-in single-character matchers
resolve the same way, and one carefully licensed subtraction handles the grammar's
negated-class idiom: a negative lookahead whose inner matcher is *exactly decided by one
byte* may subtract its bytes from what follows, which is how "not an ASCII character,
then any character" resolves to precisely the non-ASCII lead bytes. Exactness is the
license — subtracting an over-approximation would prune branches that could match, so
anything not provably byte-decided keeps the loose union. At the next regeneration the
two already-landed emissions did the rest by themselves: the predictive prune began
guarding the literal-matching spine (the always-tried literal branch at metacharacter
positions simply stopped being entered), and the byte-switch dispatch flipped nineteen
more choice sites — 41 to 60 — because their branches' first bytes were suddenly known
and disjoint.

The counters tell the soundness story better than any argument: across the benchmark, 346
of the 1,886 discarded speculation entries vanished while the *committed* entry counts
stayed exactly identical, pattern by pattern — the analysis removed only work that was
always going to fail. The alternated benchmark judged the result at **−10.0%**, faster in
all five rounds and on all eight patterns, inside the priced ceiling: roughly 27.4µs to
**24.7µs**, about **20× faster** than where the campaign began. Just as valuable is what
the landing reclassified: most of the discards that survived turn out to begin with a
backslash — escape-family branches that legitimately *can* start at every escape position
and only fail on their second byte. Those were never analysis-blindness; they are the
subset-dispatch family the next increment exists for, and the re-census now knows their
names in advance.

## The second byte: guards instead of nested switches

The follow-up increment attacked exactly that reclassified family, and its final shape is
a small lesson in letting a soundness fact pick the emission form. The plan sketched a
nested two-level `match` — dispatch on byte one to the subset of branches that admit it,
then on byte two within the subset. What landed instead is simpler: the per-branch prune
guard that already checks the first byte learned to check the *second* byte too, so a
branch like `\Q` in a tournament full of `\`-escapes is skipped outright when the input
reads `\b`. The tournament itself stays byte-for-byte the machinery it always was; the
guard is just a sharper admission test.

What forced the refinement is observable behavior on *rejected* inputs. PGEN reports the
deepest byte position any attempt reached (`furthest_position`), and that value is written
exactly once per rule entry. A branch shaped like `"x"` followed by a payload *rule* enters
that rule at offset one even when the attempt is doomed — so pruning it on byte two would
silently change the failure diagnostics a caller sees. The analysis therefore carries one
more fact per branch: whether a two-byte-refuted attempt could enter any rule past offset
zero. Only branches provably free of that side effect earn a second-byte guard; the rest
keep their first-byte guard, no worse than before. The census instrument classifies those
members exactly like byte-2 wildcards, so the diagnostic surface and the emitted code keep
telling the same story.

The guard form also turned out to be *stronger* than the sketched dispatch, not weaker: a
nested switch needs the subset's second bytes to be pairwise disjoint, but a guard only
needs each branch's own second-byte set, so it fires even at sites where two escapes
collide on a digit. The counters made that visible at the first regeneration — 541 of the
remaining 1,540 discarded speculation entries vanished, half again more than the census's
site-based model had priced, with committed counts once more exactly unchanged. The
alternated benchmark measured **−19.8%** — roughly 23.6µs to **18.9µs**, faster in all
five rounds, with the two capture-heavy patterns dropping by a third and a half — putting
the campaign at about **26× faster** than its starting point on analysis alone.

## The quantifier frontier: attempts no guard sees yet

Profiling the 18.9µs parser re-told a familiar story — allocator traffic still tracks
discarded speculation, and the 296 new guards themselves are invisible in the profile —
but the *census* of what still gets discarded named something new. The largest surviving
families are not alternation branches at all. They are rule entries made by **min-0
quantified sites**: shapes like `class_zero_width*` inside a character-class range, where
the loop dutifully *attempts* its element once at every position, enters the rule, fails
on the first byte, and rolls back. Every guard landed so far lives at a rule's top-level
branch dispatch, so these attempts sail past all of them by construction — the
character-class benchmark pattern, the one pattern the second-byte increment left
untouched, turns out to be made of exactly this class.

The same FIRST-set machinery prices the fix before any emission, through a new lane in
the census (`QUANT-SITE-CENSUS` / `QUANT-EXPOSURE` in `--report-fusibility-census`): every
quantified site in the grammar, classified for a *guarded attempt elision* — skip the
element's attempt outright when the next byte cannot start it. The soundness argument is
the branch-guard one at offset zero, plus one fact the alternation case lacks: a min-0
quantifier *always* attempts its element exactly once at the current position, so the
skipped attempt's only observable trace — the furthest-position diagnostic — can be
emulated exactly. On the regex grammar the lane reports 118 min-0 sites of which **102
are guardable** (the 16 blocked ones all wrap nullable optional payloads, correctly
refused), and joining the benchmark's outcome dumps attributes **192 discarded entries**
to rules that live *only* under guardable sites — 134 of them the character-class family
the profile named. The census states its own honest bounds: a byte-1-admitted attempt
that dies later survives the guard, and terminal-only sites never show up in per-rule
counters at all. On a whitespace-skipping grammar like full SystemVerilog the lane
reports its 1,113 min-0 sites and zero guardable — the raw-byte peek is unsound under an
implicit layout skip, and the census says so rather than over-promising.

The guarded emission followed the census immediately, with one exactness rule doing the
soundness work. Skipping an attempt must not change what a failed parse *reports*: PGEN's
deepest-position diagnostic is written once per rule entry, so the guard emits a one-line
emulation of the entry the skipped attempt would have made — but only where that
counterfactual is *decidable*. A site whose element is a bare rule reference always
enters that rule, so the emulation is exact (even against memoized failures, which imply
an earlier real entry already recorded the position); a site whose element is pure
terminal matching enters nothing, so no emulation is exact; anything in between stays
unguarded rather than guess. That classification splits the 102 guardable sites into 78
bare-reference and 2 terminal-only guarded sites, with 22 mixed sites left for a possible
later refinement. The regenerated parser carries the guards at every emission instance —
the optional-element fast path included — and the counters told the usual story at first
regeneration: 285 of the 999 remaining discarded speculation entries vanished
(`class_zero_width` all 134 of them), committed counts exactly unchanged, every abstract
syntax tree byte-identical. The alternated benchmark measured **−4.3%** — roughly 19.0µs
to **18.2µs**, faster in all five rounds, with the character-class pattern (the one the
previous increment could not touch) dropping **12.7%**. One honest note the numbers
force: the priced ceiling had assumed each killed attempt cost what the earlier
increments' kills cost, but these attempts were already cheap — refuted at their first
branch guard — so the per-kill payoff was smaller. The census counted the kills exactly
right; the exchange rate belonged to a different population.

## The endgame of discard elimination — and where the road goes next

The ninth re-profile, taken on the 18.2 µs parser, adjudicated the whole guard/dispatch
program rather than pricing another increment. Three findings close it. First, the
allocator's ≈40% share of self-time is **shape-preserved for the third consecutive
re-profile** — every round of discard elimination removed allocation *volume* without
changing its shape, because the shape belongs to the speculation protocol itself, not to
any family of failed attempts. Second, the residual discarded speculation (715 entries
bench-wide) is now **broadly distributed**: the largest family holds 8.8% of the
residual, where every earlier re-profile had a dominant family to aim at — the byte-1
and byte-2 guard machinery has consumed every concentrated surface, and each parked
follow-up (byte-3 dispatch, the mixed quantifier frontiers, memo-necessity analysis)
re-prices at a few percent or less on its own population's exchange rate. Third — the
decisive bound — pricing a **perfect endgame** in which every last residual discard is
eliminated lands the parse at ≈12.5–16 µs: an order of magnitude short of the ≤1 µs
closure bar even at 100% success.

The conclusion is architectural, and it is the second time this campaign has reached it
from independent evidence (the measured-distance section above drew it at 99×; this
re-profile re-draws it at 27×): the remaining gap does not live in failed attempts — it
lives in what the **committed** path executes. Roughly eleven rule entries per input
character, each paying the per-entry protocol and its speculation-shaped allocation,
where a hand-written parser would run straight-line code. The road that attacks exactly
that — **full cascade folding**, emitting one fused direct-coded matcher for a provably
simple grammar region with its value build folded to the annotated result — opened as the
next scout under the same discipline as every row above it: a falsifiable price recorded
before any build, and a land gate that only passes measurably faster *and* byte-identical.
Its first increment has now landed; the next section tells how.

## The observability twin — running the parser without its instruments, without losing them

Every lever above made the *protocol* cheaper. The cascade-folding road asks a different
question: what if a bare parse — no coverage, no trace, no counter reader, no memo
statistics — simply did not execute the per-rule protocol at all?

The obstacle was never speed; it was honesty. The per-rule protocol frame *is* the
observability contract: the entry counters feed the diagnostic dashboards, the
transactional coverage stack is what certificate witnesses are made of, the memoization
table is what the memo-statistics report describes. Deleting any of it would make those
surfaces lie. The landed answer is the **observability twin**: the generator now emits
each provably-foldable grammar region twice. The protocol methods stay byte-for-byte as
they were. Alongside them, each region rule gains a compact fused `cascade_` function —
the same parse decisions, the same guards the earlier levers landed (the byte-switch
dispatch, the two-byte prune guards, the quantifier attempt elision, all reused through
the same shared analysis), and the same annotated value construction, with the frame
elided: no counter increment, no coverage push, no trace scope, no transaction wrapper,
and speculation that restores only the input position wherever the region provably
cannot touch the semantic store. An *acyclic* fused rule also drops the recursion-guard
bookkeeping and the memoization probe entirely (it can never re-enter itself, and a
repeated probe at the same position is bounded by the grammar's own shape).

The second increment extended the fold through the grammar's **cyclic spine** — for the
regex grammar, the pattern/alternation/concatenation/piece/atom core that every parse
descends — so a bare parse now runs fused code end to end. A cycle-participating rule
keeps exactly the two protocol parts that are load-bearing on a cycle, in lean form.
First, the recursion-guard check: infinite-recursion and left-recursion detection scan
the parse stack for that same rule's in-flight frames, which is exact only if every
cyclic rule pushes a frame in both graphs — so each cyclic fused function carries the
protocol's own check, minus the trace lines a bare parse can never enable. Second, a
**thin memo** (the packrat protection a recursive descent cannot lose — an earlier
campaign incident measured a 117× collapse without it): entries are only `position →
(end, value)`, with no stored effect deltas, so an entry is cached only when value-only
replay is provably equivalent to re-execution. Each entry carries the protocol memo's
own taint classes, measured across the body by three engine counters: a **pure** body
(no store read, no store write) replays at any later store state; a **store-reading**
body replays only while the store is provably unchanged since (the same write-epoch
license the protocol's taint-gated memo uses); a **store-mutating** body is never
cached — a value-only replay would silently skip the facts it wrote, so every re-probe
honestly re-executes. That last distinction was not theoretical: the first cut validated
every entry against a global "store unchanged" check, and the alternated benchmark
promptly *regressed* the two fact-writing patterns (+3% and +15%) because every capture
fact evicted the whole spine's entries — the per-entry classes recovered them to 9% and
6% wins, a controlled A/B in which only the validity rule changed.

⭐ **The write epoch names CONTENT, not time (`ENGINE-UNIVERSAL-SERVICES.111`, release `1.0.246`).**
Through `1.0.245` the epoch was a counter of mutation *events*: every emission bumped it, and so did
every rollback that discarded a fact. That second bump evicted the innocent — a store-reading entry
stamped *before* a speculative branch, whose every consulted fact stood again after the branch rolled
back, read stale and re-parsed (`SV-CORPUS-GRAD.28`'s first candidate re-parsed an instantiation
head's parameter list on the instantiation route after the class route rolled back: `+5.18 %` rule
entries on the pinned sample, which is why the SystemVerilog wildcard escapes were confined away from
module scope). Now every mutation takes a *fresh* value from a monotone allocator and a discarding
rollback *restores* the checkpoint's value, because facts, arena and chain are the checkpoint's again:
one value names one store content, a fresh value is never re-issued, a value comes back only with its
content. The two O(1) fast paths keep their proof — equality still means identity — and the
`sem_memo_*` anchors keep theirs (a mutation still evicts). Measured alone on the pinned 192-file
sample: `entries −0.05 %`, `memo_hits −0.07 %`, `committed` unchanged, every generated parser
byte-identical; then the grammar admitted the escapes at module scope and the two pinned residuals
flipped at no measured cost.

A **fourth class, orthogonal to those three, joined both memos in `SV-CORPUS-GRAD.3.12`:
recursion-tainted.** The store is not the only context a `(rule, position)` key omits — so
is the parse stack itself. A body whose subtree hit a cycle-guard rejection produced an
outcome that depended on which rules its *caller* had in flight, and replaying that from a
different stack refuses parses the guard would have allowed. It was found on
SystemVerilog: `$clog2(P)'(P)` is a legal size cast, `cast` parses it standing alone, and
the whole-file parse rejected it because `cast` had failed once inside `call_primary`'s own
frame, been cached, and been replayed as a cached failure when `primary` later reached its
own `cast` branch — so a `longest_match` tournament picked a 9-byte call over a 13-byte
cast it never ran. Here too the naive rule was tried and measured away: tainting a body for
*any* block in its subtree is sound but took a corpus file that passes inside a 60 s budget
past 300 s, the same "entry counts are not attempt counts" trap the store axis hit at 117×.
The shipped rule scopes the taint instead. A block whose blocking frame is the memoized rule
itself, or one of its own descendants, is re-created identically by every replay and is
harmless; only a block owned by a strict ANCESTOR is taint. Both guard scans already return
on their first (shallowest) match, so that frame's index is exactly the floor a body needs,
and handing the floor up min'd with the caller's makes the taint stop at the ancestor that
owns the frame. Unlike the store class this one is refused rather than validated — there is
no monotone recursion epoch to stamp — and, unlike the store class, it is refused on **one
polarity only**.

That asymmetry is the most interesting thing the leaf found, and it was measured rather than
reasoned: refusing tainted successes too, by analogy with the store axis, regressed four
corpus files from pass to fail, every one a cast used inside an index in a cyclic expression
context. Ask what each cached value actually asserts and the analogy breaks. A cached failure
under a guard says *the search stopped here*, never *no derivation exists* — replaying that
from a different stack refuses legal input. A cached success says *this derivation exists,
and was found*, which remains true from any stack. The store changes what the correct answer
IS; a guard changes only what the search can REACH. ⭐ And on a cyclic rule that success
replay is not merely harmless but load-bearing: it is how the engine parses indirect
left-recursive constructs at all, since the guard will not let them be re-derived. Which
means the memo is part of the acceptance semantics there, not just the cost model — so
acceptance on such rules is evaluation-order-dependent, and the *"dropping a cache cannot
change a correct parse"* argument used for the memo-eliding increment earlier in this chapter
is sound for acyclic rules, which is exactly the population that increment covers, and must
not be reused outside it.

⛔⛔ **And then that fourth class cost something nobody had measured, because ONE of its
verdicts is not a frame at all** (`ENGINE-UNIVERSAL-SERVICES.43`). The scoping rule above is
built on a blocking FRAME — *"only a block owned by a strict ancestor is taint"* — and the
whole-stack depth ceiling owns no frame. It was routed through the same channel anyway with
the only index that could stand for *"the whole stack"*: `0`. Frame `0` is a strict ancestor
of every rule, so the taint never stopped propagating, and a single ceiling trip disabled
failure memoisation for the entire remaining parse. The packrat protection this whole section
is about simply switched off, mid-parse, and the parse fell back to exponential backtracking
over the expression cascade's alternatives. On the shipped SystemVerilog parser that showed up
as a cliff you could walk one character at a time: **315 nested parens 0.15 s, 316 0.23 s, 317
4.90 s, 318 no result in 30 s.** A ceiling is supposed to be a bound; this one converted into a
search.

⭐ **The repair is to notice that the sentence "there is no monotone recursion epoch to stamp"
is true of the CYCLE guard and false of the DEPTH ceiling.** A cycle verdict depends on *which*
rules are on the stack, which is not ordered by anything. The depth ceiling depends only on *how
many*, and that is monotone: re-entering the same rule at the same position from a deeper stack
explores the same tree with the ceiling pruning at least as much, and extra pruning cannot turn
a failure into a success. So a ceiling-blocked failure at entry depth `D` holds at every depth
`>= D` — a condition the entry CAN carry. The two verdicts now travel on separate channels: the
cycle guard keeps the frame floor and its refuse-don't-validate rule exactly as described above,
and the depth ceiling gets a depth STAMP and is validated on replay, like the store class and
for the same reason. The `.3.12` gate still runs first and still returns early on any
content-scoped block, so an entry reaches the depth channel only after content-dependence has
been excluded — the two compose, and neither weakens the other.

⭐ **The generalisable lesson is about the CHANNEL, not the ceiling.** One field was carrying two
facts of different kinds, and the fact that did not fit was encoded with the most conservative
value available. Conservative encodings feel safe and are not free: `0` was perfectly sound and
cost the entire cache. When a value has to be widened to fit a channel, the cost of the widening
is part of the design, and here it went unpriced for the seven weeks between the two leaves.

Which graph runs is decided once, at parse start. A parse with no diagnostic consumer
takes the fused graph. The moment anything asks to observe — certificate coverage, a
trace flag, the memo-statistics switch, or any reader of the per-rule counters (taking
the counter handle *is* the request, so a future diagnostic surface cannot forget to
ask) — the parse runs the protocol graph, and every counter, witness record, and trace
line is the exact machinery it always was, not an emulation. That is why every
diagnostic pin in this chapter survives the landing byte-exact.

One deliberately documented boundary completes the picture: the semantic store's
cumulative operation counters follow the same **observed-parse rule** the per-rule
entry counters already follow. A bare parse maintains every counter that steers the
parse or protects a soundness invariant — above all the memo-taint signal — and the
rollback telemetry quartet, but it skips the one classification that exists purely as
a diagnostic label (the "checkpoint had a non-root scope chain" class), exactly as it
skips the per-rule entry ticks. It also drops the transactional-coverage length
snapshot from its speculation wrapper, which is provably dead there: every coverage
push is gated on the coverage opt-in, and a covered parse never runs the fused graph
in the first place. Any parse that opts into observation before it starts — coverage,
an outcome dump, trace, a counter handle — runs the protocol graph, where every
counter is exact; the boundary is documented on the counters accessor itself, so an
API reader meets it exactly where they would rely on it.

The fused graph's **error channel** carries the same boundary discipline. The public
parse error deliberately stays rich — a message, the rule stack, an input excerpt — which
makes it an 80-byte owning value; inside the fused region, where errors are ordinary
control flow (every abandoned speculation is one), the generated code uses a 32-byte
`Copy` **internal control error** instead, mirroring exactly the three variants fused
code can produce. It is converted to the public form only at the region's single exit
edge, variant-for-variant, so callers observe byte-identical error payloads; the rare
rich error produced by a protocol method *called from inside* the region parks in a
dedicated parser slot and crosses the region as a zero-payload marker, rehydrated intact
at that same edge. Being `Copy`, a discarded fused speculation result now compiles to no
drop code at all — the destructor calls that previously ran on every abandoned attempt
are gone by construction, and the error values that remain are register-friendly.

Two store-soundness rules survive into the fused code, both computed statically from the
same census plan the report prints (one implementation, so the plan and the emission
cannot drift). A fused speculation that could reach a fact-writing rule keeps the full
semantic snapshot; an alternation with such a branch keeps the protocol's tournament —
winners replayed, losers rolled back — as an island inside the fused code, because plain
backtracking there would visibly change what the semantic store remembers.

Both landings followed the standing discipline. Each time, the fused graph produced
byte-identical syntax trees on the full benchmark before any speed was measured; the
interpreter-equivalence oracle re-proved every registered grammar byte-identical through
its fused graph; the 2,189-case PCRE2 conformance corpus ran through the fused code and
reproduced its pinned verdicts; and a live stack profile showed the `cascade_` functions
actually carrying the parse. The acyclic increment measured **−13.6%** — roughly 17.8µs
to **15.4µs**, faster in all five rounds, with the character-class pattern (the region
the plan had identified as the anchor, nearly three-quarters of its entries foldable)
dropping **27.6%**. The cyclic-spine increment then measured **−11.4%** — to roughly
**14.0µs**, again faster in every round and every pattern. One honest note each: the
acyclic increment priced below its −18–25% band because the folded population's frames
were already cheap (the protocol-hygiene and inlining levers had stripped them first);
the spine increment priced below its band because the machinery a cycle must *keep* —
the guard check, the thin-memo probe and insert — is real per-entry cost the price
model had treated as killed. The same emission landed platform-wide both times: every
generated parser carries its own fused regions, sized by its own census plan at the
cyclic-spine increment — the VHDL parser folds into a single region rooted at its entry
rule, 216 rules of fused descent.

## The big-grammar rung: the per-entry cost on SystemVerilog and svpp

The latency campaign above priced the regex grammar; the two large grammars pay the same emission's per-entry cost
at ten rule entries per input byte (`ENGINE-UNIVERSAL-SERVICES.121`). Sampled on bare release parses (self time by
class, `/usr/bin/sample` at 1 ms), the cost was not in the regex engine (at most 11 %) but around it: a terminal match
looked its compiled regex up in a thread-local map keyed by the pattern's TEXT, twice per call (hashing 18–21 % of both
grammars' parses), and every failed terminal attempt — 308,008 of them against 13,999 successes on one 123 KB svpp
file — built a contextual error (a `format!`, the whole rule stack, a lossy input window) that the cascade and the memo
then discarded (formatting 12 % on svpp, and a large part of the 16–23 % allocation share).

Two levers, one emission, every grammar (`PGEN-ENGINE-UNIVERSAL-SERVICES-0198`): **a regex per call site** — the patterns are interned at codegen into
the parser's own table and each call site names its slot, compiled once per thread, so a match hashes nothing — and
**a cheap failure path** — a miss returns `Backtrack { position }` and the contextual error is built once, where a
failure is reported. Nothing about WHAT is parsed moves: the raw corpus lanes on both grammars read `moved=0` against
the same tree built before the patch, every furthest position and origin equal, the SystemVerilog AST identity sweep
`ast_moved=0`, the rule-entry count on the 123 KB file unchanged. The clock and the sampler, same files as the
attribution:

| parse | before | after |
|---|---|---|
| svpp debug, 123 KB, bare | 1.20 s | 0.85 / 0.79 s |
| svpp release, 1.9 MB, bare | 3.13 / 3.13 s | 1.28 / 1.24 s |
| SystemVerilog `sv_2017` release, 1.2 MB, bare (a rejected parse, see below) | 7.61 / 7.96 s | 4.87 / 4.67 s |
| svpp release self-time: fmt / alloc / hash / regex / memmove / frames / other | 12.5 / 24.5 / 21.6 / 10.8 / 9.3 / 9.2 / 3.6 % | 0.5 / 7.0 / 18.3 / 24.2 / 1.7 / 26.6 / 3.1 % |
| SystemVerilog release self-time, the same classes | 3.4 / 19.7 / 18.4 / 2.2 / 6.6 / 20.7 / 5.1 % | 0.5 / 5.9 / 16.0 / 3.5 / 4.2 / 34.3 / 6.5 % |

The svpp release parse of the 1.9 MB file went from 3.13 s to 1.26 s and the SystemVerilog release parse of the 1.2 MB file from 7.8 s to 4.8 s on the same host and run (corrected 2026-11-03: that file, OpenTitan's `pinmux_reg_top.sv`, is REJECTED by a bare parse — its module uses `prim_assert.sv`'s macros, which only preprocessing expands, so the parser reads most of the module and then backtracks to byte 251, where `module` begins, the raw lane's `fail` row; the row timed that work, not an accepted parse, and the L4 clock below reads an accepted file beside it); the formatting, allocation and memmove classes all but vanished, and what remains is the parser's own frames, the memo's hashing (the next attribution) and, on svpp, the regex engine itself — now the largest single class because everything around it shrank. The expander's direct rule calls entered the fused twin the same day (`PGEN-ENGINE-UNIVERSAL-SERVICES-0199`, one emitted entry `enter_bare_parse()` under
`parse()`'s own predicate; the 1.9 MB svpp file under the tree reader: the chain's debug whole-pipeline clock does not resolve L0 (tree 107.75 / 113.96 → 75.52 / 80.34 → 90.64 / 79.39 s user, while the stage reader L0 cannot touch read 86.16 / 85.69 → 63.38 / 63.95 → 71.29 / 70.18 s — the instrument's noise is above L0's share); the RELEASE clock on the two pinned probes of one build profile (`0f689f8afb22` = B1, `14323e77c004` = L0, five runs each at a quiet host): tree 7.46–7.79 s → 6.94–7.50 s user, the stage control 6.40–6.71 → 6.65–6.78 s, the svpp phase being ~1.3 s of that pipeline; the DIRECT witness, `sample` over the whole preprocessing phase: under B1 the svpp parser's 1,166 sampled frames carry 0 `cascade_<rule>` frames (the protocol graph only), under L0 the 1,201 frames carry 184 `cascade_<rule>` frames — the fused twin runs on the expander's path); the third lever the leaf named, a one-terminal rule that skips the memo round trip on the protocol graph, was MEASURED on this result and not built (`PGEN-ENGINE-UNIVERSAL-SERVICES-0200`): the one-terminal rules take 48.6 % of the svpp parse's entries (`space_or_tab` 4.5 M and `block_comment` 4.0 M of 19.5 M on the 1.9 MB file) but only 1.1 % of the SystemVerilog parse's, the round trip is 13.4 % of the protocol graph's self time, so the lever's ceiling is about 6.5 % of the svpp parse under instruments and nothing elsewhere — and since L0 only the instrumented consumers run that graph. What the measurement surfaced instead is the next rung: those same entries pay the regex engine on both graphs (32.6 % of the self time here) and nearly all fail, so a terminal FIRST-BYTE guard — a terminal that cannot start with the byte under the cursor fails before the regex engine is entered — is `.121` L4.

**L4, measured (2026-11-02, `PGEN-ENGINE-UNIVERSAL-SERVICES-0201`) — not yet in the shipped emission.** A parse's regex
attempts overwhelmingly fail: on the protocol graph's trace, the svpp grammar over the 123 KB `uvm_component.svh` makes
820,468 attempts of which 750,998 fail (91.5 %), and the SystemVerilog grammar over `top_earlgrey.sv` 407,763 of which
394,794 fail (96.8 %). Every regex call of every generated parser — the protocol bodies, the fused twin and the derived
scanner — goes through one helper, `match_regex_slot`, so the guard belongs there: per slot, the set of bytes a
**non-empty** match can begin with (a 256-bit table, `PGEN_REGEX_FIRST_BYTES`), derived at codegen from the pattern's
syntax tree by the same FIRST-set analysis the dispatch prune guard already trusts, and consulted before the engine runs.
A slot whose pattern can match the empty string is never guarded — the engine decides it. Read off the regenerated
parsers, the derivation guards 85 of the svpp grammar's 86 slots and 356 of SystemVerilog's 359, and joined with the
traces it refuses **91.5 % of the svpp failures and 94.4 % of the SystemVerilog failures** before the engine is touched.
**L4 landed on 2026-11-03 (`PGEN-ENGINE-UNIVERSAL-SERVICES-0202`)**: every generated parser's emission carries the
table now, and no verdict, AST or rule-entry count moved anywhere — the three preprocess→parse readings, the four raw
lanes with positions, the AST identity sweeps of three profiles and the per-rule entry counts all read identical before
and after. The clock is a [pinned-pair clock](glossary.md) on a quiet host: the pinned probes before the change against
the pinned probes rebuilt from it, one build profile per row, five interleaved runs, `user` seconds:

| row (bare parses unless named) | before (B0) | after (B1) | change |
|---|---|---|---|
| svpp debug, `uvm_component.svh`, 123 KB | 0.61–0.64 s | 0.47 s (five runs) | −25 % |
| svpp release, the 1.9 MB UVM file | 0.77–0.80 s | 0.56–0.58 s | −28 % |
| SystemVerilog `sv_2017` release, `dut.sv`, 669 KB, accepted | 0.92–0.93 s | 0.90–0.91 s | −2 % |
| SystemVerilog `sv_2017` release, `pinmux_reg_top.sv`, 1.2 MB, rejected | 2.56–2.59 s | 2.52–2.57 s | −1 to −2 % |
| the tree pipeline (preprocess + parse), the 1.9 MB UVM file | 6.44–6.51 s | 6.15–6.20 s | −5 % |
| [control row](glossary.md): the regex grammar, 4.35 MB (no regex slot, so no guard) | 0.84–0.85 s | 0.83–0.85 s | none |

The sampler agrees with where the time went: the regex engine's share of the svpp parse thread fell from 33.2 % to
14.0 % of its samples, and the samples themselves from 515 to 408; on the accepted SystemVerilog file from 2.1 % to
0.7 %. The svpp grammar gains most because its hot terminals are whitespace and comments tried at every lexeme
boundary; SystemVerilog's regex share was already small after L1 and L2 (2 to 4 %), so the guard can move it little —
what remains there is the parser's own frames, the arena and the semantic runtime's copies.

**L5, measured (2026-11-10, `PGEN-ENGINE-UNIVERSAL-SERVICES-0204`) — nothing built.** A consumer does not have to enter a
grammar through its entry rule. The SystemVerilog expander calls one rule's method, `pp_item`, once per item, and L0
let such a consumer ask for the fused form. The sentence above, that the fused twin runs on the expander's path, is true
only below `pp_item`. A rule's method switches to its fused form only when the cascade plan made the rule a *sub-root*,
a fused rule that something outside the fused graph calls. The plan is built from one entry rule, so a rule a consumer
enters from outside is classed *internal*, a rule only fused rules call: its method has no switch, and a direct call
runs its body in the protocol form down to the first sub-root. The fusibility census says so rule by rule; the 184
fused frames the L0 sampler counted were those sub-roots.

The cost is read in one binary: the same files through the entry rule once per file, and through `pp_item` once per
item. A second binary differs only in its parser, where the five driven rules are sub-roots (a trial grammar that is
never shipped). Work is counted in instructions retired per pass, in billions:

| files | entry rule once | `pp_item` per item | per item, driven rules as sub-roots | entry rule once, same parser |
|---|---|---|---|---|
| `pinmux_reg_top.sv`, 42,192 lines, no directive | 4.048 | 5.103 (+26.1 %) | 4.181 | 4.182 (+3.3 %) |
| the UVM library's sources, 170 files | 8.126 | 9.756 (+20.1 %) | 8.246 | 8.251 (+1.5 %) |
| the UVM macro headers, 16 files | 1.182 | 1.259 (+6.5 %) | 1.188 | 1.191 (+0.7 %) |

Entering item by item costs 6.5 % to 26.1 % more work. Making the driven rules sub-roots removes that, and it also
makes the ordinary whole-file parse 0.7 % to 3.3 % more expensive, because the fused graph calls a sub-root through
its method, one frame per item. A cost on a path that does not ask for the capability is not accepted here, so that
is not the lever. The form that would cost the whole-file parse nothing keeps the rule internal for its fused callers
and gives it an entry of its own; it is not built and not measured.

**Priced again on the released grammar, and not built (2026-11-12, `PGEN-ENGINE-UNIVERSAL-SERVICES-0211`).** The same clock on the grammar of
svpp release `1.0.18`, in one release test binary, per pass in billions of instructions:

| files | entry rule once | `pp_item` per item |
|---|---|---|
| `pinmux_reg_top.sv` | 1.294 | 1.498 (+15.7 %) |
| the UVM library's sources | 2.738 | 3.151 (+15.1 %) |
| the UVM macro headers | 0.460 | 0.489 (+6.4 %) |

Set against a whole preprocess-and-parse run of the same text on the release probe, that surcharge is 0.63 % of the run
for `pinmux_reg_top.sv` and 0.67 % for the UVM package (the tree reader's whole share of those runs is 8.42 % and
7.46 %). An entry of its own for a driven rule is an emitter change for every grammar: every emitted parser moves.
For about two thirds of a percent of a run it is not built. It is re-opened if a consumer's run comes to be dominated
by its item loop.

**L5's last item: a rule method that fails, and the speculative entry (2026-11-12,
`PGEN-ENGINE-UNIVERSAL-SERVICES-0213`) — built, at no cost to a parse.** The consumer that enters a grammar item by item
met a second thing: a rule's method that fails does not put the parser back. Inside a grammar the caller does that
(every alternative, option and repetition runs its attempt under the internal `try_parse`), so it is never seen there.
A consumer calling the method directly has no such caller. Read on three small grammars, a failed call left the cursor
3, 12 and 7 bytes into the text, one semantic fact in the store, and the failed rules counted by coverage; the table
and the terms are in *Embedding and Downstream Integration § Driving A Generated Parser Rule By Rule*.

Two remedies were set side by side. Making every rule method restore itself costs a snapshot of the semantic store at
every rule entry of every parse, for a caller the grammar's own callers already are; it was refused without being
built. Offering the existing rollback to the outside caller costs a parse nothing: every generated parser now has
`speculate(…)`, which runs a rule method under that same `try_parse`, and `position()`, which returns the cursor.

"Costs a parse nothing" is checked, not argued. The *emission delta* rebuilds each old generated parser from the new
one, by taking out what the change declares it added and putting one reworded trace line back, and compares the result
with the old file byte for byte. The same commit carries a second small change, *one parser, one whole parse*
(`ENGINE-UNIVERSAL-SERVICES.126`, described in the embedding chapter), so the declared additions are: the block of
the two methods (47 lines), the block of the whole-parse guard (24 lines), one field, its initial value, and the
guard's two calls at the top of `parse()` and `parse_from()`.

| generated artifact | trace lines reworded | rebuilt text equals the old file |
|---|---|---|
| `ebnf.rs` | 145 | yes |
| `json_parser.rs` | 10 | yes |
| `regex_parser.rs` | 277 | yes |
| `return_annotation_parser.rs` | 36 | yes |
| `rtl_const_expr_parser.rs` | 49 | yes |
| `rtl_frontend_parser.rs` | 170 | yes |
| `scratch_parser.rs` | 3 | yes |
| `semantic_annotation_parser.rs` | 127 | yes |
| `systemverilog_parser.rs` | 1,754 | yes |
| `systemverilog_preprocessor_parser.rs` | 296 | yes |
| `vhdl_parser.rs` | 226 | yes |

Each block is the same text in all eleven. So no rule body, no helper and no line of the fused twin changed in any
parser. What a parse pays for the guard is one test and one store per whole parse, before the first rule is entered.
The reworded line is the one a failed rule method prints when tracing is on: it said `backtracked to N`, where `N` is
only where the failure left the cursor, and now says `cursor left at N`.

An emission change owes a re-derivation here even when no parse-path line moves, because two gates name the generated
SystemVerilog parser's digest. The chain ran once for both changes (4 h 46 min from the first step to the last, the planned stop inside it), on probes built from the new
emission, and read what release `1.0.18` read:

| reading | this emission |
|---|---|
| AST identity sweep, previous release probe against the rebuilt one, `sv_2017` | `AST-IDENTITY-SWEEP: profile=sv_2017 files=16336 both_accepted=10022 identical=10022 ast_moved=0 verdict_moved=0 both_nonaccepting=6314` |
| the same, `sv_2023` | `AST-IDENTITY-SWEEP: profile=sv_2023 files=16336 both_accepted=10048 identical=10048 ast_moved=0 verdict_moved=0 both_nonaccepting=6288` |
| the same, `verilog_2005` | `AST-IDENTITY-SWEEP: profile=verilog_2005 files=2943 both_accepted=2548 identical=2548 ast_moved=0 verdict_moved=0 both_nonaccepting=395` |
| the raw lanes, the pipeline lanes and their tables against the previous dumps | `REKEY-MOVERS: IDENTICAL` on all three sets |
| the pipeline lane, `sv_2017` | `PIPELINE-LANE: files=16336 pass=12706 fail=3098 pp_fail=532 timeout=0 crash=0` |
| the parse-cost table's per-file rule-entry counts | the same bytes as the previous baseline |
| the whole library suite | `test result: ok. 1470 passed; 0 failed; 31 ignored` |

No clock was read: with no parse-path line moved and the entry counts identical, there is nothing for one to find.
The full CI mirror stays owed (`CI-PARITY-GATE-ROT.125`). With this item L5 is closed, and with it the leaf: L0, L1,
L2, L4 and L6 are built; L3, a driven rule's own fused entry and the default value's pieces read as one pattern are
not built, each on its own measurement.

**What a generator change owes before its commit (`ENGINE-UNIVERSAL-SERVICES.127`,
`PGEN-ENGINE-UNIVERSAL-SERVICES-0214`).** A change to what the generator writes moves the text of the generated
SystemVerilog parser, however small it is. Two gates that run before every commit hold that file's digest, and the
published corpus reports name the probe built from it. So the commit waits until the probes are rebuilt and every
corpus reading is taken again on them. That is the *re-derivation chain*. For the change above it took 4 h 46 min,
4 min of it the planned stop:

| phase of the chain | what it does | time |
|---|---|---|
| build | the debug pair and the release probe, built from the new emission | 25 min |
| tests | the preprocessor family's tests and its pins | 1 min |
| family | that family's censuses, generation stress, round trips and gates, and the parse-cost table | 1 h 39 min |
| mirror | four gates that otherwise only the full CI mirror runs | 1 h 16 min |
| re-key | the raw and pipeline lanes on the new probes, the AST identity sweeps, the adjudication and the tables | 1 h 17 min |
| final | the status blocks, the certificate, the two parser books' renders and gates, the kept binaries | 4 min |

The three AST identity sweeps are 165 s of it. The chain is kept whole all the same: each published report names the
probe that printed it, and a report is not relabelled for a probe that did not print it. Whether the sweeps imply any
of the other readings has not been established, and nothing here claims it. What is done instead:

- **Emission changes are batched.** Every one found together goes through one chain and one commit, each with its own
  leaf. The two changes above did.
- **The emission is proven before the chain starts.** `scripts/emission_delta.py` takes the change as a
  *declarations* file (the blocks, single lines and rewordings it adds) and rebuilds each old artifact from the new
  one. It says which two emissions it compared: the old copy is held to the digests the reproducibility baseline
  recorded at the previous commit, the new one to the baseline in the tree. And it has its own *control*: one byte
  changed at three places in a copy of each artifact must read `rebuilt_equals_before=NO`. On the change above it
  prints `identity BEFORE: 11 of 11`, `identity AFTER: 11 of 11`, the eleven lines of the table, and
  `EMISSION-DELTA-CONTROL: RED on every changed copy (changes=33 artifacts=11)`.
- **The chain has one tracked launcher**, `scripts/emission_chain.sh`. It runs the release ceremony's driver with the
  two things an emission change differs in declared by name, re-derives the parse-cost baseline at the driver's
  planned stop, checks that the rule-entry table moved only if the change said it may, and resumes. Each of its
  checks stops the chain on its printed verdict.

The first chain ran from two scratch scripts written for it, and none of their own checks could stop it. Its emission
check held the change as constants in its own text, and its control was run by hand. Both tools' self-tests now run
on every commit (doctrine `SV-CEREMONY-INSTRUMENTS`). The launcher has not yet run a whole chain: it is held by its
self-test, which drives it against a stand-in driver, and by its command listing, which is what the first chain ran.

The same reading showed a larger term. The svpp parse of that 42,192-line file makes 6,942,888 rule entries, 165 per
line, and 44 % of them are `inline_trivia` and `inline_trivia_run`: `pp_item` evaluates all eighteen of its
alternatives, sixteen of them are directives, and each one reads the line's leading white space before it fails on the
missing backtick. That work is done on either graph. It is priced next, because it is the larger term and because it
changes what a per-item entry costs.

**The alternatives' guard, priced (2026-11-10, `PGEN-ENGINE-UNIVERSAL-SERVICES-0205`) — a grammar's lever, not the
engine's.** A third parser, from a trial grammar: the sixteen directive alternatives sit behind one look-ahead (white
space and block comments, then a backtick), so a line that cannot be a directive enters none of them. Before any clock
was read, every item's kind and body were folded into a digest, and the digests agree between the two grammars and
between the two ways of entering them, under four profiles, over the three file lists and a 12,308-file corpus sample.

| files | entry rule once | with the guard | `pp_item` per item | with the guard |
|---|---|---|---|---|
| `pinmux_reg_top.sv` | 4.024 | 1.835 (−54.4 %) | 5.075 | 2.131 (−58.0 %) |
| the UVM library's sources | 8.109 | 4.431 (−45.4 %) | 9.738 | 4.929 (−49.4 %) |
| the UVM macro headers | 1.180 | 1.054 (−10.7 %) | 1.257 | 1.084 (−13.8 %) |

The first trial grammar was wrong, and the instrument is what said so. It passed the directive item through instead of
building the item's object, and the whole-file parse read every file with the right item counts while the per-item
reading refused every directive line: a pass-through alternative's node is a wrapper in the protocol form. A count
that agrees is not a value that agrees, which is why the digest exists. The lever goes to the SystemVerilog
preprocessor grammar as a release of that parser; the engine's entry of its own for a driven rule is priced again on
that grammar, where the per-item entry is +16.1 % / +11.2 % / +2.8 % of a parse less than half the size.

**L6, built (2026-11-10, `PGEN-SV-CORPUS-GRAD-0486`; shipped with the SystemVerilog preprocessor parser `1.0.15`) — a declaration for
the sample generator no longer costs the parse.** A grammar can say what may not come directly after a rule's text: a
*follow restriction*, written `[>! LIST ]` on the line before the rule (see [Lexical Annotations](lexical-annotations.md)).
The sample generator reads it, so that it never writes two tokens that would fuse into a different one. The parser
generator does not read it: a census of the engine's sources finds the directive's reader, its record, the generator
of samples and the planning gate described next, and no parser emitter. The planning gate was the cost. It decides
which rules join the fused graph, and it refused every rule that carried a restriction of either direction, so each
of those rules was reached through its slower protocol method from every fused caller.

The gate now refuses only a *require* restriction (`[> LIST ]`), the direction the book declares for parsing. One
shipped grammar declares follow restrictions, the SystemVerilog preprocessor's, 37 of them and all of the *forbid*
kind. On it the census tool reads `cascade_eligible=168` before and `203` after, and the parse does 6 % to 10 % less
work. The change was written test first, and two emission checks hold it: the grammar emits, byte for byte, the
parser that a copy without its restrictions emitted under the old engine; and the eight other shipped grammars emit
the same bytes under both engines. Keeping *require* as a blocker is a choice and not a measurement: no parser
enforces one today and no grammar declares one.

With the two grammar changes above and this one, that parser does 58.6 % less work on the 42,192-line file, 55.8 %
less on the UVM library's sources and 53.1 % less on its macro headers than its previous release, and builds the same
trees: 0 trees and 0 verdicts moved in the corpus sweeps (16,336 files under each of two profiles, 2,943 under the
third).

The campaign's story so far, including every refuted road,
is told in [The Speed Journey](speed-journey.md).
