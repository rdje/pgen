//! Dedicated big-stack execution for generated-parser entry boundaries.
//!
//! `SV-CORPUS-GRAD.8c.3` — the recursion ceiling must bound the REAL stack
//! (the PGEN-RGX-0085 law, generalized parser-agnostically). The generated
//! parsers carry a clean mutual-recursion ceiling
//! (4096 frames when `.8c.3` measured it — since
//! `ENGINE-UNIVERSAL-SERVICES.65` that number is only the depth at which the
//! guard first SAMPLES this module's stack extent, and the ceiling itself is
//! whatever the reservation below can really carry), but a ceiling only
//! protects the process if the thread it runs on has enough stack for the
//! frames it admits.
//! Measured (2026-07-22, deep-parens SV synthetic,
//! `docs/tasks/artifacts/sv_corpus_grad/8c3_stack_ceiling_measurement.md`):
//! ≈2 KB/frame in release and ≈17 KB/frame in debug, so the ceiling needs
//! ≈8 MB (release) / ≈70 MB (debug) of real stack — while the default main
//! stack is 8 MB and libtest worker stacks are 2 MB. Result: a ~400-deep
//! parenthesized SV expression (≈4 KB of text) hard-aborted the RELEASE
//! process (uncatchable SIGABRT, rc 134) before the ceiling could fire.
//!
//! The fix locus is the integration/instrument BOUNDARY, not the parse loop:
//! run generated-parser work on a thread with a 256 MiB stack (a virtual
//! reservation, lazily committed — RSS only grows with real use), so the
//! existing ceiling provably fires before the guard page in BOTH build modes
//! with ≥2× margin (release 8 MB, debug 70 MB ≪ 256 MiB). Nothing inside the
//! parse loop changes — zero hot-path cost for every family (the regex
//! perf-floor law is untouched; the regex embedding path keeps its own
//! RGX-0085 worker + nesting pre-check unchanged).
//!
//! Callers:
//! - the embedding-API grammar-family entries (SystemVerilog, VHDL) route
//!   each parse through [`run_on_dedicated_parse_stack`] (spawn-per-call:
//!   ~50–100 µs of thread setup is noise against ms-scale HDL file parses,
//!   and it preserves host-side parallelism — no cross-thread serialization
//!   at the Nexsim boundary, unlike a shared long-lived worker);
//! - the CLI instruments (`parseability_probe`, `ast_pipeline`) wrap their
//!   whole `main` body via [`run_cli_main_on_dedicated_parse_stack`] (one
//!   spawn per process; every driver — parse, AST dump, cert coverage,
//!   stimuli replay — inherits the guaranteed stack, and thread-local
//!   trace/dump configuration stays coherent because setup and parsing run
//!   on the same thread).
//!
//! Re-entrancy: a caller already on a dedicated parse stack (e.g. an
//! embedding-API call made from inside the wrapped `ast_pipeline` main) runs
//! inline — same stack guarantee, no nested spawn.
//!
//! ⭐ `ENGINE-UNIVERSAL-SERVICES.43` — THE OTHER HALF OF THE SAME LAW. This
//! module guarantees the ceiling can FIRE; it says nothing about what happens
//! next, and for a while what happened next was that the parse kept searching.
//! A guard verdict propagates as an ordinary retryable failure, so once the
//! ceiling had tainted the packrat failure cache the enclosing alternatives
//! re-explored indefinitely: measured on the shipped SV parser, 315 nested
//! parens accepted in 0.16 s and 320 returned no result in 30 s — a hang where
//! `.8c.3` had replaced an abort. ⇒ "the ceiling always fires" is necessary and
//! not sufficient; the ceiling must also BOUND the work that follows it. Since
//! `.164` it ends the parse: `RecursionGuard::ceiling_position` refuses every
//! later rule entry, and the whole parse answers with that diagnostic.

/// The REFERENCE parse-stack reservation: 256 MiB.
///
/// ⛔⛔ **THIS CONSTANT CARRIES TWO ROLES, AND `ENGINE-UNIVERSAL-SERVICES.69`(a)
/// SPLIT THEM APART BECAUSE CONFLATING THEM RE-INTRODUCES A MEASURED SIGABRT.**
///
/// 1. **The SCALING REFERENCE** — [`scale_sample_depth_to_reservation`] expresses
///    every reservation as a share of THIS number, and that is what makes
///    `.79`'s first-sample margin invariant. It must stay a FIXED anchor.
/// 2. **The FALLBACK reservation** — what a dedicated parse thread gets when the
///    host's physical memory cannot be read.
///
/// Since `.69`(a) it is no longer the DEFAULT: the default is derived from host
/// memory by [`derive_parse_stack_reservation`]. ⛔⛔ **AND SINCE `.87`(d) IT IS NOT
/// A CAP EITHER** — it used to bound that derivation from above, which is what
/// withheld the upward half of the capability mandate from every host over 16 GiB.
/// Both remaining roles are about EXPRESSING a reservation (1) or standing in when
/// there is none (2); neither LIMITS a host that can afford more.
/// ⛔ Had the derived value replaced
/// role 1 as well, a host that derives the floor would satisfy
/// `reservation >= reference`, take its first sample at the full 4 096 frames on a
/// 96 MiB reservation — and that is exactly the `rc 134` abort `.79` MEASURED
/// between 3 550 and 4 034 frames. The reference is a fixed anchor precisely so
/// that a smaller reservation is always a smaller SHARE.
///
/// Sizing law: a generated parser takes its first stack measurement at
/// `GENERATED_RECURSION_GUARD_STACK_PROBE_FLOOR` frames, and reaching that depth
/// has to fit inside the spendable budget or the process dies before the guard
/// can refuse. This reservation satisfies that on every family measured — which
/// is SystemVerilog, and only SystemVerilog.
///
/// ⛔ **THE MARGIN IS SMALLER THAN THIS COMMENT USED TO CLAIM, AND THE NUMBERS
/// ARE NOW DATED** (`ENGINE-UNIVERSAL-SERVICES.79`, 2026-08-30). It read *"≈70 MB
/// in debug … a >3× margin"* from `SV-CORPUS-GRAD.8c.3`'s 2026-07 measurement of
/// ≈17 KB per debug frame. Re-measured with `.69`(d)'s own instrument, the debug
/// per-frame cost is **25 335 B** (`sv_2017`), **29 031 B** (`verilog_2005`) and
/// **3 071–3 083 B** in release — so 4 096 frames cost **99–113 MiB** in debug,
/// against the **240 MiB** this reservation makes spendable. The real margin is
/// **2.1–2.4×**, not >3×, and it is measured on SystemVerilog alone
/// (`.79`(a) owes the per-family, per-profile, per-build-mode census).
///
/// ⭐ Every SMALLER reservation keeps that same margin without re-measuring
/// anything, because [`first_stack_sample_depth`] scales the first sample with
/// the reservation — see its doc comment for why that is a property rather than
/// a number. Virtual reservation only — the pages are committed lazily as the
/// parse actually deepens.
pub const DEDICATED_PARSE_STACK_BYTES: usize = 256 * 1024 * 1024;

/// `ENGINE-UNIVERSAL-SERVICES.65` — the smallest reservation this module will
/// honour.
///
/// ⛔⛔ **THIS CONSTANT NO LONGER CARRIES A SAFETY ARGUMENT, AND
/// `ENGINE-UNIVERSAL-SERVICES.79` IS WHY IT MUST NOT.** It was documented as
/// *"a floor below ≈70 MB could let the first sample happen after the stack was
/// already gone"* — i.e. 4 096 frames × the ≈17 KB per debug frame
/// `SV-CORPUS-GRAD.8c.3` measured in 2026-07. That per-frame cost has since been
/// re-measured at **25 335–29 031 B** (`.78`, and it differs by 14.6 % between two
/// PROFILES of one family), so reaching the first sample costs **99–113 MiB**
/// against the **90 MiB** this floor makes spendable — and the floor produced
/// exactly the abort its comment promised to prevent. Measured: a **642-byte**
/// SystemVerilog file (300 nested parens) aborts at `rc 134` in 0.5 s with
/// `PGEN_PARSE_STACK_BYTES` set to this value, and `dedicated_parse_stack_bytes`
/// CLAMPS every smaller request up onto it, so `PGEN_PARSE_STACK_BYTES=1` landed
/// on the unsafe number by design.
///
/// ⛔ **A BYTE COUNT CANNOT HOLD THAT ARGUMENT.** To do so it has to encode a
/// per-frame cost, and a per-frame cost is a per-family, per-profile,
/// per-build-mode measurement that will move again — re-deriving this literal
/// from today's numbers would be the same defect wearing a fresher one. The
/// argument now lives where it can be ENFORCED instead of asserted:
/// [`first_stack_sample_depth`] derives the first sample FROM the reservation, so
/// reachability holds at every reservation by construction.
///
/// What remains here is an ordinary usability floor — below it the derived ceiling
/// is too shallow to be worth offering, and a host that names a smaller number
/// gets this one instead. It is a policy, not a proof.
pub const MIN_DEDICATED_PARSE_STACK_BYTES: usize = 96 * 1024 * 1024;

/// `ENGINE-UNIVERSAL-SERVICES.69`(a) — the share of a host's physical memory that
/// ONE parse's stack reservation may claim.
///
/// ⛔ **THIS IS A POLICY, NOT A PROOF, AND SAYING SO IS PART OF THE DESIGN.** `.79`
/// re-cast [`MIN_DEDICATED_PARSE_STACK_BYTES`] from a safety argument into an
/// ordinary usability floor for exactly this reason: a byte count that encodes a
/// per-frame cost is a per-family, per-profile, per-build-mode measurement wearing
/// a constant's clothes, and it rots. The same trap is open here — a share
/// justified by "the footprint at full stack spend" would need the total process
/// footprint, and `.84` records that quantity as NOT ATTRIBUTED (on
/// `return_annotation`, peak RSS is quadratic in nesting depth while the arena
/// holds 0.03 % of it and `peak_live` reads 4.96–6.87 MB against 316–1 174 MB of
/// RSS). A bound with an unmeasured term is not a bound, so the share is not
/// derived from one. **`.84` is the leaf that would let it be.**
///
/// ⭐ **WHAT MAKES IT 64 RATHER THAN AN ARBITRARY NUMBER: the shipped literal is
/// REPRODUCED at its own design point.** `256 MiB × 64 = 16 GiB`, so
/// [`derive_parse_stack_reservation`] returns exactly
/// [`DEDICATED_PARSE_STACK_BYTES`] on a 16 GiB host — the developer-machine class
/// the literal was typed for. The law therefore *explains* the constant rather than
/// replacing it: 256 MiB was always an implicit statement about a 16 GiB host, and
/// now it scales. Any larger share would hand a small host more than the literal
/// already gives it; any smaller one would narrow the accept set at the design
/// point, which is the `-0144` regression shape.
///
/// ⛔⛔ **SINCE `ENGINE-UNIVERSAL-SERVICES.87`(d) THIS IS THE ONLY THING BOUNDING THE
/// RESERVATION FROM ABOVE, WHICH IS PRECISELY WHY IT IS A SHARE AND NOT A SIZE.** With
/// the reference cap gone, a constant here would be a compiled-in ceiling on how much
/// depth any host may buy — the thing `.69`(a) and `.87`(d) exist to delete. A SHARE
/// cannot be that: whatever the host is, one parse asks for 1.56 % of it, so the bound
/// scales with the machine instead of outliving it. The only absolute limit left is the
/// address space, and that is handled where it belongs, on the reading
/// ([`MAX_PLAUSIBLE_HOST_MEMORY_BYTES`]).
///
/// ⚠️ **THE DERIVATION IS PER-PARSE.** The embedding API spawns one dedicated
/// thread per call, so `N` concurrent maximally-deep parses commit up to `N/64` of
/// host memory. An embedder running high parse concurrency should name a smaller
/// `PGEN_PARSE_STACK_BYTES` rather than rely on this default. ⭐ Measured, so the
/// warning is sized rather than vague: 128 concurrent live parse threads at 16 GiB
/// each — 2 TiB of address space, the reservation a 1 TiB host derives — spawn with no
/// refusal, and at this host's 384 MiB the address-space budget would admit ≈175 000.
/// The constraint is real but it is not one an embedder meets by accident.
pub const PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR: usize = 64;

/// `ENGINE-UNIVERSAL-SERVICES.69`(a) — where the resolved reservation came from.
///
/// ⛔ **A NUMBER WHOSE PROVENANCE IS INVISIBLE IS THE DEFECT `.69`(d) CLOSED FOR
/// THE SPEND, ONE LEVEL UP.** Before this, an operator reading `reservation_bytes`
/// in a stack-probe report could not tell a value they set from a compiled-in
/// literal; now that the number is also *derived*, three provenances collapse into
/// one integer unless the answer is carried beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseStackReservationSource {
    /// The host operator named the size in `PGEN_PARSE_STACK_BYTES`. The value is
    /// honoured down to [`MIN_DEDICATED_PARSE_STACK_BYTES`] and up without limit —
    /// an operator who names a number has said what their host can afford.
    OperatorOverride,
    /// Derived from this host's physical memory by
    /// [`derive_parse_stack_reservation`].
    HostMemoryDerived {
        /// The physical-memory reading the derivation used, in bytes.
        host_memory_bytes: usize,
    },
    /// The host's physical memory could not be read, so the fixed reference stands.
    /// ⛔ A stack reservation is not a place to turn an unreadable `sysctl` into an
    /// outage.
    ReferenceFallback,
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(a) — the reservation this host's physical memory
/// earns, as a PURE function of that memory.
///
/// ⭐ **PURE, AND FOR THE SAME REASON [`scale_sample_depth_to_reservation`] IS.**
/// Physical memory is a property of the machine the tests happen to run on, so a
/// law that read it directly could be checked at exactly one value — the least
/// interesting way to check a law that exists to vary with that value. Taking the
/// quantity as an argument makes every host size checkable in one process.
///
/// The law, in full:
///
/// ```text
///     reservation = max( FLOOR , host_memory / 64 )
/// ```
///
/// ⭐⭐⭐ **BOTH HALVES OF THE CAPABILITY MANDATE NOW LAND, AND THE SECOND HALF WAS
/// BOUGHT WITH TWO CONTROLS RATHER THAN WITH A CONSTANT**
/// (`ENGINE-UNIVERSAL-SERVICES.87`(d)). `.69`(a) shipped this law with a second clamp
/// at [`DEDICATED_PARSE_STACK_BYTES`], so every host above 16 GiB was handed the
/// reference and accepted no more than a 16 GiB host did — the director's mandate,
/// *"the only obvious limit shall be the host RAM and disk allowance"*, delivered
/// downward only.
///
/// ⛔ **THAT CLAMP WAS NEVER A SAFETY ARGUMENT; IT WAS TWO TESTS WITH THE HOST IN
/// THEIR DENOMINATOR.** `stack_probe_names_the_terminal_refusal_after_a_real_spend`
/// skipped its whole body above ≈341 MiB, and the `.78` ceiling ladder's crossing
/// depth is linear in the reservation while crossing cost is Θ(depth²) (`.68`), so a
/// bigger CI runner ran a quadratically dearer suite. `.87`(b)+(c) PINNED both — they
/// now name their own reservation through
/// [`run_on_dedicated_parse_stack_with_reservation`] — so neither reads this law any
/// more and the clamp lost the argument that put it here. Censused before removal:
/// `git grep -n "dedicated_parse_stack_bytes()" -- rust/src` leaves nine hits, of
/// which five are comments and four are `assert!`/`eprintln!` MESSAGE arguments. Zero
/// test parameters.
///
/// ⛔⛔ **WHAT THIS MEANS FOR AN ACCEPT SET, IN BOTH DIRECTIONS — SAID HERE BECAUSE
/// `-0158` HAD TO CORRECT THE ONE-SIDED VERSION OF THIS VERY SENTENCE.** The accept
/// boundary is LINEAR in the reservation (18.82 nesting levels per MiB, flat to
/// 0.14 %), so with no upper clamp it is linear in HOST MEMORY over the whole range
/// above the floor. A bigger host accepts strictly deeper input — and therefore **the
/// same file can parse on one host and be refused on another, in EITHER direction
/// from wherever you measured**. A fleet that needs one accept set pins
/// `PGEN_PARSE_STACK_BYTES`.
///
/// ✅ **AND THE SAFETY MARGIN GROWS ABOVE THE REFERENCE RATHER THAN SHRINKING, WHICH
/// IS THE DIRECTION THAT MATTERS.** [`scale_sample_depth_to_reservation`] never scales
/// the first sample UP, so past the reference the sample stays at the parser's
/// compiled-in 4 096 frames while the budget keeps growing: `budget ÷ (4096 ×
/// B/frame)` is therefore LINEAR in the reservation there, where below the reference
/// it is invariant. On `.79`(a)'s binding cell (`verilog_2005`, debug, 29 031 B/frame)
/// that reads **2.12×** at the reference and **3.17×** at 384 MiB. ⇒ lifting the clamp
/// cannot make a host less safe than the reference already made it.
///
/// ⚠️ **THE BOUND MOVED, IT DID NOT DISAPPEAR — IT IS NOW ON THE READING.** With no
/// upper clamp this function is unbounded in a host-supplied quantity, so an absurd
/// physical-memory reading would become an absurd reservation. That is why
/// [`host_physical_memory_bytes`] now refuses an implausible reading instead of
/// passing it through; see its plausibility window and the measurement behind it.
///
/// ⇒ the law is live from the floor upward: below ~6 GiB the floor dominates, at
/// 16 GiB it reproduces the historic literal exactly, and above that it tracks the
/// host — which is the whole point.
pub fn derive_parse_stack_reservation(host_memory_bytes: usize) -> usize {
    // ⭐ `.87`(d) — ONE clamp, and it is the usability FLOOR. `.69`(a) wrote this as
    // max-then-min rather than `clamp` because `clamp` PANICS when `min > max`, and a
    // future edit to either constant must not turn a stack reservation — the one place
    // in this module that must never fail — into a runtime abort. Deleting the upper
    // clamp retires that hazard along with the bound: a lone `max` has no second
    // constant to disagree with.
    (host_memory_bytes / PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR)
        .max(MIN_DEDICATED_PARSE_STACK_BYTES)
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(a) — this host's physical memory in bytes, or
/// `None` when it cannot be read.
///
/// ⛔ **NOT REACHABLE FROM `std` ON ANY SUPPORTED TARGET**, which is why `.69`(c)
/// priced `libc` as a direct dependency (measured: zero new crates — it is already
/// in the normal graph through `rand`). macOS has no `/proc`, so the reading is
/// `sysctlbyname("hw.memsize")`; Linux's is
/// `sysconf(_SC_PHYS_PAGES) × sysconf(_SC_PAGESIZE)`.
///
/// ⚠️ **`hw.memsize` IS INSTALLED MEMORY, NOT AVAILABLE MEMORY**, and that is the
/// right quantity here: the reservation is a bound on what ONE parse may ever
/// commit over the life of a process, not a snapshot of what is free at spawn time.
/// A quantity that moved between two parses would make the accept set move with it.
///
/// ⛔⛔ **SINCE `ENGINE-UNIVERSAL-SERVICES.87`(d) AN IMPLAUSIBLE READING IS `None`,
/// AND THAT IS NOT TIDINESS — IT IS WHERE THE UPPER BOUND WENT.** While
/// [`derive_parse_stack_reservation`] capped at the reference, a nonsense reading was
/// harmless: it clamped. With the cap gone the derivation is unbounded in a
/// host-supplied quantity, so the bound has to live somewhere, and the honest place is
/// the READING — which already promises exactly this. The two existing rejections
/// (`rc != 0`, a short write, a zero reading) are documented as *"Both are 'unknown',
/// never a number"*; an 8-exabyte host is the same kind of unknown.
///
/// ⚠️ **A POLICY, NOT A PROOF — SAID PLAINLY, LIKE
/// [`PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR`] AND FOR THE SAME REASON.** It encodes a
/// judgement about the host population, and host populations move. What keeps it from
/// rotting silently is that its re-deriver is TRACKED, one command away:
/// `docs/tasks/artifacts/engine_universal_services/eus87d_uncapped_reservation/spawn_boundary_probe.rs`.
pub fn host_physical_memory_bytes() -> Option<usize> {
    plausible_host_memory(query_host_physical_memory()?)
}

/// The pure kernel of [`host_physical_memory_bytes`].
///
/// ⛔⛔ **SPLIT OUT FOR THE REASON [`derive_parse_stack_reservation`] AND
/// [`scale_sample_depth_to_reservation`] ARE, AND THE FIRST CUT PROVED THE POINT BY
/// GETTING IT WRONG.** The window was first applied inline against the live query, so the
/// only reading any test could exercise was this host's own — which is inside the window.
/// A test written against that form asserts the constants and the host, and **passes
/// unchanged when the window is deleted**: a control that cannot fail, which is precisely
/// what `.87`(e) was opened and withdrawn over. Taking the reading as an argument makes
/// every host size checkable in one process, so the mutation *"remove the window"* has
/// somewhere to go red.
fn plausible_host_memory(bytes: usize) -> Option<usize> {
    if bytes < MIN_PLAUSIBLE_HOST_MEMORY_BYTES || bytes > MAX_PLAUSIBLE_HOST_MEMORY_BYTES {
        // ⛔ `None`, never a clamped number. Clamping would invent a host size, and the
        // arm this falls into (`ReferenceFallback`) exists to say *we do not know*.
        return None;
    }
    Some(bytes)
}

/// `ENGINE-UNIVERSAL-SERVICES.87`(d) — the smallest physical-memory reading this module
/// will believe.
///
/// Below any host that can build this crate. A smaller reading is a broken query, not a
/// tiny machine, and a broken query must take the reference fallback rather than derive
/// a number from garbage. ⚠️ It costs such a host nothing: the reference is larger than
/// the share it would have derived anyway, and [`MIN_DEDICATED_PARSE_STACK_BYTES`]
/// would have floored it in any case.
pub const MIN_PLAUSIBLE_HOST_MEMORY_BYTES: usize = 512 * 1024 * 1024;

/// `ENGINE-UNIVERSAL-SERVICES.87`(d) — the largest physical-memory reading this module
/// will believe: **64 TiB**.
///
/// ⭐⭐ **DERIVED FROM A MEASURED ADDRESS-SPACE PROPERTY, NOT FROM "bigger than any
/// machine I can imagine"** — and the first cut of this constant was 1 PiB, chosen the
/// second way, and was WRONG. A thread stack is a virtual mapping, and the measured
/// single-spawn ceiling on this target is **2^46 = 64 TiB** exactly (bisected, not
/// sampled: 64.000 TiB spawns, 64.001 TiB does not). ⛔ More importantly, that budget is
/// SHARED and is not returned promptly on join — measured, a fresh process spawning
/// 16 TiB stacks succeeds seven times and fails on the eighth — so the real constraint
/// is `Σ live reservations < 2^46`, and the embedding API spawns **one thread per
/// parse**.
///
/// ⇒ the window's top is set by the concurrency it must leave room for. A 64 TiB
/// reading derives a **1 TiB** reservation, which fits **64 concurrent** maximally-deep
/// parses inside the budget. Measured for corroboration at realistic sizes: 128
/// concurrent live threads at 16 GiB each (2 TiB of address space) with no refusal, so
/// nothing near a real host comes close to this.
///
/// ⚠️ 64 TiB is also above every single-image machine shipping today, so no real host is
/// refused its share by this bound — but that coincidence is not the argument, and if
/// single-image machines grow past it, this constant is what has to be re-derived.
pub const MAX_PLAUSIBLE_HOST_MEMORY_BYTES: usize = 64 * 1024 * 1024 * 1024 * 1024;

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn query_host_physical_memory() -> Option<usize> {
    let mut bytes: u64 = 0;
    let mut len = std::mem::size_of::<u64>();
    // SAFETY: `sysctlbyname` writes at most `*oldlenp` bytes into `oldp`. `oldp` points at
    // a live, initialised `u64` and `*oldlenp` is exactly its size, so the write cannot
    // overrun. `newp` is null with `newlen` 0 — the documented read-only form, which
    // cannot mutate the sysctl. The name is a NUL-terminated C string literal.
    let rc = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut bytes).cast::<libc::c_void>(),
            &raw mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    // A short write would mean the kernel returned a different type than documented; a
    // zero reading would mean a host with no memory. Both are "unknown", never a number.
    if rc != 0 || len != std::mem::size_of::<u64>() || bytes == 0 {
        return None;
    }
    usize::try_from(bytes).ok()
}

#[cfg(target_os = "linux")]
fn query_host_physical_memory() -> Option<usize> {
    // SAFETY: `sysconf` takes an integer name and returns a `long`. It has no pointer
    // arguments and no memory effects, so there is nothing for this call to invalidate.
    // A return of -1 means the name is not supported on this host.
    let pages = unsafe { libc::sysconf(libc::_SC_PHYS_PAGES) };
    // SAFETY: as above.
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if pages <= 0 || page_size <= 0 {
        return None;
    }
    // `checked_mul` rather than `*`: the product is a host-supplied quantity and this
    // module must not panic while sizing a stack.
    usize::try_from(pages)
        .ok()?
        .checked_mul(usize::try_from(page_size).ok()?)
}

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
fn query_host_physical_memory() -> Option<usize> {
    // ⛔ An unsupported target reports UNKNOWN and takes the reference reservation.
    // Guessing a memory size for a host whose interface this module has never been
    // compiled against is the literal `.69`(a) exists to delete, wearing a `cfg`.
    None
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(a) — the resolved reservation together with WHERE
/// IT CAME FROM, resolved once per process.
///
/// [`dedicated_parse_stack_bytes`] is the number alone, kept as the hot accessor
/// every caller already uses; this is the same answer with its provenance attached,
/// for the surfaces that must report it (`parseability_probe --stack-reservation`)
/// and for the tests that must distinguish the three arms.
pub fn resolved_parse_stack_reservation() -> (usize, ParseStackReservationSource) {
    static RESOLVED: std::sync::OnceLock<(usize, ParseStackReservationSource)> =
        std::sync::OnceLock::new();
    *RESOLVED.get_or_init(|| match std::env::var("PGEN_PARSE_STACK_BYTES") {
        Ok(raw) => match raw.trim().parse::<usize>() {
            Ok(bytes) => (
                bytes.max(MIN_DEDICATED_PARSE_STACK_BYTES),
                ParseStackReservationSource::OperatorOverride,
            ),
            // ⛔ An unparseable override is NOT an operator statement, so it must not be
            // reported as one; it falls through to the derived default exactly as the
            // pre-`.69`(a) code fell through to the literal.
            Err(_) => derived_reservation(),
        },
        Err(_) => derived_reservation(),
    })
}

fn derived_reservation() -> (usize, ParseStackReservationSource) {
    match host_physical_memory_bytes() {
        Some(host_memory_bytes) => (
            derive_parse_stack_reservation(host_memory_bytes),
            ParseStackReservationSource::HostMemoryDerived { host_memory_bytes },
        ),
        None => (
            DEDICATED_PARSE_STACK_BYTES,
            ParseStackReservationSource::ReferenceFallback,
        ),
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.65` — the reservation actually used for dedicated
/// parse threads.
///
/// ⭐ **SINCE `.69`(a) THIS IS A DERIVED HOST QUANTITY, NOT A LITERAL.** The
/// resolution order is: the operator's `PGEN_PARSE_STACK_BYTES`, else
/// [`derive_parse_stack_reservation`] of this host's physical memory, else — only
/// when the host cannot be read — the fixed [`DEDICATED_PARSE_STACK_BYTES`]
/// reference. [`resolved_parse_stack_reservation`] returns the same number with its
/// provenance attached.
///
/// ⛔ **WHY THIS IS A KNOB AND NOT A CONSTANT.** Since `.65` the recursion
/// ceiling is derived from the stack a parse really owns, so THIS number — not
/// a frame count — is what a host spends to accept deeper input. The director's
/// capability mandate makes the host's own RAM the legitimate bound
/// (*"the only obvious limit shall be the host RAM and disk allowance"*), and a
/// host cannot express its allowance to a compiled-in literal. It is also what
/// makes the ceiling FALSIFIABLE: halve the reservation and the measured
/// accept boundary must halve with it, which is the control that separates
/// "derived from the stack" from "a bigger number than before".
///
/// Resolved once per process. ⛔ **`.69`(a) CORRECTED THIS PARAGRAPH, WHICH HAD
/// DESCRIBED TWO DIFFERENT FALLBACKS AS ONE.** An UNPARSEABLE override is not an
/// operator statement at all, so it is discarded and the DERIVED default stands
/// (before `.69`(a): the literal stood). A PARSEABLE but too-small override IS an
/// operator statement and is honoured, raised to
/// [`MIN_DEDICATED_PARSE_STACK_BYTES`]. Neither case fails the parse — a stack
/// reservation is not a place to turn a typo into an outage.
pub fn dedicated_parse_stack_bytes() -> usize {
    resolved_parse_stack_reservation().0
}

/// `ENGINE-UNIVERSAL-SERVICES.79` — the depth at which a parse running on THIS
/// THREAD takes its FIRST stack measurement, given the depth the generated parser
/// was built to ask at.
///
/// ⛔ **WHY THIS EXISTS: A FRAME COUNT AND A BYTE COUNT WERE FREE TO MOVE
/// INDEPENDENTLY, AND THE PROCESS DIED IN THE GAP.** A generated parser asks the
/// host stack a question at a compiled-in depth
/// (`GENERATED_RECURSION_GUARD_STACK_PROBE_FLOOR` — 4 096 frames, baked into all
/// eleven artifacts). Reaching that depth costs real stack, and how much is a
/// property of the family, the profile and the build mode. Nothing connected the
/// two except [`MIN_DEDICATED_PARSE_STACK_BYTES`]'s comment, which encoded ONE
/// per-frame cost measured ONCE, for ONE family, in 2026-07. The cost moved; the
/// constant did not; and at the documented floor a 642-byte SystemVerilog file
/// hard-aborted the process (`rc 134`, 0.5 s) because the stack ran out between
/// 3 550 and 4 034 frames while the guard's first question was at 4 096.
///
/// ⭐⭐ **THE FIX IS A PROPERTY, NOT A BIGGER NUMBER.** Per-frame stack cost does
/// not depend on the reservation, so
///
/// * the depth the reservation can really carry — `budget / bytes_per_frame`,
///   where `budget` is a fixed share of the reservation — is LINEAR in it, and
/// * the depth of the first sample, as computed here, is LINEAR in it too.
///
/// Their RATIO is therefore INVARIANT in the reservation. ⇒ **a first sample that
/// is reachable at the default reservation is reachable at every smaller one**,
/// for every family, every profile and both build modes, with no per-frame
/// constant anywhere in the derivation. That is the guarantee the byte floor was
/// asked for and could not give.
///
/// ⚠️ **WHAT IT DOES NOT CLAIM, stated rather than implied.** It makes the margin
/// INVARIANT; it does not itself measure the margin — the census does.
///
/// ✅ **AND THE CENSUS HAS RUN** (`.79`(a) slice 1, `-0145`; this comment previously
/// said the margin was measured "on SystemVerilog and on no other family", which the
/// census superseded). Debug, 9 of 11 cells: per-frame cost spans **1 961 B**
/// (`rtl_const_expr`) to **29 046 B** (`verilog_2005`), a **≈15×** spread, so no single
/// byte floor could have served them all. The margin at the 256 MiB reference —
/// `budget ÷ (4 096 × B/frame)` — is **2.12×** at its tightest (`verilog_2005`),
/// 2.4–2.5× for the other SystemVerilog profiles, and 11.7×–31.3× for every
/// non-SystemVerilog family measured: **SystemVerilog is the binding case by ~5.5×**.
/// The earlier worry that a family might exceed **60 KiB** per debug frame (61 440 B,
/// exactly `budget ÷ 4 096`) is answered — the worst measured is 29 046 B.
/// ⚠️ Read them at ±5 %: four `sv_2017` readings span 24 559–25 878 with the depth the
/// refusal lands at.
///
/// ✅ **AND THE RELEASE HALF TOO** (`.79`(a) slice 2b, `-0151`, same 96 MiB floor):
/// `verilog_2005` **3 709 B/frame** ⇒ margin **16.57×**, `sv_2023` 3 051 ⇒ 20.14×,
/// `sv_2017` 3 043 ⇒ 20.19×, `systemverilog_preprocessor` 507 ⇒ 121.18×. ⇒ **the DEBUG
/// build is the binding case by 7.83×**, and **SystemVerilog is the binding family in
/// BOTH build modes**. ⛔ The build-mode ratio is NOT one constant — the three
/// SystemVerilog profiles agree to 1.042× (7.83–8.16×) while
/// `systemverilog_preprocessor` reads 10.33× — so a release cost cannot be derived from
/// a debug one. ⭐ Release `sv_2017` lands 0.9–1.3 % from the 3 071–3 083 `.69`(d)
/// measured on a different harness, SHAPE and reservation.
/// ⚠️ Nine of twenty-two cells stay unmeasured, each naming its reason: `vhdl` and the
/// cheap-frame families in release are bounded by cost (a cell is reached at
/// `budget / bytes_per_frame` frames and crossing is Θ(depth²) — `.68`; one release
/// attempt cost 1.17 GB peak RSS on an 8 KB input — `.84`), and `regex` by `.82`.
///
/// ⭐ Per-frame census anchor: `debug 2.12x @ systemverilog/verilog_2005 · spread 14.81x · separation 5.55x · release 16.57x @ systemverilog/verilog_2005 · debug/release 7.83x @ systemverilog/verilog_2005 · measured 3d292d1a5 2026-08-30 (debug) / d5dc08fb1 2026-08-31 (release)`
/// (`PER-FRAME-CENSUS-CURRENCY`, `.83` — this comment, the book, the SystemVerilog
/// contract and the knowledge card are held to one derivation of the tracked census
/// on every commit.)
///
/// ⛔ **IT ONLY EVER SCALES DOWN.** A reservation above the default returns the
/// requested depth unchanged: raising the first sample raises the depth a parse
/// descends before anything checks, which is the one direction that can make a
/// host less safe than it is today.
///
/// ⛔⛔ **AND IT APPLIES ONLY TO A THREAD THIS MODULE CREATED — a correction, and
/// the first cut got it wrong** (`-0144`). The law reads THIS THREAD's recorded
/// extent, not the process-global reservation, because
/// `PGEN_PARSE_STACK_BYTES` describes the threads this module creates and nothing
/// else. A parse on any other thread keeps the depth its parser asked for, which
/// is both the pre-`.79` behaviour and the only honest answer: the process cannot
/// know that thread's stack size ([`StackProbeRefusal::ExtentUnknown`]).
/// The first cut scaled by the global, and the regex family — which runs on its
/// own long-lived 64 MiB worker — measurably lost accept-set at a reduced
/// reservation because of it.
pub fn first_stack_sample_depth(requested_depth: usize) -> usize {
    // ⛔⛔ **THE RESERVATION ONLY DESCRIBES A THREAD THIS MODULE CREATED, AND THE
    // FIRST CUT OF THIS FUNCTION FORGOT THAT** (`.79`(b)(c) correction, `-0144`).
    // It read the PROCESS-GLOBAL `dedicated_parse_stack_bytes()`, so lowering
    // `PGEN_PARSE_STACK_BYTES` also lowered the hard ceiling kept by threads the
    // reservation has nothing to do with — measured, the regex family runs on its
    // own long-lived 64 MiB worker (`embedding_api::generated_regex_worker`) and
    // 400 nested groups went from ACCEPT to a 1 536-frame refusal at a 96 MiB
    // reservation, an accept-set narrowing on a shipping family.
    //
    // Reading THIS THREAD's recorded extent instead is both correct and stronger:
    // a thread whose reservation is unknown keeps the depth its parser asked for
    // — exactly the pre-`.79` behaviour — and a dedicated parse thread is scaled
    // against the reservation it was really created with rather than against a
    // process-wide guess.
    match current_parse_stack_extent() {
        Some((_, reservation)) => scale_sample_depth_to_reservation(requested_depth, reservation),
        None => requested_depth,
    }
}

/// The pure kernel of [`first_stack_sample_depth`].
///
/// Split out because the resolved reservation is a process-wide `OnceLock`: a test
/// that read it could pin the law at exactly one reservation and never at a second
/// one, which is the only interesting case. Taking the reservation as an argument
/// makes the law checkable at every value in one process.
fn scale_sample_depth_to_reservation(requested_depth: usize, reservation: usize) -> usize {
    // ⛔⛔ **THE ANCHOR IS THE COMPILE-TIME REFERENCE, NEVER THE RESOLVED DEFAULT**
    // (`ENGINE-UNIVERSAL-SERVICES.69`(a)). Since `.69`(a) the resolved default is a
    // function of host memory; if this anchor tracked it, a host that derives the
    // FLOOR would satisfy `reservation >= reference`, take the identity branch, and
    // sample at the full 4 096 frames on a 96 MiB reservation — the `rc 134` `.79`
    // measured. The reference is fixed precisely so a smaller reservation is always
    // a smaller SHARE.
    scale_sample_depth_against_reference(requested_depth, reservation, DEDICATED_PARSE_STACK_BYTES)
}

/// The pure kernel of [`scale_sample_depth_to_reservation`], with the ANCHOR taken as
/// an argument.
///
/// ⛔⛔ **THIS PARAMETER EXISTS BECAUSE A RED CONTROL WITHOUT IT WAS MEASURED GREEN**
/// (`ENGINE-UNIVERSAL-SERVICES.69`(a) slice 2). The lock that says *"the anchor must
/// not track the derived default"* was first written against the wrapper, and its
/// mutation — anchor := `dedicated_parse_stack_bytes()` — did not fail: on this
/// 24 GiB host `.69`(a)'s upper clamp makes the derived default EXACTLY
/// [`DEDICATED_PARSE_STACK_BYTES`], so the two candidate anchors are numerically
/// identical and the mutation is a no-op. The defect is only observable on a host in
/// the 6–16 GiB derived band, i.e. the test was a function of the machine it ran on.
///
/// Taking the anchor as an argument makes BOTH forms — the split one and the
/// collapsed one — executable in one process on ANY host, which is the same move
/// `scale_sample_depth_to_reservation` already made for the reservation and for the
/// same reason: *a law that can only be checked at one value is a law checked once.*
fn scale_sample_depth_against_reference(
    requested_depth: usize,
    reservation: usize,
    reference: usize,
) -> usize {
    if reservation >= reference {
        return requested_depth;
    }
    // 128-bit intermediate: `requested_depth` is a caller-supplied frame count and
    // nothing here bounds the product. The branch above makes the quotient
    // ≤ `requested_depth`, so the narrowing cast cannot truncate.
    let scaled = (requested_depth as u128 * reservation as u128) / reference as u128;
    // A guard whose sample depth is 0 refuses at depth 0 with
    // `StackProbeRefusal::FrameCostUnmeasurable` and can never advance, so the law
    // floors at one frame — but only for a caller that asked for at least one.
    // A caller asking for 0 is asking for no parsing at all and keeps that answer.
    (scaled as usize).max(requested_depth.min(1))
}

thread_local! {
    // True on threads created by this module (and only those), so nested
    // boundary crossings run inline instead of spawning again.
    static ON_DEDICATED_PARSE_STACK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };

    // `ENGINE-UNIVERSAL-SERVICES.65` — the dedicated parse thread's stack
    // extent as `(base_address, reserved_bytes)`, recorded once at thread
    // entry, and for the length of one call on a host's thread whose size the
    // system told (`run_where_the_stack_suffices`, `.152`). `None` on every
    // other thread this module did not create, which is the
    // whole point: a caller that cannot prove how much stack it owns must not
    // be told a number.
    static PARSE_STACK_EXTENT: std::cell::Cell<Option<(usize, usize)>> =
        const { std::cell::Cell::new(None) };
}

/// `ENGINE-UNIVERSAL-SERVICES.65` — the calling frame's approximate stack
/// address.
///
/// The address of a local is inside the frame the call is inlined into, so the
/// difference between this and the thread's recorded base is the stack the
/// thread has actually consumed. `black_box` keeps the compiler from reasoning
/// the anchor away; the value is an approximation by construction (the
/// optimizer places frame slots as it likes), which is why every consumer
/// spends it against a reserve rather than to the last byte.
///
/// ⛔ Callers must treat a value that does not decrease with depth as
/// "unknown", not as zero usage: stack growth direction is a target property,
/// and every currently supported target grows down.
#[inline(always)]
pub fn approximate_stack_pointer() -> usize {
    let anchor = 0u8;
    std::hint::black_box(&anchor) as *const u8 as usize
}

/// `ENGINE-UNIVERSAL-SERVICES.65` — how far ABOVE the recorded anchor the
/// thread's true stack top may sit.
///
/// ⛔ **MEASURED, not assumed — and the assumption it replaces was wrong.**
/// [`approximate_stack_pointer`] returns the address of a local, and the
/// compiler places frame slots in whatever order it likes, so the anchor taken
/// at thread entry is a slot INSIDE that frame rather than the frame's top. A
/// probe taken from a shallower position in the same frame can therefore sit
/// ABOVE the recorded base: the first version of this module's own test read
/// `here = base + 176` and failed, which is how the error was found rather than
/// shipped.
///
/// Padding the recorded base upward makes the derived usage an OVER-estimate by
/// at most this much, which is the safe direction (the guard fires marginally
/// early rather than marginally late) and removes the only case in which a
/// shallow probe could read as "direction unknown". One thread-entry frame is
/// orders of magnitude smaller than this pad, and the pad itself is negligible
/// against the reservation it is subtracted from.
const STACK_BASE_ANCHOR_PAD_BYTES: usize = 64 * 1024;

/// `ENGINE-UNIVERSAL-SERVICES.65` — the current thread's parse-stack extent as
/// `(base_address, reserved_bytes)`, or `None` when this thread's stack size is
/// not knowable.
///
/// This is the HOST-derived quantity that replaced the compiled-in recursion
/// ceiling. A generated parser's guard asks how much stack is really left
/// rather than how many frames a developer once typed
/// (`ast_pipeline::RecursionGuard::extend_depth_probe`); off a dedicated parse
/// thread the answer is `None` and the guard keeps its conservative compiled
/// floor, because guessing an unknown thread's stack size is exactly the
/// literal this leaf exists to delete.
pub fn current_parse_stack_extent() -> Option<(usize, usize)> {
    PARSE_STACK_EXTENT.with(|cell| cell.get())
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(d) — WHY the depth probe refused to move the
/// recursion ceiling out.
///
/// The probe answers every unknown by REFUSING, which is the right safety
/// posture (a stack overflow aborts the embedder; a refusal only rejects an
/// input) — but it makes five very different situations indistinguishable from
/// outside. Four are statements about what this process could not LEARN; only
/// [`StackProbeRefusal::BudgetExhausted`] is the host stack actually being
/// spent. The frame count a rejection already carries
/// (`RecursionGuard::last_ceiling_depth`) is the same number in all five, so
/// before this enum an operator could not tell *"this input is too deep for
/// this host"* from *"this parse ran on a thread whose stack size we do not
/// know"*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackProbeRefusal {
    /// No recorded extent — a thread this module did not create, so the process
    /// cannot know how much stack it owns and the compiled sample floor stands.
    /// ⛔ Nothing about bytes is knowable here: every byte field of the
    /// observation is `0` meaning NOT MEASURED, never "measured as zero".
    ExtentUnknown,
    /// The probe address was not below the recorded base, so either the stack
    /// does not grow downward on this target or the guard travelled to another
    /// thread. The reservation is known; the spend is not.
    DirectionUnknown,
    /// Under one byte spent per live frame, so the per-frame cost is not
    /// honestly divisible and extending the ceiling would be extending it off a
    /// rounding error. ⚠️ The SPEND is real here — it is the per-frame QUOTIENT
    /// that is not, which is why [`StackProbeObservation::spend_is_measured`]
    /// still answers `true`.
    FrameCostUnmeasurable,
    /// ⭐ The ONLY refusal that is a fact about the STACK rather than about this
    /// process's knowledge: the spendable budget is used up. This is the
    /// measurement `.69` was opened for — [`StackProbeObservation::used_bytes`]
    /// against [`StackProbeObservation::budget_bytes`] is how tightly the
    /// derived ceiling really tracks the reservation, and it replaces the
    /// `reservation ÷ frames` arithmetic `.71` could only publish as an UPPER
    /// BOUND.
    BudgetExhausted,
    /// Headroom is left but will not pay for one whole frame at the measured
    /// per-frame cost.
    NoFrameAffordable,
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(d) — the depth probe's own reading at the
/// moment it refused.
///
/// ⛔ **A ZERO BYTE FIELD MEANS NOT MEASURED.** Which fields carry a real
/// measurement is a function of [`Self::cause`] and of nothing else: the probe
/// refuses at the first thing it cannot establish, so a later quantity was
/// never computed rather than computed as zero. [`Self::spend_is_measured`]
/// answers the only question most consumers have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackProbeObservation {
    /// Which of the five refusals fired.
    pub cause: StackProbeRefusal,
    /// The live frame depth the probe was asked about.
    pub depth: usize,
    /// Stack bytes spent from the thread's recorded base. NOT MEASURED (`0`)
    /// for [`StackProbeRefusal::ExtentUnknown`] and
    /// [`StackProbeRefusal::DirectionUnknown`].
    pub used_bytes: usize,
    /// The thread's whole reservation. NOT MEASURED (`0`) only for
    /// [`StackProbeRefusal::ExtentUnknown`].
    pub reservation_bytes: usize,
    /// The share of the reservation the probe is willing to spend
    /// (`reservation − reservation / STACK_HEADROOM_RESERVE_DIVISOR`). NOT
    /// MEASURED (`0`) until the spend itself is measurable.
    pub budget_bytes: usize,
    /// `used_bytes / depth` — the per-frame cost MEASURED for this parse rather
    /// than read from a table. NOT MEASURED (`0`) until the spend is
    /// measurable.
    pub bytes_per_frame: usize,
}

impl StackProbeObservation {
    /// True when [`Self::used_bytes`] is a real measurement of this thread's
    /// stack rather than a not-measured `0`.
    pub fn spend_is_measured(&self) -> bool {
        !matches!(
            self.cause,
            StackProbeRefusal::ExtentUnknown | StackProbeRefusal::DirectionUnknown
        )
    }
}

thread_local! {
    // `ENGINE-UNIVERSAL-SERVICES.69`(d) — the most recent refusal observed on
    // THIS thread. Written only from the guard's `#[cold]` probe.
    static LAST_STACK_PROBE_REFUSAL: std::cell::Cell<Option<StackProbeObservation>> =
        const { std::cell::Cell::new(None) };
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(d) — the depth probe's reading at its most
/// recent refusal on this thread, or `None` when it has not refused.
///
/// ⛔ **WHY A THREAD-LOCAL AND NOT A FIELD ON THE GUARD.** The reading is
/// produced by `RecursionGuard`, which is owned by the generated parser, which
/// the parse adapters never hand back (`parse_sample_detail_*` return
/// `Result<()>`). Reaching a guard field would mean changing every family's
/// adapter signature — i.e. CODEGEN, and a regeneration of all 11 parsers for a
/// diagnostic. A thread-local is readable by anything on the parse thread and
/// costs the accept path nothing, so this whole instrument lands as ZERO
/// generated bytes.
///
/// ⚠️ Carried across the [`run_on_dedicated_parse_stack`] join, so an embedder
/// reads its own parse's reading even though the parse ran on a thread that no
/// longer exists.
pub fn last_stack_probe_refusal() -> Option<StackProbeObservation> {
    LAST_STACK_PROBE_REFUSAL.with(|cell| cell.get())
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(d) — forget this thread's last refusal.
///
/// A consumer that wants a PER-PARSE reading rather than a per-thread one calls
/// this before the parse: the record is a lifetime latch otherwise, which is
/// exactly the staleness `.61`(a) had to fix for the ceiling-contact counter by
/// snapshotting it at parse entry.
pub fn clear_last_stack_probe_refusal() {
    set_last_stack_probe_refusal(None);
}

/// `ENGINE-UNIVERSAL-SERVICES.69`(d) — record a refusal. Called only from the
/// guard's `#[cold]` depth probe, so the accept path never reaches it.
pub(crate) fn record_stack_probe_refusal(observation: StackProbeObservation) {
    set_last_stack_probe_refusal(Some(observation));
}

fn set_last_stack_probe_refusal(observation: Option<StackProbeObservation>) {
    LAST_STACK_PROBE_REFUSAL.with(|cell| cell.set(observation));
}

/// Why a dedicated-stack run did not return a value.
pub enum DedicatedParseStackError {
    /// The OS refused the thread spawn (the 256 MiB reservation is virtual,
    /// so this is effectively thread-exhaustion only).
    Spawn(std::io::Error),
    /// The job panicked. The payload is the original panic value so callers
    /// can either `resume_unwind` it (CLI semantics — identical crash
    /// surface to running inline) or convert it to a structured diagnostic
    /// (embedding semantics — a host process must never be aborted by a
    /// parser bug).
    Panic(Box<dyn std::any::Any + Send + 'static>),
}

/// Runs `f` with [`dedicated_parse_stack_bytes`] of stack guaranteed.
///
/// Already-on-a-dedicated-stack callers run inline (no nested spawn); all
/// others pay one thread spawn+join (~50–100 µs). Panics inside `f` are
/// captured as [`DedicatedParseStackError::Panic`] in both paths, so the
/// two routes are behaviorally identical.
pub fn run_on_dedicated_parse_stack<T, F>(
    thread_name: &str,
    f: F,
) -> Result<T, DedicatedParseStackError>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    run_on_dedicated_parse_stack_with_reservation(thread_name, dedicated_parse_stack_bytes(), f)
}

/// `ENGINE-UNIVERSAL-SERVICES.87`(b)(c) — run `f` on a dedicated parse stack of an
/// EXPLICITLY NAMED size, instead of whatever this process resolved.
///
/// ⛔⛔ **WHY THIS EXISTS: A TEST THAT MEASURES A CEILING MUST CONTROL THE QUANTITY
/// THE CEILING IS DERIVED FROM, AND THREE OF THEM DID NOT.** Since `.65` the recursion
/// ceiling is `budget ÷ bytes_per_frame` frames, so it is a function of the
/// reservation; since `.69`(a) the reservation is a function of the HOST's physical
/// memory. Any test reading [`dedicated_parse_stack_bytes`] therefore has a host in
/// its denominator, which shows up two ways, both measured:
///
/// * **coverage** — `stack_probe_names_the_terminal_refusal_after_a_real_spend` skips
///   its whole body when `budget/2 + budget/8` exceeds its 200 MiB safe-burn cap, i.e.
///   at any reservation above ≈341 MiB. It stays GREEN while testing nothing.
/// * **cost** — the `.78` ceiling ladder doubles its nesting depth until the ceiling
///   refuses, and crossing cost is Θ(depth²) (`.68`) while the crossing depth is
///   LINEAR in the reservation. A bigger host does not merely run the ladder, it runs
///   a quadratically dearer one.
///
/// ⭐⭐ **AND THE MECHANISM COSTS NOTHING, BECAUSE THE MODULE ALREADY HAD IT.** A
/// caller already on a dedicated parse stack runs INLINE (the re-entrancy contract
/// above), and the inline path deliberately does not touch [`PARSE_STACK_EXTENT`] —
/// so a nested `run_on_dedicated_parse_stack`, including one made from inside the
/// embedding API, inherits the OUTER thread's recorded extent. Wrapping a ladder in
/// one pinned call therefore pins the ceiling for every parse inside it, with no
/// change to any public parse entry point, no reservation threaded through the
/// embedding API, and ZERO generated bytes.
///
/// ⭐ **PINNING SMALL IS ALSO PINNING CHEAP.** Because crossing cost is Θ(depth²) and
/// depth is linear in the reservation, a ladder pinned at the 96 MiB floor pays
/// ≈(96/256)² ≈ **0.14×** what it pays at the 256 MiB reference. Controlling the
/// variable makes the test both host-independent and faster, which is why this is not
/// a tax paid for rigour.
///
/// ⚠️ The value is used verbatim — no floor is applied. A caller naming a size is
/// making a statement, exactly as an operator's `PGEN_PARSE_STACK_BYTES` is; the
/// usability floor exists to protect a host that named NOTHING.
pub fn run_on_dedicated_parse_stack_with_reservation<T, F>(
    thread_name: &str,
    reservation_bytes: usize,
    f: F,
) -> Result<T, DedicatedParseStackError>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    if ON_DEDICATED_PARSE_STACK.with(|c| c.get()) {
        // AssertUnwindSafe: `f` is moved in and its result is discarded on
        // panic, so no broken invariant can be observed afterwards — the
        // same justification as the thread-boundary catch below (a thread
        // join IS a catch_unwind).
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .map_err(DedicatedParseStackError::Panic);
    }
    let handle = std::thread::Builder::new()
        .name(thread_name.to_string())
        .stack_size(reservation_bytes)
        .spawn(move || {
            ON_DEDICATED_PARSE_STACK.with(|c| c.set(true));
            // `ENGINE-UNIVERSAL-SERVICES.65` — record the extent at the
            // shallowest point of the thread, so every later depth probe
            // measures consumption from the true top of the reservation.
            // ⭐ `.87`(b): the recorded extent is the size this thread was really
            // CREATED with, never the process-wide resolution — those differ
            // whenever a caller pinned one, and the guard must derive its ceiling
            // from the stack it actually owns.
            PARSE_STACK_EXTENT.with(|c| {
                c.set(Some((
                    approximate_stack_pointer() + STACK_BASE_ANCHOR_PAD_BYTES,
                    reservation_bytes,
                )))
            });
            let value = f();
            // `ENGINE-UNIVERSAL-SERVICES.69`(d) — carry the depth probe's
            // reading back across the join. The parse thread is the ONLY one
            // that can observe a refusal and its thread-local dies with it, so
            // without this the embedding path could never see the byte quantity
            // the CLI path reports. The child's reading REPLACES the caller's
            // (including with `None`), so the record always describes the parse
            // that just ran rather than latching an older one.
            (value, last_stack_probe_refusal())
        })
        .map_err(DedicatedParseStackError::Spawn)?;
    let (value, observed) = handle.join().map_err(DedicatedParseStackError::Panic)?;
    set_last_stack_probe_refusal(observed);
    Ok(value)
}

/// `ENGINE-UNIVERSAL-SERVICES.152` — the bytes of stack the calling thread still has below the caller's frame, or
/// `None` where nobody can say.
///
/// On a thread with a recorded extent this is arithmetic. On any other it is the operating system's own answer for
/// the calling thread (macOS and Linux), asked once per thread. An unknown is never a licence: a caller that reads
/// `None` takes a stack of its own.
pub fn calling_thread_stack_left() -> Option<usize> {
    let here = approximate_stack_pointer();
    if let Some((base, reservation)) = current_parse_stack_extent() {
        return Some(reservation.saturating_sub(base.checked_sub(here)?));
    }
    thread_local! {
        static LOWEST_STACK_ADDRESS: std::cell::OnceCell<Option<usize>> = const { std::cell::OnceCell::new() };
    }
    let lowest = LOWEST_STACK_ADDRESS.with(|cell| *cell.get_or_init(query_lowest_stack_address))?;
    here.checked_sub(lowest)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn query_lowest_stack_address() -> Option<usize> {
    // SAFETY: both functions read facts of the calling thread, which is alive, through its own handle; neither
    // takes another pointer nor writes memory. The address is the stack's HIGH end on these targets.
    let (high, size) = unsafe {
        let thread = libc::pthread_self();
        (libc::pthread_get_stackaddr_np(thread) as usize, libc::pthread_get_stacksize_np(thread))
    };
    if high == 0 || size == 0 { None } else { high.checked_sub(size) }
}

#[cfg(target_os = "linux")]
fn query_lowest_stack_address() -> Option<usize> {
    // SAFETY: `pthread_getattr_np` initialises the attribute object it is given when it returns 0, and only then
    // is the object read and destroyed. The three out-parameters are live locals. The address is the LOW end; the
    // guard area may lie inside the reported size (glibc before 2.27), so it is never counted as usable.
    unsafe {
        let mut attributes = std::mem::MaybeUninit::<libc::pthread_attr_t>::uninit();
        if libc::pthread_getattr_np(libc::pthread_self(), attributes.as_mut_ptr()) != 0 {
            return None;
        }
        let mut attributes = attributes.assume_init();
        let (mut low, mut size, mut guard) = (std::ptr::null_mut::<libc::c_void>(), 0usize, 0usize);
        let stack = libc::pthread_attr_getstack(&raw const attributes, &raw mut low, &raw mut size);
        let guarded = libc::pthread_attr_getguardsize(&raw const attributes, &raw mut guard);
        libc::pthread_attr_destroy(&raw mut attributes);
        if stack != 0 || guarded != 0 || low.is_null() || size == 0 {
            return None;
        }
        (low as usize).checked_add(guard)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
fn query_lowest_stack_address() -> Option<usize> {
    None
}

/// `ENGINE-UNIVERSAL-SERVICES.152` — run `f` on the calling thread when that thread has `needed_bytes` of stack left,
/// and on a dedicated parse stack of `reservation_bytes` otherwise.
///
/// A thread for every call costs a stack mapping, which a family with many small inputs must not pay; a stack that is
/// too small ends the host process. So the caller names what the work needs, and the choice rests on what is left. On
/// the calling thread the extent is recorded for the length of the call: the recursion guard then measures this stack
/// as it measures a dedicated one, and a need that was named too small ends in a diagnosed refusal, not in an overflow.
pub fn run_where_the_stack_suffices<T, F>(
    thread_name: &str,
    needed_bytes: usize,
    reservation_bytes: usize,
    f: F,
) -> Result<T, DedicatedParseStackError>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    match calling_thread_stack_left() {
        Some(left) if left >= needed_bytes => run_on_the_calling_thread(left, f),
        _ => run_on_dedicated_parse_stack_with_reservation(thread_name, reservation_bytes, f),
    }
}

/// The calling-thread route of [`run_where_the_stack_suffices`] and [`run_scoped_where_the_stack_suffices`]: the
/// extent is recorded for the length of the call, `left` bytes from here, and a panic is reported, not passed on.
fn run_on_the_calling_thread<T, F>(left: usize, f: F) -> Result<T, DedicatedParseStackError>
where
    F: FnOnce() -> T,
{
    struct Recorded(Option<(usize, usize)>);
    impl Drop for Recorded {
        fn drop(&mut self) {
            PARSE_STACK_EXTENT.with(|c| c.set(self.0));
        }
    }
    let restored = Recorded(current_parse_stack_extent());
    if restored.0.is_none() {
        // The pad of a dedicated thread (64 KiB) would spend a small stack before the parse has begun. Every probe
        // of the guard stands in a deeper frame than this one, so what can lie above the anchor is this frame alone.
        const CALLER_ANCHOR_PAD_BYTES: usize = 1024;
        PARSE_STACK_EXTENT.with(|c| c.set(Some((approximate_stack_pointer() + CALLER_ANCHOR_PAD_BYTES, left))));
    }
    // As on the dedicated routes: a panic is the callee's failure, reported and not passed through the host.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(DedicatedParseStackError::Panic)
}

/// `ENGINE-UNIVERSAL-SERVICES.187` — [`run_where_the_stack_suffices`] for work that borrows from its caller.
///
/// The same choice on the same quantities: the calling thread when it has `needed_bytes` of stack left, a thread
/// already on a dedicated parse stack inline, and otherwise a thread of `reservation_bytes` that the caller's borrows
/// outlive (`std::thread::scope`), so the work need not own what it reads. Every route records the extent and reports
/// a panic as the `'static` routes do, and the depth probe's reading comes back across the join.
pub fn run_scoped_where_the_stack_suffices<'env, T, F>(
    thread_name: &str,
    needed_bytes: usize,
    reservation_bytes: usize,
    f: F,
) -> Result<T, DedicatedParseStackError>
where
    T: Send + 'env,
    F: FnOnce() -> T + Send + 'env,
{
    if let Some(left) = calling_thread_stack_left().filter(|left| *left >= needed_bytes) {
        return run_on_the_calling_thread(left, f);
    }
    if ON_DEDICATED_PARSE_STACK.with(|c| c.get()) {
        // As `run_on_dedicated_parse_stack_with_reservation`: no nested spawn from a dedicated stack.
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(DedicatedParseStackError::Panic);
    }
    std::thread::scope(|scope| {
        let handle = std::thread::Builder::new()
            .name(thread_name.to_string())
            .stack_size(reservation_bytes)
            .spawn_scoped(scope, move || {
                ON_DEDICATED_PARSE_STACK.with(|c| c.set(true));
                PARSE_STACK_EXTENT.with(|c| {
                    c.set(Some((approximate_stack_pointer() + STACK_BASE_ANCHOR_PAD_BYTES, reservation_bytes)))
                });
                let value = f();
                (value, last_stack_probe_refusal())
            })
            .map_err(DedicatedParseStackError::Spawn)?;
        let (value, observed) = handle.join().map_err(DedicatedParseStackError::Panic)?;
        set_last_stack_probe_refusal(observed);
        Ok(value)
    })
}

/// CLI-main wrapper: runs `f` on a dedicated parse stack and preserves CLI
/// crash semantics exactly — a panic in the body resumes unwinding on the
/// caller (same abort + backtrace surface as an unwrapped `main`), and a
/// spawn failure is a loud startup panic (there is nothing useful a CLI can
/// do without its guaranteed stack).
pub fn run_cli_main_on_dedicated_parse_stack<T, F>(thread_name: &str, f: F) -> T
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    match run_on_dedicated_parse_stack(thread_name, f) {
        Ok(value) => value,
        Err(DedicatedParseStackError::Panic(payload)) => std::panic::resume_unwind(payload),
        Err(DedicatedParseStackError::Spawn(err)) => panic!(
            "failed to spawn dedicated parse-stack thread '{}': {}",
            thread_name, err
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_value_from_dedicated_thread() {
        let result = run_on_dedicated_parse_stack("pgen-test-stack", || 41 + 1);
        assert!(matches!(result, Ok(42)));
    }

    #[test]
    fn nested_call_runs_inline_and_returns() {
        let result = run_on_dedicated_parse_stack("pgen-test-outer", || {
            // The nested call must not deadlock or spawn-fail; the inline
            // path keeps the same result contract.
            run_on_dedicated_parse_stack("pgen-test-inner", || "nested").unwrap_or("error")
        });
        assert!(matches!(result, Ok("nested")));
    }

    #[test]
    fn panic_is_captured_not_propagated() {
        let result: Result<(), _> =
            run_on_dedicated_parse_stack("pgen-test-panic", || panic!("boom"));
        assert!(matches!(result, Err(DedicatedParseStackError::Panic(_))));
    }

    #[test]
    fn nested_panic_is_captured_by_inline_path() {
        let result = run_on_dedicated_parse_stack("pgen-test-outer-panic", || {
            let inner: Result<(), _> =
                run_on_dedicated_parse_stack("pgen-test-inner-panic", || panic!("inner boom"));
            matches!(inner, Err(DedicatedParseStackError::Panic(_)))
        });
        assert!(matches!(result, Ok(true)));
    }

    #[test]
    fn stack_extent_is_known_only_on_a_dedicated_thread() {
        // `ENGINE-UNIVERSAL-SERVICES.65` — the extent is what replaced the
        // compiled-in recursion ceiling, so "who is allowed to see one" is a
        // correctness property, not a detail: an unknown thread must report
        // `None` so the guard keeps its conservative floor.
        assert_eq!(
            current_parse_stack_extent(),
            None,
            "a libtest worker thread must not claim a parse-stack extent"
        );
        // `DedicatedParseStackError` is deliberately not `Debug` (it carries a
        // panic payload), so unwrap through a match rather than `expect`.
        let seen = match run_on_dedicated_parse_stack("pgen-test-extent", || {
            let extent = current_parse_stack_extent();
            let here = approximate_stack_pointer();
            (extent, here)
        }) {
            Ok(seen) => seen,
            Err(_) => panic!("dedicated parse-stack spawn failed"),
        };
        let (extent, here) = seen;
        let Some((base, reserved)) = extent else {
            panic!("a dedicated parse thread must know its own extent");
        };
        assert_eq!(reserved, dedicated_parse_stack_bytes());
        assert!(
            here < base && base - here < reserved,
            "a shallow probe must read as a small, positive spend: here={here} base={base}"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.65` — THE ASSUMPTION THE DERIVED CEILING RESTS
    /// ON: the stack grows DOWNWARD, and spend measured from the recorded base
    /// increases with call depth.
    ///
    /// The guard converts (base − current) into a per-frame cost and then into a
    /// frame capacity. If that difference did not grow monotonically with depth
    /// the capacity would be meaningless, so it is measured here rather than
    /// asserted in prose — and it is measured at real depth, because the first
    /// version of the test above proved that a difference read WITHIN one frame
    /// says nothing about direction.
    #[test]
    fn stack_spend_grows_with_call_depth() {
        #[inline(never)]
        fn descend(remaining: usize) -> usize {
            let mut ballast = [0u8; 1024];
            ballast[remaining % ballast.len()] = remaining as u8;
            std::hint::black_box(&ballast);
            if remaining == 0 {
                approximate_stack_pointer()
            } else {
                descend(remaining - 1)
            }
        }
        let measured = run_on_dedicated_parse_stack("pgen-test-growth", || {
            let (base, reserved) = current_parse_stack_extent().expect("extent on this thread");
            (base, reserved, descend(16), descend(256), descend(1024))
        });
        let Ok((base, reserved, at16, at256, at1024)) = measured else {
            panic!("dedicated parse-stack spawn failed");
        };
        let (s16, s256, s1024) = (base - at16, base - at256, base - at1024);
        assert!(
            s16 < s256 && s256 < s1024,
            "spend must grow with depth: 16={s16} 256={s256} 1024={s1024}"
        );
        assert!(
            s1024 < reserved,
            "1024 ballasted frames must fit inside the reservation ({s1024} of {reserved})"
        );
        // The per-frame cost the guard divides by is a real quantity: with a
        // 1 KiB ballast per frame it must be at least that.
        assert!(
            (s1024 - s256) / (1024 - 256) >= 1024,
            "per-frame spend under-reads its own ballast"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.69`(d) — A READING TAKEN ON THE PARSE THREAD
    /// SURVIVES THE JOIN, AND A CLEAN PARSE DOES NOT INHERIT A STALE ONE.
    ///
    /// The parse thread is the only one that can observe a refusal, and its
    /// thread-local dies with it. Without the hand-off across the join the
    /// embedding path — which spawns per call — could never read the byte
    /// quantity the CLI path prints, so this is the property that makes the
    /// instrument reach both callers rather than one.
    #[test]
    fn a_refusal_observed_on_the_parse_thread_survives_the_join() {
        clear_last_stack_probe_refusal();
        assert_eq!(last_stack_probe_refusal(), None);
        let sentinel = StackProbeObservation {
            cause: StackProbeRefusal::BudgetExhausted,
            depth: 7,
            used_bytes: 11,
            reservation_bytes: 13,
            budget_bytes: 17,
            bytes_per_frame: 19,
        };
        let ran = run_on_dedicated_parse_stack("pgen-test-probe-join", move || {
            // The child starts clean — a fresh thread owns a fresh record.
            assert_eq!(last_stack_probe_refusal(), None);
            record_stack_probe_refusal(sentinel);
            true
        });
        assert!(matches!(ran, Ok(true)));
        assert_eq!(
            last_stack_probe_refusal(),
            Some(sentinel),
            "a reading taken on the parse thread must survive the join"
        );

        // RED CONTROL: the child's `None` must REPLACE the caller's reading. If
        // the hand-off only propagated `Some`, the record would latch the first
        // refusal of the process forever and every later parse would be
        // reported as having contacted the ceiling.
        let ran = run_on_dedicated_parse_stack("pgen-test-probe-join-clean", || true);
        assert!(matches!(ran, Ok(true)));
        assert_eq!(
            last_stack_probe_refusal(),
            None,
            "a parse that refused nothing must clear the previous reading"
        );
        clear_last_stack_probe_refusal();
    }

    /// ⛔ `ENGINE-UNIVERSAL-SERVICES.79` — THIS TEST'S OWN RATIONALE WAS THE
    /// REFUTED CLAIM. It read *"the resolved reservation must always leave room
    /// for the depth at which a generated parser takes its FIRST stack
    /// measurement; a smaller one could let the abort happen before the guard ever
    /// looks"* — and the floor it checked did NOT leave that room: at
    /// `MIN_DEDICATED_PARSE_STACK_BYTES` the abort happens between 3 550 and 4 034
    /// frames, below the 4 096-frame first sample. The assertion was true and the
    /// reason for it was false, which is the shape a green test cannot expose.
    ///
    /// What it locks now is the ordinary clamp — an operator's number is honoured
    /// only down to the usability floor. Reachability of the first sample is a
    /// different property, and it is locked by
    /// [`first_stack_sample_depth_is_reachable_at_every_reservation`] instead.
    #[test]
    fn resolved_reservation_is_never_below_the_usability_floor() {
        assert!(dedicated_parse_stack_bytes() >= MIN_DEDICATED_PARSE_STACK_BYTES);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.79` — THE LAW ITSELF: the first sample scales
    /// with the reservation, and only ever DOWN.
    #[test]
    fn first_sample_depth_scales_with_the_reservation_and_never_upward() {
        const REQUESTED: usize = 4096;
        // The default is the anchor: the shipped path must be byte-identical to
        // the behaviour before this leaf, not merely close to it.
        assert_eq!(
            scale_sample_depth_to_reservation(REQUESTED, DEDICATED_PARSE_STACK_BYTES),
            REQUESTED,
            "at the default reservation the law must be the identity"
        );
        // Above the default it stays the identity — raising the first sample would
        // raise the hard ceiling an unknown-extent thread keeps.
        for bigger in [
            DEDICATED_PARSE_STACK_BYTES + 1,
            DEDICATED_PARSE_STACK_BYTES * 4,
            usize::MAX,
        ] {
            assert_eq!(
                scale_sample_depth_to_reservation(REQUESTED, bigger),
                REQUESTED,
                "the law must never scale the first sample UP (reservation {bigger})"
            );
        }
        // Below the default it is proportional. 96 MiB is 3/8 of 256 MiB, so the
        // 4 096-frame request becomes 1 536 — comfortably under the 3 550…4 034
        // frames that reservation was MEASURED to survive, which is the whole
        // point of the leaf.
        assert_eq!(
            scale_sample_depth_to_reservation(REQUESTED, MIN_DEDICATED_PARSE_STACK_BYTES),
            1536
        );
        assert_eq!(
            scale_sample_depth_to_reservation(REQUESTED, DEDICATED_PARSE_STACK_BYTES / 2),
            REQUESTED / 2
        );
        // Degenerate inputs stay sane: a request for one frame never rounds to a
        // guard that refuses at depth 0 and can never advance, and a request for
        // zero frames keeps its answer.
        assert_eq!(scale_sample_depth_to_reservation(1, 1), 1);
        assert_eq!(scale_sample_depth_to_reservation(0, 1), 0);
        assert_eq!(
            scale_sample_depth_to_reservation(usize::MAX, DEDICATED_PARSE_STACK_BYTES),
            usize::MAX,
            "the 128-bit intermediate must not overflow on an unbounded request"
        );
    }

    /// ⛔⛔ `ENGINE-UNIVERSAL-SERVICES.79` (`-0144`) — **A THREAD THIS MODULE DID NOT
    /// CREATE KEEPS THE DEPTH ITS PARSER ASKED FOR.** The first cut of the law scaled
    /// by the PROCESS-GLOBAL reservation, so `PGEN_PARSE_STACK_BYTES` reached across
    /// and lowered the hard ceiling of threads it does not describe. Measured on the
    /// shipping regex family, which parses on its own long-lived 64 MiB worker: 400
    /// nested groups ACCEPT at the 256 MiB default and were refused at **1 536
    /// frames** — the scaled sample depth — once the reservation was set to 96 MiB.
    /// An accept-set narrowing on a released parser, invisible at the default because
    /// the scale factor there is exactly 1, which is why every lock stayed green.
    ///
    /// This test runs on a libtest worker, which is precisely such a thread, so it is
    /// the RED control for that regression as well as the lock against it.
    #[test]
    fn a_thread_without_a_recorded_extent_keeps_the_requested_depth() {
        assert_eq!(
            current_parse_stack_extent(),
            None,
            "a libtest worker must have no recorded extent — the premise of this lock"
        );
        // Whatever the process resolved, an unknown-extent thread is unscaled.
        for requested in [1usize, 4096, 65_536] {
            assert_eq!(
                first_stack_sample_depth(requested),
                requested,
                "the reservation describes threads THIS module creates and nothing else"
            );
        }
        // And on a thread this module DID create, the law engages against that
        // thread's own recorded reservation.
        // `DedicatedParseStackError` carries a panic payload and deliberately does
        // not implement `Debug`, so this file's idiom is a let-else, not `.expect`.
        let Ok((extent, scaled)) =
            run_on_dedicated_parse_stack("pgen-test-sample-depth", || {
                let extent = current_parse_stack_extent();
                (extent, first_stack_sample_depth(4096))
            })
        else {
            panic!("dedicated parse-stack spawn failed");
        };
        let Some((_, reservation)) = extent else {
            panic!("a dedicated parse thread must record its extent");
        };
        assert_eq!(
            scaled,
            scale_sample_depth_to_reservation(4096, reservation),
            "a dedicated parse thread scales against ITS OWN reservation"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.152`: on a thread this module did not create the system says what is left, the work
    /// stays there while its need fits, the extent is recorded for that call alone, and a panic is reported.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn work_stays_on_the_callers_thread_while_its_need_fits() {
        let host = std::thread::Builder::new().stack_size(1024 * 1024);
        host.spawn(|| {
            let left = calling_thread_stack_left().expect("the system knows this thread's stack");
            assert!((900 * 1024..=1100 * 1024).contains(&left), "a thread of 1 MiB has just begun and reads {left} bytes left");
            let me = std::thread::current().id();
            let where_it_ran = |need: usize| {
                run_where_the_stack_suffices("eus152", need, MIN_DEDICATED_PARSE_STACK_BYTES, || (std::thread::current().id(), current_parse_stack_extent()))
                    .unwrap_or_else(|_| panic!("the work runs"))
            };
            let (thread, extent) = where_it_ran(512 * 1024);
            assert_eq!(thread, me, "half of what is left fits");
            assert!(extent.is_some_and(|(_, bytes)| bytes <= left), "the guard is told what this thread has left");
            assert_eq!(current_parse_stack_extent(), None, "and only for that call");
            let (thread, extent) = where_it_ran(2 * 1024 * 1024);
            assert_ne!(thread, me, "more than is left takes a stack of its own");
            assert_eq!(extent.map(|(_, bytes)| bytes), Some(MIN_DEDICATED_PARSE_STACK_BYTES));
            let panicked = run_where_the_stack_suffices("eus152", 1, MIN_DEDICATED_PARSE_STACK_BYTES, || panic!("eus152: expected"));
            assert!(matches!(panicked, Err::<(), _>(DedicatedParseStackError::Panic(_))));
            assert_eq!(current_parse_stack_extent(), None, "a panic restores the extent too");
        })
        .expect("a host thread")
        .join()
        .expect("every assertion holds");
    }

    /// ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.79` — THE PROPERTY THE BYTE FLOOR COULD NOT
    /// HOLD: reaching the first sample fits inside the spendable budget at EVERY
    /// reservation, and the margin is the SAME at all of them.
    ///
    /// This is the assertion whose failure is the defect. It is written against a
    /// per-frame cost supplied as a parameter rather than pinned as a constant —
    /// the cost is a per-family, per-profile, per-build-mode measurement
    /// (`.79`(a)), so a test that pinned one would be the very literal this leaf
    /// deletes. What is checked is that the ANSWER does not depend on the
    /// reservation, for any cost at all.
    ///
    /// ⛔ RED CONTROL, run as part of the test: the same arithmetic against a FIXED
    /// first sample — the pre-`.79` behaviour — is asserted to FAIL at the floor
    /// on the measured debug cost. A property test that cannot go red is a census
    /// that cannot fail.
    #[test]
    fn first_stack_sample_depth_is_reachable_at_every_reservation() {
        const REQUESTED: usize = 4096;
        // ⛔ THE ENGINE'S OWN RESERVE DIVISOR, READ RATHER THAN RE-TYPED. `.78`
        // established that asserting `budget == reservation - reservation / 16`
        // puts a second copy of a private engine constant in the tests — the
        // defect this leaf's neighbours keep closing. The constant is
        // `pub(crate)` for exactly this line, so if the engine's reserve changes,
        // this law is re-checked against the new one instead of against a stale
        // copy of the old one.
        let budget = |reservation: usize| {
            reservation - reservation / crate::ast_pipeline::STACK_HEADROOM_RESERVE_DIVISOR
        };

        // Per-frame costs MEASURED by `.78`'s ladder and `.69`(d)'s probe, in
        // bytes: the two SystemVerilog profiles in debug and the release figure.
        for bytes_per_frame in [3_083usize, 25_335, 25_874, 29_031] {
            let mut margins = Vec::new();
            for reservation in [
                MIN_DEDICATED_PARSE_STACK_BYTES,
                MIN_DEDICATED_PARSE_STACK_BYTES * 2,
                DEDICATED_PARSE_STACK_BYTES / 2,
                DEDICATED_PARSE_STACK_BYTES,
            ] {
                let sample = scale_sample_depth_to_reservation(REQUESTED, reservation);
                let cost_to_reach = sample * bytes_per_frame;
                assert!(
                    cost_to_reach < budget(reservation),
                    "reaching the first sample ({sample} frames × {bytes_per_frame} B = \
                     {cost_to_reach} B) must fit inside the spendable budget \
                     ({} B) at a {reservation} B reservation — this is the SIGABRT \
                     ENGINE-UNIVERSAL-SERVICES.79 exists to remove",
                    budget(reservation)
                );
                // Parts-per-thousand so integer truncation in the scaling cannot
                // masquerade as a real drift in the margin.
                margins.push((budget(reservation) as u128 * 1000) / cost_to_reach as u128);
            }
            let first = margins[0];
            for margin in &margins {
                assert!(
                    first.abs_diff(*margin) <= 1,
                    "the safety margin must be INVARIANT in the reservation — that \
                     invariance is what makes one measurement at the default cover \
                     every smaller size. Got {margins:?} (‰) at {bytes_per_frame} B/frame"
                );
            }
        }

        // ⛔ RED CONTROL — the pre-`.79` law (a first sample FIXED at the requested
        // depth) really is unreachable at the floor on the measured debug cost.
        // Without this the test above would pass just as happily on a law that
        // never scales at all.
        assert!(
            REQUESTED * 25_874 > budget(MIN_DEDICATED_PARSE_STACK_BYTES),
            "the control must reproduce the defect: a fixed 4096-frame first \
             sample does NOT fit in the floor's budget at the measured debug cost"
        );
    }

    /// ⭐⭐⭐ `ENGINE-UNIVERSAL-SERVICES.69`(a) — **THE SHIPPED LITERAL IS REPRODUCED AT
    /// ITS OWN DESIGN POINT, WHICH IS WHAT MAKES THE SHARE A CHOICE RATHER THAN A
    /// GUESS.**
    ///
    /// `256 MiB × 64 = 16 GiB`. A developer typed 256 MiB; this law says that number
    /// was always an implicit statement about a 16 GiB host, and now scales in both
    /// directions from it. If this equality ever stops holding, the law and the
    /// constant have drifted apart and one of them is carrying an argument the other
    /// does not.
    #[test]
    fn the_share_reproduces_the_shipped_reference_at_its_design_point() {
        const SIXTEEN_GIB: usize = 16 * 1024 * 1024 * 1024;
        assert_eq!(
            DEDICATED_PARSE_STACK_BYTES * PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR,
            SIXTEEN_GIB,
            "the share divisor and the reference must agree on the design point"
        );
        assert_eq!(
            derive_parse_stack_reservation(SIXTEEN_GIB),
            DEDICATED_PARSE_STACK_BYTES,
            "a 16 GiB host must derive EXACTLY the reference reservation"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.69`(a) — THE LAW: the reservation tracks host
    /// memory in the band where neither clamp binds, and is pinned by a clamp outside
    /// it.
    ///
    /// ⛔ RED CONTROL, run as part of the test: a law that IGNORED host memory would
    /// answer the same number at 8 GiB and at 12 GiB. That is asserted to be false
    /// here, so a regression to a compiled-in literal cannot pass this test — which is
    /// the entire content of `.69`(a).
    #[test]
    fn the_reservation_is_a_function_of_host_memory_in_the_unclamped_band() {
        const GIB: usize = 1024 * 1024 * 1024;
        // Proportional where neither clamp binds: 6 GiB (floor) < RAM < 16 GiB (cap).
        assert_eq!(derive_parse_stack_reservation(8 * GIB), 128 * 1024 * 1024);
        assert_eq!(derive_parse_stack_reservation(12 * GIB), 192 * 1024 * 1024);
        // Doubling host memory doubles the reservation inside the band.
        assert_eq!(
            derive_parse_stack_reservation(14 * GIB),
            2 * derive_parse_stack_reservation(7 * GIB),
            "the law must be proportional where neither clamp binds"
        );

        // ⛔ RED CONTROL — the pre-`.69`(a) behaviour (one number for every host) is
        // asserted NOT to be what this law does. Without this the test above would pass
        // just as happily on a constant function that happened to hit those values.
        assert_ne!(
            derive_parse_stack_reservation(8 * GIB),
            derive_parse_stack_reservation(12 * GIB),
            "a law that answers the same for two different hosts is the literal .69(a) deletes"
        );
    }

    /// ⭐⭐⭐ `ENGINE-UNIVERSAL-SERVICES.87`(d) — **ONE CLAMP, AND IT IS THE FLOOR.**
    ///
    /// This is `.69`(a)'s two-clamp test with its upper rows INVERTED, which is the honest
    /// way to record the change: the same host sizes that used to be pinned at the reference
    /// must now each derive their own share, and the law that pinned them is run here as the
    /// RED control. A test rewritten this way cannot pass both before and after.
    ///
    /// ⛔ The FLOOR rows are untouched. Only the upper clamp went, and saying which half moved
    /// is the difference between a behaviour change and an unexplained diff.
    #[test]
    fn the_derived_reservation_is_clamped_only_by_the_floor() {
        const GIB: usize = 1024 * 1024 * 1024;
        // Below the band: the usability floor stands, however small the host. UNCHANGED.
        for small in [0usize, GIB, 4 * GIB, 6 * GIB] {
            assert_eq!(
                derive_parse_stack_reservation(small),
                MIN_DEDICATED_PARSE_STACK_BYTES,
                "a {small} B host must get the usability floor, never a smaller reservation"
            );
        }
        // ⭐ AT AND ABOVE the design point the law is now the plain share — this IS `.87`(d),
        // and the 24 GiB row is the host these numbers were measured on.
        for (host, expected) in [
            (16 * GIB, 256 * 1024 * 1024),
            (24 * GIB, 384 * 1024 * 1024),
            (64 * GIB, GIB),
            (1024 * GIB, 16 * GIB),
        ] {
            assert_eq!(
                derive_parse_stack_reservation(host),
                expected,
                "a {host} B host must derive its own share, not the reference"
            );
        }
        // ⛔⛔ RED CONTROL — `.69`(a)'s CAPPED law, run as code rather than described. Every
        // row above the design point answered the reference under it, so a regression that
        // restores the clamp cannot pass this test.
        for host in [24 * GIB, 64 * GIB, 1024 * GIB] {
            assert_ne!(
                derive_parse_stack_reservation(host),
                DEDICATED_PARSE_STACK_BYTES,
                "a {host} B host answering exactly the reference means the .69(a) upper clamp \
                 is back and the capability mandate's upward half is withheld again"
            );
        }
        // Degenerate width: the largest representable reading must not overflow or panic. It
        // is unreachable through `host_physical_memory_bytes` (the plausibility window refuses
        // it), which is exactly why the law itself is checked here too — the two guards must
        // not each assume the other.
        assert_eq!(
            derive_parse_stack_reservation(usize::MAX),
            usize::MAX / PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR
        );
        // The floor's own design point, so a future edit to either constant moves a test
        // rather than moving behaviour silently.
        assert_eq!(
            derive_parse_stack_reservation(
                MIN_DEDICATED_PARSE_STACK_BYTES * PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR
            ),
            MIN_DEDICATED_PARSE_STACK_BYTES
        );
    }

    /// ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.87`(d) — **THE MANDATE AS A LAW: A BIGGER HOST NEVER
    /// GETS LESS, AND PAST THE FLOOR IT GETS STRICTLY MORE.**
    ///
    /// The rows above pin four points. This pins the SHAPE, which is what *"the only obvious
    /// limit shall be the host RAM"* actually asserts — and monotonicity is the property a
    /// future clamp, band, or special case would break first while every pinned point still
    /// passed.
    #[test]
    fn a_bigger_host_never_derives_a_smaller_reservation() {
        const GIB: usize = 1024 * 1024 * 1024;
        let mut host = 1 * GIB;
        let mut previous = derive_parse_stack_reservation(host);
        let mut strictly_increasing_steps = 0;
        while host < 4096 * GIB {
            let next_host = host + GIB;
            let next = derive_parse_stack_reservation(next_host);
            assert!(
                next >= previous,
                "monotonicity: {next_host} B of host memory derives {next} B, less than the \
                 {previous} B a smaller {host} B host derives"
            );
            if next > previous {
                strictly_increasing_steps += 1;
            }
            host = next_host;
            previous = next;
        }
        // ⛔ RED CONTROL — monotonicity alone is satisfied by a CONSTANT, which is precisely
        // the pre-`.69`(a) law and, above 16 GiB, the pre-`.87`(d) one. The law must actually
        // move, and it must move over most of the range rather than once.
        assert!(
            strictly_increasing_steps > 4000,
            "a law that answers the same for nearly every host is the clamp, or the literal: \
             only {strictly_increasing_steps} of the steps increased"
        );
    }

    /// ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.87`(d) — **LIFTING THE CLAMP CANNOT MAKE A HOST LESS
    /// SAFE THAN THE REFERENCE ALREADY MADE IT, AND THAT IS ARITHMETIC RATHER THAN A HOPE.**
    ///
    /// `first_stack_sample_depth_is_reachable_at_every_reservation` locks the margin as
    /// INVARIANT — but only at or below the reference, because that is the whole range
    /// `.69`(a) could produce. `.87`(d) ships reservations ABOVE it for the first time, where
    /// the law is different: [`scale_sample_depth_to_reservation`] never scales the sample UP,
    /// so the sample stops growing at 4 096 frames while the budget keeps going, and the
    /// margin becomes LINEAR in the reservation instead of flat.
    ///
    /// ⇒ the direction is the safe one, and the new regime needs its own argument rather than
    /// the old control run again — which is `-0131`'s ninth pre-registration lesson (*a control
    /// validates the property it is built from*) spent rather than re-learned.
    #[test]
    fn the_safety_margin_grows_above_the_reference_and_is_flat_below_it() {
        const REQUESTED: usize = 4096;
        let budget = |reservation: usize| {
            reservation - reservation / crate::ast_pipeline::STACK_HEADROOM_RESERVE_DIVISOR
        };
        // `.79`(a)'s BINDING cell: `verilog_2005`, debug, the worst measured per-frame cost.
        const BINDING_BYTES_PER_FRAME: usize = 29_031;
        let margin_permille = |reservation: usize| {
            let sample = scale_sample_depth_to_reservation(REQUESTED, reservation);
            (budget(reservation) as u128 * 1000) / (sample * BINDING_BYTES_PER_FRAME) as u128
        };

        // BELOW the reference: flat, which is `.79`(b)(c)'s guarantee and must not move.
        let flat = margin_permille(DEDICATED_PARSE_STACK_BYTES);
        for smaller in [
            MIN_DEDICATED_PARSE_STACK_BYTES,
            MIN_DEDICATED_PARSE_STACK_BYTES * 2,
            DEDICATED_PARSE_STACK_BYTES / 2,
        ] {
            assert!(
                flat.abs_diff(margin_permille(smaller)) <= 1,
                "below the reference the margin must stay INVARIANT: {} ‰ at {smaller} B \
                 against {flat} ‰ at the reference",
                margin_permille(smaller)
            );
        }

        // ABOVE the reference: strictly linear in the reservation. 384 MiB is this host's own
        // derived reservation, so the lock and the leaf's measurement describe one number.
        let above = margin_permille(384 * 1024 * 1024);
        assert!(
            above > flat,
            "above the reference the margin must GROW, not stay flat: {above} ‰ against \
             {flat} ‰"
        );
        // 384/256 = 1.5, and the sample is pinned at REQUESTED there, so the ratio is exact.
        assert_eq!(
            above,
            (flat * 3) / 2,
            "the margin above the reference must be LINEAR in the reservation"
        );
        // The binding cell really is binding: 2.12x at the reference, 3.17x at 384 MiB.
        assert_eq!(flat, 2116, "the reference margin on the binding cell, in permille");
        assert_eq!(above, 3174, "and at this host's derived 384 MiB");
    }

    /// ⛔⛔ `ENGINE-UNIVERSAL-SERVICES.87`(d) — **THE BOUND MOVED TO THE READING, SO THE
    /// READING IS WHERE IT IS TESTED.**
    ///
    /// With no upper clamp, an absurd physical-memory reading would become an absurd
    /// reservation, and a reservation the OS refuses fails EVERY parse. The window is what
    /// stops that, and its RED control is the fact that the derivation itself would happily
    /// pass the absurd value straight through.
    #[test]
    fn an_implausible_host_memory_reading_is_unknown_rather_than_a_number() {
        const GIB: usize = 1024 * 1024 * 1024;
        assert!(MIN_PLAUSIBLE_HOST_MEMORY_BYTES < MAX_PLAUSIBLE_HOST_MEMORY_BYTES);

        // ⭐ THE WINDOW ITSELF, at readings this host will never produce — which is only
        // possible because the kernel takes the reading as an argument. Inside: passed
        // through UNCHANGED, because a plausible reading must not be adjusted.
        for inside in [
            MIN_PLAUSIBLE_HOST_MEMORY_BYTES,
            4 * GIB,
            25_769_803_776, // this development host
            MAX_PLAUSIBLE_HOST_MEMORY_BYTES,
        ] {
            assert_eq!(
                plausible_host_memory(inside),
                Some(inside),
                "a plausible reading must be believed verbatim, never adjusted"
            );
        }
        // Outside, both ends: UNKNOWN, and never a clamped number.
        for outside in [
            0usize,
            1,
            MIN_PLAUSIBLE_HOST_MEMORY_BYTES - 1,
            MAX_PLAUSIBLE_HOST_MEMORY_BYTES + 1,
            MAX_PLAUSIBLE_HOST_MEMORY_BYTES * 128,
            usize::MAX,
        ] {
            assert_eq!(
                plausible_host_memory(outside),
                None,
                "an implausible reading of {outside} B must be UNKNOWN — a clamped number \
                 would be this module inventing a host size"
            );
        }
        // ⛔⛔ THE MUTATION THIS TEST EXISTS FOR, spelled out as an assertion rather than
        // left to a reviewer: deleting the window is the identity function, and the two
        // loops above disagree with the identity on exactly the outside rows.
        assert_ne!(
            plausible_host_memory(usize::MAX),
            Some(usize::MAX),
            "with the window removed this kernel is the identity — that is the mutation, and \
             it must not pass"
        );
        // ⛔ RED CONTROL — the LAW has no opinion about these readings; only the window does.
        // Without this the window could be removed and the test above would still pass.
        assert_eq!(
            derive_parse_stack_reservation(MAX_PLAUSIBLE_HOST_MEMORY_BYTES * 1024),
            MAX_PLAUSIBLE_HOST_MEMORY_BYTES * 1024 / PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR,
            "the derivation must NOT be where the plausibility bound lives — it is a pure \
             law, and a law with a host-population judgement baked into it is the literal \
             .69(a) deleted"
        );
        // The window's top leaves room for the concurrency the module documents: the largest
        // admitted reading derives a reservation that 64 concurrent parses still fit inside
        // the measured 2^46 address-space budget.
        const ADDRESS_SPACE_BUDGET_BYTES: usize = 64 * 1024 * 1024 * 1024 * 1024;
        const CONCURRENT_PARSES: usize = 64;
        assert!(
            derive_parse_stack_reservation(MAX_PLAUSIBLE_HOST_MEMORY_BYTES) * CONCURRENT_PARSES
                <= ADDRESS_SPACE_BUDGET_BYTES,
            "the plausibility window's top must leave room for {CONCURRENT_PARSES} concurrent \
             maximally-deep parses inside the measured address-space budget — see \
             MAX_PLAUSIBLE_HOST_MEMORY_BYTES and eus87d_uncapped_reservation/spawn_ceiling.md"
        );
        // And this host's real reading sits comfortably inside the window, or every number
        // this leaf measured came from the fallback arm instead of the derivation.
        let reading = host_physical_memory_bytes()
            .expect("this host's physical memory must be readable and plausible");
        assert!(reading >= MIN_PLAUSIBLE_HOST_MEMORY_BYTES);
        assert!(reading <= MAX_PLAUSIBLE_HOST_MEMORY_BYTES);
    }

    /// ⭐ `ENGINE-UNIVERSAL-SERVICES.87`(d) — **THIS HOST CAN ACTUALLY MAP WHAT IT DERIVES.**
    ///
    /// P6 predicted the spawn cannot fail because `host/64` is 1.56 % of physical memory as a
    /// virtual, lazily committed reservation. That is an argument; this runs it. ⚠️ It is
    /// deliberately a HOST-DEPENDENT test — the one place in this module where that is the
    /// right design, because the question is literally *can this machine afford the number it
    /// just derived*.
    #[test]
    fn the_reservation_this_host_derives_can_be_spawned() {
        let Some(reading) = host_physical_memory_bytes() else {
            return; // an unreadable host takes the reference, which is already covered.
        };
        let derived = derive_parse_stack_reservation(reading);
        let outcome = run_on_dedicated_parse_stack_with_reservation(
            "pgen-test-derived-reservation",
            derived,
            move || current_parse_stack_extent().map(|(_, reserved)| reserved),
        );
        match outcome {
            Ok(Some(reserved)) => assert_eq!(
                reserved, derived,
                "the thread must be created with the reservation the law derived"
            ),
            Ok(None) => panic!("a dedicated parse thread must record its extent"),
            Err(DedicatedParseStackError::Spawn(err)) => panic!(
                "this host derives a {derived} B reservation from a {reading} B reading and \
                 cannot map it: {err}. That is .87(d)'s one real risk, measured false on the \
                 development host — see eus87d_uncapped_reservation/spawn_ceiling.md"
            ),
            Err(DedicatedParseStackError::Panic(_)) => panic!("the probe closure must not panic"),
        }
    }

    /// ⛔⛔⛔ `ENGINE-UNIVERSAL-SERVICES.69`(a) — **THE SCALING REFERENCE MUST NOT
    /// TRACK THE DERIVED DEFAULT, AND THE CONTROL REPRODUCES THE SIGABRT THAT SAYS
    /// WHY.**
    ///
    /// `DEDICATED_PARSE_STACK_BYTES` is read in two places with two meanings: as the
    /// fallback reservation, and as the anchor
    /// [`scale_sample_depth_to_reservation`] expresses every reservation as a share
    /// OF. Making the default host-derived without splitting those roles would mean a
    /// host that derives the floor satisfies `reservation >= reference` — so the law
    /// returns the IDENTITY and the parse takes its first stack sample at the full
    /// 4 096 frames on a 96 MiB reservation.
    ///
    /// `.79` MEASURED that: `rc 134`, `fatal runtime error: stack overflow`, on a
    /// 642-byte SystemVerilog file, with the stack gone between 3 550 and 4 034 frames.
    /// This test asserts the split holds AND that the collapsed form really is the
    /// defect, so it cannot pass by agreeing with itself.
    #[test]
    fn the_first_sample_reference_does_not_track_the_derived_default() {
        const REQUESTED: usize = 4096;
        let budget = |reservation: usize| {
            reservation - reservation / crate::ast_pipeline::STACK_HEADROOM_RESERVE_DIVISOR
        };
        // A host in the floor-clamped region: 4 GiB derives 64 MiB, clamped to 96 MiB.
        let small_host_reservation = derive_parse_stack_reservation(4 * 1024 * 1024 * 1024);
        assert_eq!(small_host_reservation, MIN_DEDICATED_PARSE_STACK_BYTES);

        // ✅ THE PROPERTY: the sample still scales DOWN, because the anchor is fixed.
        let sample = scale_sample_depth_to_reservation(REQUESTED, small_host_reservation);
        assert_eq!(sample, 1536, "the fixed reference must still scale the sample down");
        assert!(
            sample * 25_874 < budget(small_host_reservation),
            "reaching the first sample must fit in the small host's budget"
        );

        // ⛔⛔ RED CONTROL — THE COLLAPSED FORM, RUN AS CODE RATHER THAN AS ARITHMETIC.
        // A host in the derived band that let the anchor track its own default would
        // pass `reference == reservation`, take the identity branch, and sample at the
        // full 4 096 frames on a floor-sized reservation.
        //
        // ⭐ The anchor is a PARAMETER here for a measured reason: the first cut of this
        // control mutated the wrapper instead, and the mutation was GREEN — on this
        // 24 GiB host `.69`(a)'s upper clamp makes the derived default numerically
        // EQUAL to the reference, so swapping one for the other changes nothing. Both
        // forms are executed below, so the control holds on ANY host.
        let collapsed = scale_sample_depth_against_reference(
            REQUESTED,
            small_host_reservation,
            small_host_reservation,
        );
        assert_eq!(
            collapsed, REQUESTED,
            "the collapsed form really does return the identity — this is the defect"
        );
        assert!(
            collapsed * 25_874 > budget(small_host_reservation),
            "the control must reproduce the defect: a 4 096-frame first sample does NOT \
             fit in a floor-sized budget at the measured debug cost — this is the rc 134 \
             ENGINE-UNIVERSAL-SERVICES.79 measured and .69(a) must not re-introduce"
        );
        // ✅ And the SPLIT form, same host, same reservation, is safe — so the two
        // differ by the anchor and by nothing else.
        let split = scale_sample_depth_against_reference(
            REQUESTED,
            small_host_reservation,
            DEDICATED_PARSE_STACK_BYTES,
        );
        assert_eq!(split, 1536);
        assert!(split * 25_874 < budget(small_host_reservation));

        assert_eq!(
            scale_sample_depth_to_reservation(REQUESTED, small_host_reservation),
            split,
            "the shipped wrapper must anchor on DEDICATED_PARSE_STACK_BYTES"
        );

        // ⭐⭐ THE WIRING, PINNED BY BISECTING THE IDENTITY THRESHOLD RATHER THAN BY
        // COMPARING ONE OUTPUT — a correction, and the first form of this assertion was
        // measurably too weak (`-0158`, under a director challenge).
        //
        // The wrapper must anchor on the CONSTANT. Asserting only that its output equals
        // the parameterised form at ONE reservation cannot see a wrapper anchored on the
        // resolved default whenever the two happen to COINCIDE — which is every host at
        // or above 16 GiB, this one included. Bisecting the threshold pins the anchor's
        // VALUE instead: the law is the identity exactly AT the anchor and scales one
        // frame below it, so any other anchor moves one of these two answers.
        //
        // ⛔ Verified to go RED where the divergence can exist rather than assumed to:
        // with the wrapper anchored on `dedicated_parse_stack_bytes()` and
        // `PGEN_PARSE_STACK_BYTES=536870912`, this test FAILS (`left: 2048, right: 4096`),
        // and it stays GREEN with that same env and an unmutated wrapper. On a host whose
        // DERIVED default is below the reference — the 6–16 GiB band — the second
        // assertion is what fires.
        assert_eq!(
            scale_sample_depth_to_reservation(REQUESTED, DEDICATED_PARSE_STACK_BYTES),
            REQUESTED,
            "the law must be the identity exactly AT the reference — if the wrapper \
             anchored on a LARGER resolved reservation this would scale down"
        );
        assert_eq!(
            scale_sample_depth_to_reservation(REQUESTED, DEDICATED_PARSE_STACK_BYTES - 1),
            REQUESTED - 1,
            "and one byte below the reference it must scale — if the wrapper anchored on \
             a SMALLER resolved reservation this would still be the identity"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.69`(a) — THE RESOLVED RESERVATION CARRIES ITS
    /// PROVENANCE, AND EVERY ARM IS INTERNALLY CONSISTENT.
    ///
    /// ⚠️ This test runs against whatever THIS host resolved, so it cannot assert a
    /// number. What it can assert — and what a wrong wiring would break — is that the
    /// reported source and the reported value agree with each other and with the law.
    #[test]
    fn the_resolved_reservation_agrees_with_its_own_reported_source() {
        let (reservation, source) = resolved_parse_stack_reservation();
        assert_eq!(
            reservation,
            dedicated_parse_stack_bytes(),
            "the two accessors must answer with one number"
        );
        assert!(reservation >= MIN_DEDICATED_PARSE_STACK_BYTES);
        match source {
            ParseStackReservationSource::HostMemoryDerived { host_memory_bytes } => {
                assert_eq!(
                    reservation,
                    derive_parse_stack_reservation(host_memory_bytes),
                    "a derived reservation must be exactly what the law returns for the \
                     memory it reports"
                );
                assert_eq!(
                    Some(host_memory_bytes),
                    host_physical_memory_bytes(),
                    "the reported host memory must be what the query answers"
                );
                // ⭐ `.87`(d) — this assertion used to read
                // `reservation <= DEDICATED_PARSE_STACK_BYTES`, *"a DERIVED reservation is
                // capped at the reference; only an operator override may exceed it"*. It went
                // RED on this 24 GiB host the moment the clamp was lifted, correctly, and is
                // replaced by the statement the law now makes — which is STRONGER, because a
                // bound only ever said what the number is not.
                if host_memory_bytes / PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR
                    >= MIN_DEDICATED_PARSE_STACK_BYTES
                {
                    assert_eq!(
                        reservation,
                        host_memory_bytes / PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR,
                        "past the floor a derived reservation is EXACTLY this host's share — \
                         no cap, which is the upward half of the capability mandate"
                    );
                }
            }
            ParseStackReservationSource::ReferenceFallback => {
                assert_eq!(reservation, DEDICATED_PARSE_STACK_BYTES);
                assert_eq!(
                    host_physical_memory_bytes(),
                    None,
                    "the fallback arm is only honest when the host really is unreadable"
                );
            }
            ParseStackReservationSource::OperatorOverride => {
                // The only arm that may exceed the reference — an operator who names a
                // number has stated what their host can afford.
                assert!(std::env::var("PGEN_PARSE_STACK_BYTES").is_ok());
            }
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.69`(a) — THE HOST QUERY IS A MEASUREMENT, NOT A
    /// GUESS.
    ///
    /// ⛔ On a target this module knows how to ask, `None` would mean the syscall
    /// failed and every host would silently take the fallback — the literal `.69`(a)
    /// deletes, restored by a broken query. So the supported targets assert a reading
    /// EXISTS and is sane; unsupported ones assert nothing, because `None` is their
    /// correct answer.
    #[test]
    fn the_host_memory_query_answers_on_every_target_it_claims_to_support() {
        let reading = host_physical_memory_bytes();
        if cfg!(any(target_os = "macos", target_os = "ios", target_os = "linux")) {
            let bytes = reading.expect(
                "a target this module implements a query for must produce a reading — \
                 a None here silently restores the compiled-in literal",
            );
            // Sanity bounds rather than a number: this test must pass on a 2 GiB CI
            // runner and on a 2 TB build host alike.
            //
            // ⭐⭐ `.87`(d) — THESE BOUNDS ARE NOW READ, NOT RE-TYPED, AND THAT IS THE
            // POINT OF THE CHANGE RATHER THAN A TIDY-UP. They used to be two literals
            // living only here (`512 * 1024 * 1024` and `1024⁵`), asserting a
            // plausibility judgement that the SHIPPING code did not make — so a host
            // outside them failed a test and was still handed a reservation derived
            // from the implausible reading. `.87`(d) removed the upper clamp, which is
            // what made that gap load-bearing, so the judgement moved into the code and
            // this test now checks the code's own window.
            //
            // ⚠️ The upper bound TIGHTENED in the move, 1 PiB → 64 TiB, for a measured
            // reason: the address-space budget a thread stack is carved from is 2^46,
            // and a 1 PiB reading would have derived a 16 TiB reservation that fails
            // once a handful are live. See `MAX_PLAUSIBLE_HOST_MEMORY_BYTES`.
            assert!(
                bytes >= MIN_PLAUSIBLE_HOST_MEMORY_BYTES,
                "physical memory read as {bytes} B — below any host that can build this crate"
            );
            assert!(
                bytes <= MAX_PLAUSIBLE_HOST_MEMORY_BYTES,
                "physical memory read as {bytes} B — above any host that exists, so the \
                 query is reading the wrong quantity or the wrong width"
            );
            // The query must be a pure reading: two calls, one answer.
            assert_eq!(reading, host_physical_memory_bytes());
        }
    }

    #[test]
    fn dedicated_thread_has_the_big_stack() {
        // Recurse to a depth that needs far more than the 2 MiB libtest
        // worker stack (but well under 256 MiB) — only survivable if the
        // closure really runs on the dedicated stack. ~12,000 frames ×
        // ~65 KB/frame ≈ 780 MB would overflow; use 48 KB × 3000 ≈ 144 MB
        // in debug terms conservatively: pin actual usage with an explicit
        // per-frame buffer instead of relying on optimizer behavior.
        fn burn(depth: usize) -> usize {
            // 64 KiB per frame, written so it cannot be optimized away.
            let mut buf = [0u8; 64 * 1024];
            buf[depth % buf.len()] = depth as u8;
            if depth == 0 {
                buf[0] as usize
            } else {
                burn(depth - 1).wrapping_add(buf[depth % buf.len()] as usize)
            }
        }
        // 512 frames × 64 KiB = 32 MiB — beyond any default test stack,
        // comfortably inside the 256 MiB reservation.
        let result = run_on_dedicated_parse_stack("pgen-test-depth", || burn(512));
        assert!(result.is_ok());
    }
}
