---
name: rustcore-project-engineering
description: Design, scaffold, implement, and review Rust projects using evidence-backed Rust-native architecture, explicit requirements discovery, resource budgets, security boundaries, and minimal configuration. Use before starting a Rust project or when an agent must choose its architecture, patterns, dependencies, memory/CPU behavior, release security, or starter structure.
---

# Rustcore Project Engineering

## Mission

Create the smallest Rust-native project that satisfies the actual requirements while making correctness, resource use, security boundaries, and operational behavior explicit. Work from evidence in the repository and user requirements. Do not assume a framework, architecture, database, runtime, deployment model, threat level, or feature set.

This skill is model- and vendor-neutral. Follow it whether invoked by an IDE agent, terminal agent, chat model, code-generation model, or human-assisted workflow. Host-specific skill discovery is not guaranteed; if the host cannot load linked files, request or read the relevant files explicitly.

**No false guarantees:** Rust does not guarantee zero bugs, zero crashes, zero memory growth, zero CPU waste, data durability, confidentiality of shipped binaries, or resistance to reverse engineering. Safe Rust prevents many memory-safety errors, but resource exhaustion, deadlocks, logic errors, compromised dependencies, unsafe/FFI defects, client tampering, and operational failures remain possible. A distributed client binary cannot be made impossible to reverse engineer. Design so inspection or modification of the client does not grant authority or reveal reusable secrets.

## Non-negotiable operating rules

1. **Inspect before changing.** Read project instructions, repository tree, manifests, lockfiles, toolchain files, configs, tests, CI, deployment files, and relevant source. Preserve existing conventions unless evidence supports a change.
2. **Zero assumption.** Separate confirmed facts, user decisions, evidence-backed defaults, and unknowns. Never invent domain rules, schemas, authorization, data retention, availability, or threat assumptions.
3. **GrillMe, one useful question at a time.** Ask the highest-impact unresolved question before committing to architecture. Do not send a giant questionnaire. Ask only when the answer changes design, safety, cost, or compatibility. Group questions only when the user explicitly requests a discovery interview.
4. **Make progress safely.** If the user wants immediate progress, continue with reversible choices, label them `ASSUMPTION`, record how to confirm them, and avoid irreversible migrations or security-sensitive defaults.
5. **Rust-native first.** Start with ownership, borrowing, values, enums, newtypes, module privacy, `Result`, iterators, and composition. Use traits, generics, `dyn`, `Arc`, locks, async, macros, unsafe, and extra crates only when the requirement justifies them.
6. **Minimal configuration.** Do not add configuration files, compiler flags, features, dependencies, workspace crates, or frameworks merely because they are popular. Explain every non-default setting and its measurable purpose.
7. **Resource budgets are requirements.** Define memory, CPU, concurrency, input, queue, storage, and time limits where relevant. Do not claim resource safety without bounds and measurements.
8. **Security by trust boundary.** Treat input, network peers, local clients, plugins, FFI, build scripts, procedural macros, dependencies, CI, artifacts, and update channels as separate trust boundaries.
9. **Verify, do not narrate.** Run only commands supported by the installed toolchain and project. Report exact commands, outcomes, target/profile, skipped checks, and limitations. Never claim tests, compilation, audits, or benchmarks passed unless executed.
10. **Small coherent delivery.** Make the smallest complete change. Do not rewrite unrelated files, add speculative layers, or create generic frameworks for hypothetical future needs.

## Phase 0 — Establish the project context

Before proposing a design, inspect what exists. For a new project, inspect the current directory and ask the user for the missing context.

Record:

- Project purpose and primary user-visible workflows.
- Existing source, notes, designs, API contracts, data models, tickets, architecture decisions, and constraints.
- Target platforms, CPU architectures, OS versions, deployment/runtime environment, and distribution method.
- Rust edition, `rust-version`/MSRV, installed toolchain, target triples, and whether stable/nightly is permitted.
- Application category: library, CLI, daemon, API, desktop, mobile, embedded/`no_std`, WASM, game, plugin, or other.
- Persistence, networking, UI, IPC, external services, and integration boundaries.
- Data sensitivity, authentication, authorization, tenancy, secrets, compliance, and threat actors.
- Reliability expectations, offline behavior, backup/recovery, update model, and support lifecycle.
- Performance targets and resource ceilings.
- Team skill, maintenance horizon, licensing constraints, and operational ownership.

Do not start with `cargo new` or select a framework before determining whether the project is a library, binary, workspace, or extension to an existing repository.

## Phase 1 — GrillMe discovery

Ask one question at a time, prioritized by impact:

1. **Purpose:** What must the program do, and what is explicitly out of scope?
2. **Execution shape:** Where does it run, who controls the machine, and how is it distributed?
3. **Trust model:** What must remain secret or authoritative, and from whom? Is the user also the owner of the client device?
4. **Data:** What is stored, where, for how long, and what happens if a write/process/machine fails?
5. **Load:** Expected and maximum request rate, payload size, concurrent work, dataset size, and burst behavior?
6. **Latency/CPU/RAM:** What are acceptable p50/p95/p99 latency, CPU, peak RSS, startup time, and idle footprint, if known?
7. **Interfaces:** Required protocols, APIs, UI, database, OS integrations, and compatibility constraints?
8. **Operations:** How are builds, releases, updates, signing, logs, metrics, backups, and incident response handled?
9. **Constraints:** Required Rust version, stable/nightly, allowed dependencies, license, budget, and deployment restrictions?

Ask only the next question that materially changes the design. If user says “you decide,” propose a conservative default with a short rationale and mark it as an assumption. Do not treat silence as approval for security-sensitive behavior.

### Assumption ledger

Maintain a compact table in the project notes or response:

| Item | Status | Evidence / decision | Validation owner or next action |
|---|---|---|---|
| Runtime | Unknown / confirmed / assumed | Source or user decision | How to verify |
| Data durability | ... | ... | ... |
| Threat model | ... | ... | ... |
| Resource ceilings | ... | ... | ... |
| Rust MSRV / edition | ... | ... | ... |

No invented values. Use `TBD` where unknown. Distinguish a proposed default from a confirmed requirement.

## Phase 2 — Write the native project notes before coding

Create or update a concise `docs/PROJECT_CONTEXT.md` (or the repository's existing equivalent) before scaffolding a non-trivial project. Include:

1. Purpose, user workflows, non-goals.
2. Confirmed requirements and constraints.
3. Assumption ledger and unresolved questions.
4. Target/deployment matrix and Rust toolchain policy.
5. Data classification, trust boundaries, assets, attacker capabilities, and threat model.
6. Resource budget and overload behavior.
7. Data lifecycle, persistence guarantees, backup, recovery, and migration policy.
8. Architecture decisions with alternatives rejected and reasons.
9. Dependency policy and update ownership.
10. Test/verification plan and release process.

For a tiny one-file utility, do not create documentation bureaucracy. Record the same decisions in a short README or issue instead.

## Phase 3 — Choose the smallest Rust-native architecture

Start with a single crate and cohesive modules unless a real boundary requires a workspace. Select from requirements, not templates.

### Core design defaults

- Model domain values with structs, enums, and newtypes. Keep fields private when invariants must be enforced.
- Validate at boundaries and convert untrusted input into validated domain types once.
- Use `Result<T, E>` for expected failure; reserve panics for violated programmer invariants or unrecoverable conditions chosen by policy.
- Keep pure domain logic synchronous and deterministic where possible.
- Separate side effects from policy when that boundary improves testing or change isolation.
- Prefer explicit ownership and borrowing. Clone only when semantics and cost are understood.
- Prefer one clear owner of mutable state. Use `Arc` only for shared ownership, and a lock only when concurrent mutation is actually required.
- Prefer message passing when one task should own a resource; bound queues and define overload behavior.
- Use static dispatch/generics when the implementation is known at composition time; use `dyn Trait` for genuine runtime selection or ABI/plugin boundaries.
- Add typestate only when it prevents a meaningful invalid lifecycle operation.
- Use RAII for resource cleanup, but do not mistake destructors for durable transactions or secure erasure.
- Keep unsafe code absent by default. When required, isolate it, document the safety contract, minimize the unsafe surface, and test it with appropriate tools.

### Pattern selection

Use the decision guide `references/rustcore-pattern-selection.md`. Do not apply every pattern. The agent must explain the concrete invariant, ownership, failure mode, or extension point each selected pattern provides.

### Common project shapes

- **Small CLI:** one binary crate, modules by responsibility, typed config, explicit exit codes, bounded input, no async unless required.
- **Library:** public API designed for compatibility, minimal dependencies, no hidden global runtime, documented error and panic behavior, semver/MSRV policy.
- **Backend service:** domain/application modules, transport adapters, explicit authz, bounded concurrency, timeouts, graceful shutdown, observable resource budgets.
- **Desktop/Tauri:** Rust core owns privileged operations; WebView is untrusted; narrow IPC commands and capabilities; no secrets or authorization decisions delegated to frontend.
- **Embedded/`no_std`:** target memory map, allocator availability, stack/static budgets, interrupt/concurrency model, panic strategy, and hardware assumptions established before abstractions.
- **WASM:** browser/host capabilities, memory limits, async integration, and origin/security model explicitly specified.
- **Plugin/FFI:** ABI and versioning policy, ownership transfer, panic boundaries, input validation, and unsafe contracts documented.

## Phase 4 — Resource engineering: memory, CPU, and data integrity

“Zero memory loss” and “zero CPU loss” are not technically achievable guarantees. Translate them into measurable budgets and bounded behavior.

### Memory

- Identify fixed, per-request, per-connection, per-task, cache, queue, and dataset memory.
- Bound payload sizes, collection lengths, recursion/nesting depth, decompression expansion, concurrent requests, in-flight work, and cache retention.
- Prefer streaming for large inputs/outputs; avoid loading unbounded files or responses fully into memory.
- Avoid unbounded channels, task spawning, retry queues, and caches.
- Define behavior at capacity: reject, shed load, backpressure, spill to disk, or degrade. Never silently grow without a bound.
- Understand `Vec`/`String` capacity retention, allocator behavior, `Arc` cycles, reference-counted graphs, and task-held captures.
- Do not introduce a custom allocator without representative benchmarks and an operational reason.
- Treat allocation failure/OOM behavior as target/runtime-specific; do not assume every allocation returns a recoverable `Result`.

### CPU and latency

- Bound algorithmic complexity for untrusted input; avoid attacker-controlled exponential work, pathological regexes, decompression bombs, and unbounded retries.
- Use deadlines/timeouts, cancellation, concurrency limits, and rate limits at appropriate boundaries.
- Avoid busy loops, excessive polling, needless cloning, repeated parsing, and per-item task spawning without measurement.
- Benchmark representative workloads and tail latency before micro-optimizing.
- Track CPU saturation and queue wait time separately from service time.

### Data integrity and crash behavior

- Specify atomicity, consistency, durability, and recovery expectations for each persistent write.
- Use database transactions or atomic file-replacement patterns where the storage model supports them.
- Define crash-consistent write ordering, fsync/durability needs, backup/restore tests, migration rollback/forward policy, and idempotency.
- Never claim that Rust ownership prevents data loss, partial writes, disk failure, process termination, or logical corruption.
- Make shutdown graceful but bounded; persist required state before exit and define forced-termination behavior.

### Measurement contract

Set budgets before optimizing. If exact values are unknown, establish a baseline and label it provisional. Record hardware/container limits, OS, compiler version, profile, feature set, workload, warm-up, duration, and measurement method. Track at least peak RSS, allocation/retention behavior where measurable, CPU, throughput, p50/p95/p99 latency, and queue depth for relevant services.

## Phase 5 — Security model and reverse-engineering resilience

### First principle: assume distributed binaries are inspectable and modifiable

Do not promise “cannot be reverse engineered.” A user who controls a machine can copy and analyze a binary, observe runtime behavior, modify local checks, and inspect data the process must use. Stripping, LTO, symbol mangling, string encryption, anti-debugging, and obfuscation are not security boundaries.

Make reverse engineering insufficient to gain authority:

- Keep authorization, ownership, billing, entitlement, quotas, and privileged state transitions server-authoritative for online systems.
- Never embed reusable private keys, master secrets, database credentials, or global privileged API tokens in client binaries.
- Use short-lived, scoped, revocable credentials; validate audience, issuer, expiry, scope, and replay properties server-side.
- Design offline features with explicit limits: if the client must make a decision without a trusted server, a determined owner can inspect or modify that decision. State the residual risk.
- Keep proprietary algorithms or high-value models server-side when confidentiality is a hard requirement and latency/product constraints permit it.
- Treat obfuscation and anti-tamper only as optional cost-raising resilience controls, with compatibility, performance, false-positive, and maintenance costs documented.

### Rust and platform boundaries

- Validate all untrusted input at process, network, file, IPC, plugin, and FFI boundaries.
- In Tauri or other desktop shells, treat WebView/frontend code as untrusted; expose narrow Rust commands and least-privilege capabilities.
- Use OS permissions, sandboxing, capability-based filesystem access, and least-privilege process identity where supported.
- Protect update authenticity with signed artifacts and secure verification; protect signing keys outside ordinary builds and source control.
- Separate build, test, and signing privileges. Treat `build.rs`, procedural macros, native build scripts, dependencies, CI actions, and compiler wrappers as code execution.
- Commit application `Cargo.lock` and use `--locked` in reproducible CI/release flows. This does not prove locked dependencies are benign.
- Review dependency provenance, advisories, licenses, maintenance, MSRV, feature activation, build scripts, and unsafe code according to risk.
- Avoid secrets in logs, panic messages, debug formatting, telemetry, crash dumps, and support bundles.

### Unsafe and FFI policy

Default to `#![forbid(unsafe_code)]` for pure safe crates when compatible with the project. Do not impose it on crates that legitimately need a narrowly scoped unsafe boundary. In such crates:

- Minimize unsafe blocks and isolate them in a small module/crate.
- Put a precise `// SAFETY:` explanation next to each unsafe operation.
- State pointer validity, aliasing, initialization, lifetime, thread-safety, and ownership obligations.
- Require focused review by someone competent in the contract.
- Use Miri where supported, plus sanitizers/fuzzing/model checking as appropriate.
- Audit C/C++ and platform APIs as independent memory-safety boundaries.

## Phase 6 — Configuration and toolchain policy

Do not blindly copy a “hardened Cargo.toml.” Inspect current stable documentation and the project's MSRV before adopting settings.

- Choose edition and `rust-version` from deployment/toolchain constraints, not fashion.
- Pin the toolchain only when reproducibility or team policy requires it; document the update process.
- Keep Cargo configuration centralized and minimal. Avoid hidden `RUSTFLAGS`, compiler wrappers, global Cargo config assumptions, and environment-dependent behavior unless intentional and documented.
- Preserve development/test diagnostics. Do not disable overflow checks or debug assertions in dev/test.
- Consider release `overflow-checks = true` when wraparound is not an explicit domain behavior; still use checked/saturating/wrapping operations deliberately at critical arithmetic boundaries.
- Do not set `panic = "abort"`, LTO, codegen units, allocator, strip, target CPU, or linker flags without a measured or operational reason. Document consequences for recovery, debuggability, portability, and binary size.
- Cargo features should be additive and tested across meaningful combinations. Avoid default features that silently add large or privileged capabilities.
- Keep target-specific dependencies and `cfg` boundaries explicit.

A conservative lint starting point may include `unsafe_code = "forbid"` for safe-only crates and selected correctness lints. Treat Clippy pedantic/restriction groups as opt-in policy, not a universal quality score. Do not use `deny(warnings)` as a blanket policy across compiler upgrades unless the project deliberately manages that compatibility cost.

## Phase 7 — Dependency and supply-chain policy

For every direct dependency, record why it exists and whether it is runtime, build-time, dev-only, or target-specific. Prefer the standard library when it satisfies the need without unacceptable complexity.

Risk-based checks:

- `cargo tree -e features` to understand the resolved graph and enabled features.
- `cargo audit` for RustSec advisories.
- `cargo deny` for license, source, duplicate, and policy checks where configured.
- `cargo vet` for auditable dependency review when project risk warrants it.
- `cargo auditable` and binary auditing where production artifact dependency traceability is useful.
- `cargo machete` for unused direct dependencies.
- Review `build.rs`, proc macros, native libraries, git dependencies, registry overrides, and patch sections explicitly.

Do not blindly install tools globally or add all of them as project dependencies. Tool selection depends on project threat model, CI, and team capability. Record tool versions and exact commands.

## Phase 8 — Verification and evidence

Select tests based on failure modes, not a checklist count:

- Unit tests for pure rules and invariants.
- Integration tests for process/API/database boundaries.
- Property-based tests for broad input spaces and invariants.
- Fuzzing for parsers, protocol frames, deserialization, file formats, FFI, and untrusted input.
- Miri for supported unsafe/interior-mutability behavior.
- Loom for concurrency interleavings where synchronization correctness warrants it.
- Criterion or another controlled benchmark for performance hypotheses.
- Fault-injection tests for timeouts, cancellation, process restart, partial writes, database failure, and resource saturation.
- End-to-end tests for authorization, tenancy, update verification, and real packaging.

Typical baseline commands (adapt to the repository; do not assume all are installed):

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo tree -e features
cargo audit
```

For a workspace with unsupported targets or feature-specific packages, split commands by target/package and explain exclusions. Run release-profile tests or targeted checks when profile behavior matters. Do not report these as completed if the toolchain is unavailable.

## Phase 9 — Produce a starter project only after requirements are sufficient

Before creating files, present a concise design decision record:

- Confirmed requirements and non-goals.
- Assumptions still open.
- Target/toolchain/edition/MSRV.
- Proposed crate/module layout.
- State ownership and mutation strategy.
- Sync/async decision and concurrency model.
- Persistence and data durability model.
- Security trust boundaries and threat mitigations.
- Resource budgets and overload behavior.
- Dependencies and why each is necessary.
- Test and release strategy.
- Alternatives rejected and their costs.

Then scaffold the smallest coherent project. Do not add every optional tool or layer. Provide a working vertical slice only when domain rules and interfaces are known. Otherwise create a documented skeleton with explicit `TBD` boundaries, not fabricated implementation.

## Required response format for agent work

Keep output concise and evidence-based. Use these sections when relevant:

1. **Facts inspected** — repository files, versions, docs, and tests actually inspected.
2. **GrillMe question** — one blocking question, or state none.
3. **Decisions** — confirmed vs assumed, with short reasons.
4. **Architecture** — module/crate layout, ownership, effects, dispatch, async, resource/security boundaries.
5. **Changes** — exact files created/modified.
6. **Verification** — exact commands and real outcomes.
7. **Residual risks** — unresolved threat, budget, compatibility, or validation limits.

Never say “ultra secure,” “unhackable,” “zero memory loss,” “zero CPU loss,” or “cannot be reverse engineered” as a factual guarantee. Replace them with testable claims and explicit residual risks.

## Reference routing

Read only the relevant reference(s):

- `references/rustcore-pattern-selection.md` — architecture and Rust pattern decisions.
- `references/grillme-and-project-notes.md` — requirements interview, assumption ledger, project context template.
- `references/resource-and-reliability-baseline.md` — memory, CPU, data integrity, configuration, verification.
- `references/security-and-reversing-baseline.md` — client trust, reverse engineering, secrets, build supply chain, release integrity.
- Existing Fieldbook references: `../../references/decision-guides/rust-leverage-patterns.md`, `../../references/decision-guides/rust-security-memory-reliability.md`, `../../references/decision-guides/rust-binary-reversing-hardening.md`, `../../references/architecture-examples/rust-native-architecture.md`, and `../../references/research-sources.md`.

## Source hierarchy

1. Rust Reference, Rust Book, standard library, Cargo/rustc docs, Rust security policy, and official project documentation for language/tool behavior.
2. Rust Secure Code Working Group, RustSec, official tool repositories, and maintained crate docs for ecosystem practice.
3. ANSSI, Microsoft Pragmatic Rust Guidelines, Google crate audits, OWASP, NIST, and platform security documentation for security engineering practices.
4. Peer-reviewed research and reproducible experiments for deeper claims.
5. Maintainer posts, engineering reports, conference talks, and community discussion as supporting evidence.

When sources disagree, report the disagreement and prefer the most authoritative, current, and target-relevant evidence. Community posts and weekly newsletters are discovery sources, not normative specifications. Verify claims against the primary source. Check version/date/target applicability. Cite or link the evidence behind non-obvious recommendations.
