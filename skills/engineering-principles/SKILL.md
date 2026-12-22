---
name: engineering-principles
description: Use when making engineering trade-offs, applying SOLID concepts, deciding whether an abstraction or dependency is justified, or reviewing maintainability.
---

# Engineering principles for Rust

## Apply principles, not templates

- **Single responsibility:** group behavior around one coherent reason to change. Rust modules/crates and focused types often provide the boundary; one trait per type is not a goal.
- **Open/closed:** use enums for a closed set of domain variants and traits for genuinely open extension points. Do not introduce dynamic dispatch merely to simulate inheritance.
- **Liskov substitution:** define trait contracts precisely, including error, cancellation, ordering, and resource semantics. A trait implementation must honor those semantics.
- **Interface segregation:** keep traits small enough for a meaningful role, but avoid fragmentation into dozens of trivial traits.
- **Dependency inversion:** put stable domain policy above I/O details. Inject ports where they are real test/separation boundaries; concrete construction at the composition root is often simpler than a DI container.

## Default engineering posture

Prefer explicit data flow, ownership, and error propagation. Use composition and enums before deep indirection. Make invalid states difficult to represent, but do not build a type-level framework for every rule. Keep dependencies few, audited, and feature-scoped. Measure before optimizing. Preserve useful context when converting errors. Design shutdown, timeouts, observability, and resource limits alongside request handling.

## Decision test for an abstraction

Create a trait, generic layer, repository, builder, or framework wrapper only when it delivers a concrete benefit: multiple real implementations, a stable architectural seam, a domain contract, test isolation unavailable otherwise, or reduced repeated complexity. Name that benefit and the cost. If there is only one implementation and no anticipated boundary, direct code is often clearer.

## Anti-patterns

Do not translate class hierarchies, service locator patterns, global mutable state, exception-driven control flow, or `IRepository<T>` wholesale. Do not use `.clone()` to silence the borrow checker without understanding ownership. Do not swallow errors with `unwrap_or_default()` where absence/failure matters. Do not add `async` to CPU-bound synchronous work just to appear modern.

See [anti-patterns](../../references/anti-patterns/rust-anti-patterns.md), [architecture layout](../../references/architecture-examples/modular-service-layout.md), and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).
