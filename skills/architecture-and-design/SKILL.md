---
name: architecture-and-design
description: Use when structuring Rust modules, crates, workspaces, domain boundaries, state ownership, application use cases, or ports-and-adapters architecture.
---

# Architecture and design

## Start from Rust's model, not a translated class diagram

Before selecting layers or patterns, inspect the existing project and identify domain invariants, side effects, state ownership, mutation paths, deployment model, and team constraints. Rust architecture should make ownership and mutation explicit. Prefer values, enums, newtypes, cohesive modules, composition, and functions. Add traits, dynamic dispatch, shared ownership, locks, async, and crate boundaries only when a concrete requirement justifies them.

Read [Rust-native architecture](../../references/architecture-examples/rust-native-architecture.md) for the decision framework, [Rust leverage patterns](../../references/decision-guides/rust-leverage-patterns.md) for proven type/ownership/dispatch/concurrency techniques and trade-offs, and [repository case studies](../../references/architecture-examples/project-case-studies.md) for observed patterns from the supplied repositories.

## Practical default

- Begin with one crate and cohesive modules. Split crates for stable APIs, independent reuse, feature/build isolation, security/platform boundaries, or team ownership.
- Keep domain invariants independent from HTTP, SQL, environment variables, UI frameworks, and runtime details.
- Use traits at real polymorphic or effect boundaries. Prefer generic/static dispatch when implementations are known at composition time; use `dyn Trait` when runtime selection is required.
- Use enums for closed state/command sets; newtypes for identifiers and validated values; private fields to protect invariants. Consider typestate only for meaningful lifecycle protocols.
- Prefer explicit constructor injection and a clear composition root over service locators or hidden DI containers.
- Use one clear owner for mutable state. Avoid pervasive `Arc<Mutex<T>>`; consider message passing when one task can own the state. Use `Cow`/copy-on-write only when borrowed/shared reads dominate and cloning behavior is understood.
- Keep domain calculations synchronous unless they genuinely perform async I/O.
- Use ports/adapters when they protect meaningful policy from external effects. Do not create a repository trait for every table by reflex.
- Keep transport DTOs, persistence rows, and domain types separate when their semantics or evolution differ; map at the boundary.

## SOLID in Rust

Apply SOLID as a set of design questions, not a mandatory class structure. Single responsibility maps to cohesive modules/types; open/closed may use enums for closed variants or traits for extension; Liskov requires semantic trait contracts; interface segregation favors capability-sized traits; dependency inversion belongs at real effect boundaries. Composition and ownership are more central than inheritance.

## Clean Architecture in Rust

Clean Architecture's dependency rule can be useful, but its concentric layers are not a required directory hierarchy. A small service may need only domain modules, a few use-case functions, and direct SQL queries. A large platform may justify separate crates for domain models, interfaces, adapters, runtime, and applications. The correct granularity follows stable boundaries and change patterns, not the diagram.

## Decision and review requirements

For a non-trivial design, document: the state owner, mutation model, external-effect boundaries, dispatch choice, async choice, crate/module split rationale, error translation, and testing strategy. Challenge unnecessary `Arc<Mutex<_>>`, `Box<dyn Trait>`, blanket repository traits, service objects, async wrappers, and micro-crates.

See also:
- [Modular service layout](../../references/architecture-examples/modular-service-layout.md)
- [Anti-patterns](../../references/anti-patterns/rust-anti-patterns.md)
- [Rust leverage patterns](../../references/decision-guides/rust-leverage-patterns.md)
- [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
