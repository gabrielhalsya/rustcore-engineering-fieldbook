---
name: rustcore-engineering-fieldbook
description: Route Rust engineering tasks to focused guidance for language design, architecture, persistence, APIs, async systems, security, testing, and application platforms. Use when implementing, reviewing, refactoring, or planning Rust software.
---

# Rustcore Engineering Fieldbook — root router

Use this skill as an engineering decision framework, not as a command to apply every pattern. First inspect the actual repository, toolchain, `Cargo.toml`, edition, `rust-version`, feature flags, tests, deployment target, and existing conventions. Preserve working project decisions unless there is a concrete reason to change them.

## Workflow

1. Clarify the requested behavior and constraints from the task and repository. Do not invent schema, authorization, or business rules.
2. Load only the relevant focused skill(s) under `skills/`; read their referenced files when needed.
3. Prefer safe, idiomatic Rust. Make ownership, error behavior, concurrency, resource limits, and dependency boundaries explicit.
4. Compare options against requirements. State material trade-offs and avoid adding abstractions, crates, async, or layers without a real benefit.
5. Implement the smallest coherent change. Add or update tests and documentation.
6. Run project-appropriate formatting, lint, checks, tests, and security tooling. Report commands actually run and their limits; never claim a pass without execution.

## Routing

- New-project discovery, GrillMe, native project notes, starter architecture, resource budgets, configuration minimalism, and end-to-end Rustcore workflow: `skills/rustcore-project-engineering/SKILL.md` (read this first for new Rust projects).

- Ownership, types, traits, lifetimes, errors, unsafe, modules: `skills/rust-fundamentals/SKILL.md`.
- Simplicity, SOLID adaptation, trade-offs, dependencies: `skills/engineering-principles/SKILL.md`.
- Domain boundaries, layers, ports/adapters, crates/workspaces, and Rust leverage patterns: `skills/architecture-and-design/SKILL.md` plus `references/decision-guides/rust-leverage-patterns.md`.
- SQL, migrations, transactions, pools, CRUD and drivers: `skills/data-access/SKILL.md`.
- HTTP services, REST contracts, middleware, auth, OpenAPI: `skills/backend-and-api/SKILL.md`.
- Tokio, futures, synchronization, cancellation, shutdown: `skills/async-and-concurrency/SKILL.md`.
- Trust boundaries, secrets, dependencies, unsafe review, resilience: `skills/security-and-reliability/SKILL.md`; for shipped-binary reverse engineering, client tampering, release hardening, and signed updates also read `references/decision-guides/rust-binary-reversing-hardening.md`.
- Unit/integration/doc/property tests, quality commands, release checks: `skills/testing-and-quality/SKILL.md`.
- CLI, desktop, embedded, WebAssembly, cross-platform: `skills/application-development/SKILL.md`.

## Non-negotiable judgment

Never promise unhackable binaries, zero memory/CPU consumption, zero crashes, or zero data loss. Convert these goals into explicit trust boundaries, bounded resources, durability requirements, and measured SLOs.

Do not mechanically port C#/Java class hierarchies, DI containers, `IRepository<T>`, exceptions, or async conventions. Rust often favors enums, ownership, free functions, traits at actual boundaries, generics, composition, and explicit `Result`. SOLID is a vocabulary for responsibilities and dependencies, not a mandate for one trait per class. Prefer the simplest design that preserves correctness and future change options.

Examples and version labels are in `references/`. Check their assumptions against the target project before reuse. Database and agent-platform compatibility is nuanced; consult the decision guides and source register rather than assuming interchangeable support.
