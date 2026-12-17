# Shared Core Parallel Development Doctrine

**Version:** 1.5, a proposal under discussion. It is not adopted by any project.

**Revision author:** Claude

**Would supersede:** 1.4 by Codex (changes listed in Appendix B)

## How to read this doctrine

- Every clause has a stable ID, `SC-<section>.<n>`. Cite the relevant clause when it materially helps explain a decision, requirement, review or check. Routine work does not require clause citations.
- Each clause has one or more enforcement classes:
  - **[mechanical]** an existing or dedicated automated check verifies the applicable constraint. The project profile identifies the check.
  - **[review]** the independent reviewer checks it.
  - **[judgment]** the steward, project owner or authorized delegate exercises engineering judgment. Record material decisions in the existing project records.
- "Shall" is mandatory. "Should" identifies the default practice. A departure that materially affects the project's guarantees shall be justified in the applicable project record or profile.
- Where this doctrine leaves a threshold or definition to the project, the project profile (Appendix A) supplies it. Where the profile is silent, use applicable project rules and established practice without weakening mandatory guarantees or inventing new restrictions. Refer material unresolved ambiguities to the escalation authority named in the profile and continue unaffected work.

## Terms

- **Shared core:** the common code, services and public interfaces designed to serve consumers. A reusable capability may be part of the core even if only one consumer currently uses it.
- **Consumer:** an independently developed client of the core, such as a language, profile or target.
- **Consumer specification:** the project-designated artifact or set of artifacts in which a consumer's semantics are declared, such as a grammar.
- **Core steward:** the role holding production write authority over the core or, where modular stewardship is approved, its assigned core module.
- **Independent reviewer:** a human reviewer or a separate agent session that did not author the work under review and independently evaluates the relevant evidence.
- **Integration controller:** deterministic software that controls advancement of the authoritative line. It may be a small local script, existing project infrastructure or a dedicated service.
- **Authoritative line:** the single integration line whose history constitutes the project's production state.
- **Candidate:** an immutable proposed revision submitted for integration.
- **Gate:** an automated validation with a defined pass condition.
- **Validation receipt:** the durable record binding a candidate and its base to the applicable gate policy, environment, validation results, approvals and any authorized exceptions.
- **External reference:** an implementation, test suite or specification, made by others, that says what is correct for a consumer. Examples: a widely used reference implementation, an official conformance suite.
- **Inert core change:** a core change after which no consumer's generated output differs, and no shared code that a consumer executes differs.
- **Batch:** several finished core changes, validated together as one candidate.
- **Maturity profile:** the gates a consumer must pass at its current maturity level.
- **Capability:** a named, reusable core mechanism with a semantic contract.

## 1. Purpose, applicability and governance

- **SC-1.1** *[judgment]* This doctrine governs projects in which agents develop independent consumers that rely on a common core. Its objective is to maximize productive parallel development while preserving core neutrality, architectural coherence, correctness and long-term maintainability. It applies regardless of implementation language, domain, agent provider, coordination platform or deployment environment.
- **SC-1.2** *[mechanical]* Each adopting project shall maintain the adoption profile in Appendix A in its repository. Reference existing authoritative records where suitable and identify applicable controls. Mark inapplicable or planned fields explicitly. SC-1.3 governs the prerequisites for multi-agent integration.
- **SC-1.3** *[mechanical]* The profile records the project's mode:
  - **Single-writer mode:** one production author writes at a time. The clauses listed for this mode in the applicability table below apply. Ownership and integration may use lightweight existing mechanisms appropriate to serialized work.
  - **Parallel mode:** multiple agents develop independently owned production scopes concurrently. The invariants of SC-1.4 and the starting set below apply from the first day. The other clauses are reached in steps, and the profile says which are in force.

  Before integrating production submissions from multiple concurrently active authors, establish the starting set below and a gate matrix (SC-5.8, SC-5.9). Existing facilities may satisfy these requirements. Independent investigation, isolated development and testing may proceed during adoption. Production integration may continue in single-writer mode until the required parallel controls are operational.
  **Starting set.** A project enters parallel mode with five controls, and adds the others when SC-7.4 calls for them:
  1. an ownership map (SC-3.1);
  2. an enforced memory and time limit on every job (SC-6.1);
  3. one list of capability requests (SC-4.2);
  4. one script that alone publishes, with an expected-base condition (SC-5.3, SC-5.5);
  5. no record file that every change has to edit (SC-7.2).

  The log of the publishing script is the receipt (SC-5.7). A separate system account, generation numbers and a store for receipts come later, unless an incident shows the need. Start with one steward and one consumer agent, and measure before adding a third.
- **SC-1.4** *[judgment]* Existing project-specific doctrines and architectural constraints remain in force, and project rules govern project-specific matters. Core neutrality remains mandatory, subject only to scoped exceptions approved under SC-2.4. Exclusive production write authority remains mandatory for the core or each approved module (SC-3.2, SC-3.3). Exact-candidate publication with candidate-bound evidence (SC-5.4 to SC-5.7) remains mandatory in both operating modes. An explicitly approved validation exception under SC-5.10 may modify a specific gate obligation, but shall be recorded against the exact candidate and shall not waive the publication authority, candidate identity, remaining validation obligations or expected-base condition. Material unresolved conflicts go to the project owner. Agents shall not introduce restrictions unsupported by applicable doctrine, an approved profile or a demonstrated technical dependency. Safeguard the affected operation and continue unaffected work.
- **SC-1.5** *[mechanical]* Each project records the doctrine version it has adopted. Changes to this text require the approval of the doctrine's owner and a new version number. Projects adopt new versions explicitly.

### Clause applicability by mode

| Clauses | Single-writer mode | Parallel mode |
| --- | --- | --- |
| SC-1.1 to SC-1.5, SC-2.1 to SC-2.4 | apply | apply |
| SC-3.2, SC-3.7 | apply | apply |
| SC-3.1 | apply, using a lightweight ownership map identifying core and consumer boundaries and the sole writer's authorized scope | apply |
| SC-3.3 to SC-3.5 | do not apply | apply |
| SC-3.6 | apply whenever production write or publication authority can be transferred or reclaimed | apply |
| SC-4.1, SC-4.2 | lightweight: the design record required by SC-4.3 and SC-4.6 may capture the need, the alternatives considered and the acceptance criteria | apply |
| SC-4.3 to SC-4.7 | apply | apply |
| SC-4.8 | do not apply | apply |
| SC-5.1 | do not apply | apply |
| SC-5.12, SC-5.13 | apply | apply |
| SC-5.2, SC-5.4, SC-5.6, SC-5.8 to SC-5.11 | apply | apply |
| SC-5.3, SC-5.5, SC-5.7 | apply, using lightweight existing facilities | apply, with protected publication |
| SC-6.1, SC-6.2, SC-6.4, SC-6.5 | apply | apply |
| SC-6.3 | apply to any locks, assignments and pending candidates that exist | apply |
| SC-7.1 to SC-7.6 | apply | apply |

## 2. Architectural neutrality

- **SC-2.1** *[review]* The core shall implement reusable, consumer-independent mechanisms. Consumer-specific policies, semantics and configuration shall reside in the consumer specification, or in an extension boundary declared in the project profile. A project may declare that no extension boundary exists besides the consumer specification.
- **SC-2.2** *[mechanical, review]* The core shall not contain consumer-identity-dependent behaviour, hard-coded consumer policies, special cases, or mechanisms duplicated to serve one consumer. Mechanical checks, such as a scan of core sources for consumer names, shall run where they can detect a violation. Review covers what they cannot detect, such as hidden policy tables, identity-dependent state, or a rule of one consumer written without its name. A scan for names is therefore not sufficient: at adoption, and then at the interval the profile sets, an independent reviewer reads the whole core for knowledge of a single consumer.
- **SC-2.3** *[review]* New core functionality shall express a general capability with explicit semantics. Prefer simple, orthogonal and composable mechanisms. Avoid speculative or excessive generalization.
- **SC-2.4** *[judgment, mechanical]* A deliberate exception to neutrality requires the project owner's approval, a recorded justification, a named owner and a removal plan. Track exceptions in a register or equivalent existing record. Their scope and impact shall not increase without further approval.

## 3. Ownership and parallel development

- **SC-3.1** *[mechanical]* Each consumer shall have an assigned owner and an independent writable scope covering its specification, any approved extension artifacts, tests, corpora, documentation and development records. The ownership map covers every consumer-owned path, using explicit paths or unambiguous patterns. Every unlisted implementation path belongs to the core. Shared configuration, lockfiles and dependencies are treated as affecting every consumer.
- **SC-3.2** *[mechanical]* A single accountable core steward holds production write authority over the core and its public interfaces. Production core changes are implemented one at a time under that authority, except where modular stewardship is explicitly approved under SC-3.3.
- **SC-3.3** *[judgment]* The project owner may approve modular stewardship where a measured bottleneck justifies it after simpler improvements have been considered. Define module boundaries, interfaces and exclusive write authority per module. One lead steward remains accountable for coherence, shared interfaces and coordinated cross-module changes. Record the arrangement and justification in the profile.
- **SC-3.4** *[review]* Consumer agents may investigate core limitations and conduct isolated experiments. Experiments establish no approved interface and never reach the authoritative line through a consumer's scope. Production core changes are requested from the steward and integrated under its authority.
- **SC-3.5** *[judgment]* Agents shall develop, test and investigate independently wherever their ownership and resources permit. They shall continue useful unblocked work while awaiting capabilities or integration.
- **SC-3.6** *[mechanical]* Role assignments and write scopes are explicit records. A superseded assignment holds no publication authority. Authority moves only by an increasing generation number or equivalent fencing, never by timeout alone.
- **SC-3.7** *[review]* Core implementation, public interface and gate changes receive independent review proportionate to risk. New or materially changed mechanisms, major refactoring and material interface changes require design and implementation review. Routine bug fixes and minor corrections may use lightweight independent implementation review and applicable gates without separate architectural approval. A change counts as routine only under the profile's definition, for example no new or changed mechanism, no public interface change and no gate change. Where the definition does not settle it, the reviewer classifies the change; the author does not classify its own change unilaterally. Validation control changes follow SC-5.10.

## 4. Capability-driven evolution

- **SC-4.1** *[review]* A consumer needing functionality absent from the core shall submit a capability request stating:
  - the requirement and the evidence for it;
  - the underlying need, stated without reference to the consumer;
  - the existing mechanisms considered, and why they fall short;
  - the affected work and known dependencies;
  - proposed acceptance criteria;
  - a minimal reproducer where possible, or a realistic one when the context cannot be reduced.

  Failing to produce a minimal reproducer does not by itself show that a need is consumer-specific. A request may carry a working prototype from the requester's isolated copy. It is evidence for the design, not a proposed patch.
- **SC-4.2** *[mechanical]* All requests feed one capability registry. Each capability has one record owned by the steward, and each request has one record owned by its requester. Shared views of the registry are derived from these records.
- **SC-4.3** *[review]* Before adding a mechanism, the steward shall check whether an existing one can be extended or composed to meet the need. Needs that look alike but differ in semantics may receive separate primitives, with the reason recorded.
- **SC-4.4** *[review]* New capabilities shall preserve established consumer contracts by default. Consumer-specific activation shall be explicit where applicable. Intentional observable changes follow the approved compatibility and review policies (SC-4.7, SC-5.11). General internal improvements, optimizations and correctness fixes need not introduce artificial activation mechanisms.
- **SC-4.5** *[judgment]* Dependencies take precedence. Among ready and eligible capabilities, consider breadth and severity of blockage, age, reuse value, cost and project-owner priorities. Every open request is ordered in the queue, blocked by an identified dependency, or explicitly deferred with a recorded reason. Make the age of open requests visible through the existing capability registry. Age shall influence prioritization among ready and eligible requests to reduce avoidable starvation within available capacity and project priorities. Explicitly deferred requests remain deferred unless SC-7.3 permits reprioritization.
- **SC-4.6** *[review]* Every new or materially changed core mechanism, public interface change and compatibility exception receives independent review under SC-3.7. Review shall assess the semantic contract, generality, interaction with existing capabilities and relevant compatibility evidence.
- **SC-4.7** *[judgment]* The project owner approves changes to architectural contracts or interface policy, breaking interface changes, compatibility exceptions and changes to this doctrine's adoption. The steward decides new interface elements that break nothing, after independent review, and reports each one to the project owner in plain words with an example. The report informs; work does not wait for an answer. The project owner may overrule at any time, and the profile may reserve more decisions. Neutrality exceptions (SC-2.4) and project-specific approval requirements remain in force.
- **SC-4.8** *[mechanical]* A capability is available when its approved implementation has passed the integration gates and is present on the authoritative line. A consumer shall not publish work that depends on a capability that is not yet available.

## 5. Integration and regression safety

- **SC-5.1** *[mechanical]* Agents work in isolated working copies or equivalent environments, with independent mutable artifacts (generated files, build outputs and candidate-dependent state) and recoverable candidate state. Shared caches may be used where complete compatible keys and safe concurrent access prevent unrelated work from contaminating the candidate.
- **SC-5.2** *[mechanical]* The project maintains one authoritative line with a linear, validated history. Long-lived divergent branches are not used.
- **SC-5.3** *[mechanical]* Only the integration controller advances the authoritative line. In single-writer mode it may use lightweight existing deterministic facilities. In parallel mode, protect publication authority at the authoritative repository, for example through a separate account or a protected branch. Agent-side hooks give early feedback and do not by themselves enforce exclusive publication authority.
- **SC-5.4** *[mechanical]* The controller selects trusted ownership rules and gate policy from the authoritative base. The candidate shall not define its own acceptance criteria. Independently approved policy changes shall be checked against existing obligations and validate the proposed controls as applicable (SC-5.10).
- **SC-5.5** *[mechanical]* For each candidate, the controller:
  1. prepares the candidate on the current base in a clean environment;
  2. verifies ownership and role authority on the full candidate diff;
  3. runs the applicable gates on that exact revision and verifies candidate-bound approvals and validation evidence;
  4. publishes the validated candidate atomically, on condition that the base is unchanged.

  If the base changes, prepare the candidate again and establish valid evidence for its new base. Reuse earlier results only when their complete relevant inputs are shown to be unchanged.
- **SC-5.6** *[mechanical]* Every published revision satisfies all its applicable validation obligations, including any explicitly approved and recorded exceptions under SC-5.10. A submission, or a batch under SC-5.12, is published as one revision, unless each of its revisions was validated separately.
- **SC-5.7** *[mechanical]* Before publication, persist a validation receipt associating the candidate with its base, revision, gate policy version, toolchain and environment identity, results, approvals and authorized exceptions. Existing trusted integration records may serve as receipts. Audit the authoritative line for missing receipts and reconcile interrupted publication on recovery.
- **SC-5.8** *[mechanical]* A core change validates every supported consumer against its maturity profile, including applicable build and generation checks, behavioural regressions, compatibility, cross-capability interactions, and the performance and resource limits named in the profile. Unchanged build or generated outputs alone do not establish unchanged behaviour. Previously established mandatory milestones of in-development consumers remain protected.
- **SC-5.9** *[mechanical]* A consumer-local change validates the affected consumer and its declared dependents. When the impact is uncertain, the controller applies broader validation.
- **SC-5.10** *[review]* Changes to regression expectations, gates, thresholds or integration controls require independent approval. A failing gate blocks publication unless the project owner or an authorized delegate approves an explicit, scoped and recorded exception. No agent removes, skips, weakens or rebaselines an expectation to make its own candidate pass. The author shall not unilaterally approve a change to its own acceptance criteria.
- **SC-5.11** *[review]* An intentional observable change to a consumer requires approval from its owner or a designated reviewer acting under the approved project policy. For a compatible change, client acceptance is automatic when the applicable validation evidence meets the approved acceptance criteria in the profile.
- **SC-5.12** *[mechanical]* The cost of validating the core sets the pace of the core, so it is spent with care:
  - An **inert** core change lands on a short check: its own tests, the proof that no consumer's output and no executed shared code moved, and the core's unit tests. The controller computes that proof; the author does not declare it.
  - Every other core change is validated on all consumers (SC-5.8). Finished changes may wait and go through as one **batch**. The published record names each part.
  - If a batch fails, the part that causes it is taken out and the rest is validated again. A part that cannot be separated holds back only itself and what depends on it.
  - The profile states how long a ready change may wait for its batch. When that time is up, the batch is validated as it stands.
- **SC-5.13** *[review]* Where an external reference exists for a consumer, correctness is claimed against it, not against the author's or a reviewer's reading alone:
  - The profile names the reference, its version and how it is run.
  - The comparison uses the reference's own cases **and** generated ones, because the known cases only show what somebody thought of.
  - It compares results (trees, values), not only acceptance, where the reference allows it.
  - A reference tool is a witness. Where it disagrees with the governing standard, the difference is decided and recorded.
  - Order of trust: the standard, the external reference, the gates, the reviewer. A reviewer built on the same model as the author shares its blind spots.

## 6. Resource management and recovery

- **SC-6.1** *[mechanical]* Parallelism is limited by measured capacity and the host's resource policy. Two controls apply together:
  - **Admission.** Expensive validation, compilation and other resource-intensive work is admitted against live measurements. A fixed number of slots is only a ceiling.
  - **An enforced limit.** Every job an agent starts runs under a memory and time limit that ends it. Admission alone is not enough: a job that looks small can grow without bound. Runs on generated, deep or very long input are never exempt.
- **SC-6.2** *[judgment]* Only activities that require exclusive access are serialized. Preparation, investigation, testing and validation run concurrently where evidence and resources permit.
- **SC-6.3** *[mechanical]* Locks, assignments and pending candidates have identifiable owners and durable, recoverable state. Interrupted work and stale assignments are reconciled before authority transfers or publication resumes.
- **SC-6.4** *[mechanical, judgment]* Agent interruption or coordination-platform failure shall not discard accepted work, weaken validation or permit conflicting publication. Continue independent work where resources and authorized access permit. Publish only while trusted integration authority and required validation remain available. Otherwise, preserve pending candidates and resume publication after authority and state are reconciled. The trusted integration path should not depend on an external coordination platform unless the profile records that choice.
- **SC-6.5** *[mechanical, judgment]* Where several projects or agents share a host, each stops only the jobs it started. A job of another session that endangers the host is reported to that session and to the host's owner at once. The profile names how to reach them. Heavy jobs of all sessions on the host count against one budget.

## 7. Continuity and product priority

- **SC-7.1** *[review]* Durable engineering decisions, capability requests, task ownership, integration outcomes and resume information are recorded in the project's persistent records.
- **SC-7.2** *[review]* Independently owned records and derived shared indexes are preferred to frequently modified central bookkeeping files. Administrative state is kept to the minimum needed for continuity, auditability and coordination.
- **SC-7.3** *[judgment]* Product development, consumer support and core capability work take priority over coordination infrastructure, administration and governance. Deferred activities stay deferred unless they become a blocker or the project owner reprioritizes them.
- **SC-7.4** *[judgment]* Supporting infrastructure is introduced incrementally. It is improved or extended when measured contention, correctness risk, resource limits or coordination failures justify it.
- **SC-7.5** *[judgment]* Adoption reuses existing facilities without unnecessary tooling, repository restructuring or process. The profile may reference existing records, controls and tests without duplicating them. Introduce additional infrastructure incrementally under SC-7.4.
- **SC-7.6** *[judgment]* Controls earn their place. A new mechanical control names the incident or the measured cost that calls for it. At each review of the profile, look at the share of work that went into coordination, and at each control that has caught nothing since the last review: simplify it or remove it. The invariants of SC-1.4 are not subject to removal.

## Appendix A. Adoption profile

Each project maintains this profile in its repository. Populate applicable fields, preferably by reference to existing authoritative records or controls. A field that is not yet applicable to the active mode may be marked accordingly with a brief reason. The requirements in SC-1.3 govern the transition to concurrent production integration.

| Field | What to record | Clauses |
| --- | --- | --- |
| Doctrine version | the version adopted | SC-1.5 |
| Mode | single-writer or parallel, with applicable integration safeguards and prerequisites | SC-1.3 |
| Escalation authority | who resolves material ambiguities and unresolved conflicts | How to read, SC-1.4 |
| Shared core | its paths and public interfaces | SC-2.1 |
| Consumers | each consumer and its owner | SC-3.1 |
| Consumer specification | the designated artifact or artifacts where consumer semantics are declared | SC-2.1 |
| Extension boundaries | each declared boundary, or "none" | SC-2.1 |
| Neutrality checks | the mechanical checks that apply | SC-2.2 |
| Exceptions register | where neutrality exceptions are tracked | SC-2.4 |
| Ownership map | its location and format | SC-3.1 |
| Roles | core steward, lead steward if modular, reviewer, integration controller, project owner | SC-3.2, SC-3.3, SC-3.7 |
| Modular stewardship | approved boundaries, exclusive ownership, lead authority and measured justification, where applicable | SC-3.3 |
| Review and approval policy | review scope by risk, permitted delegated interface approvals, compatibility and validation exception authority | SC-3.7, SC-4.6, SC-4.7, SC-5.10, SC-5.11 |
| Authority records | where assignments live, and the fencing method | SC-3.6, SC-6.3 |
| Capability registry | its location and record format | SC-4.2 |
| Definitions | supported consumer, public interface element, routine change, automatic acceptance criteria | SC-3.7, SC-4.6, SC-5.8, SC-5.11 |
| Integration controller | its implementation, where the authoritative line lives, how publication is protected | SC-5.3 |
| Gate matrix | change scope mapped to gates | SC-5.8, SC-5.9 |
| Maturity profiles | the levels and the gates for each | SC-5.8 |
| Performance and resource limits | the thresholds and their measurement conditions | SC-5.8 |
| Receipts and audit | where candidate evidence is recorded, how receipts are bound to revisions, and how the audit and recovery run | SC-5.7 |
| Resource policy | memory ceiling, the enforced limit of a job and the tool that applies it, build admission, disk retention, who else uses the host and how to reach them | SC-6.1, SC-6.5 |
| External references | per consumer: the reference, its version, how it is run, and the decided differences | SC-5.13 |
| Batches | how an inert change is proven, and how long a ready change may wait | SC-5.12 |
| Core audit | the interval of the whole-core reading, and its last date | SC-2.2 |
| Records | where decisions, requests, resume state and change records live | SC-7.1, SC-7.2 |
| Enforcement map | for each applicable mechanical constraint, the existing or dedicated check that verifies it | all |

## Appendix B. Changes from version 1.4

The structure and the clause IDs of 1.4 are kept. New clauses take new numbers.

| Clause | Change |
| --- | --- |
| SC-1.3 | a starting set of five controls; the rest comes when it is needed; start with one steward and one consumer agent |
| SC-2.2 | a scan for names is not sufficient; the whole core is read at intervals |
| SC-4.1 | a request may carry a prototype as evidence |
| SC-4.7 | the steward decides interface additions that break nothing, after review, and reports them; the owner can overrule |
| SC-5.6, SC-5.12 (new) | a short check for inert changes; batches for the others |
| SC-5.13 (new) | correctness is claimed against an external reference where one exists |
| SC-6.1 | every job has an enforced limit, besides admission |
| SC-6.5 (new) | rules for a host that several projects share |
| SC-7.6 (new) | a control that catches nothing is simplified or removed |

### Revision history

| Version | Revision author | Summary |
| --- | --- | --- |
| 1.0 | Codex | Original project-neutral shared core doctrine |
| 1.1 | Claude | Stable clauses, enforcement classes, explicit integration guarantees and adoption profile |
| 1.2 | Codex | Consolidation of v1.1 with the reviewed applicability, governance, scalability and implementation clarifications |
| 1.3 | Claude | Clause applicability by mode, precedence of core guarantees, classification of routine changes, request starvation rule and independent integration path |
| 1.4 | Codex | Final clarification of invariant publication guarantees, single-writer ownership and authority transfer, and achievable starvation prevention |
| 1.5 (proposal) | Claude | Cost of validation, external references, enforced limits and a smaller start, from practice in a first project |
