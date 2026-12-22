---
name: rust-fundamentals
description: Use when reasoning about Rust ownership, types, lifetimes, traits, errors, modules, concurrency traits, or unsafe code.
---

# Rust fundamentals

Inspect the project's edition and MSRV first. Rust's compiler is part of the feedback loop; do not solve ownership friction by cloning indiscriminately, adding `'static`, or using interior mutability without a reason.

## Core decisions

- **Ownership:** give each value a clear owner. Borrow with `&T` for read-only access and `&mut T` for exclusive mutation. Return owned data when it must outlive the input. Prefer borrowing in hot paths only when it keeps the API simple.
- **Moves and `Copy`:** moves transfer ownership. Implement `Copy` only for small, trivially duplicable value types whose duplication semantics are unsurprising. `Clone` may allocate or be expensive.
- **Lifetimes:** annotate only when relationships are not captured by elision. A lifetime describes validity relationships; it does not extend an object's lifetime. Do not add `'_`/named lifetimes mechanically.
- **Types:** model alternatives with enums, invariants with constructors/private fields, and identifiers with newtypes. Prefer `Option<T>` for absence and `Result<T, E>` for recoverable failure.
- **Traits:** use generics/static dispatch for compile-time polymorphism and `dyn Trait` for runtime heterogeneity or object-safe plugin boundaries. Traits should describe behavior owned by a meaningful abstraction, not mirror every struct method.
- **Errors:** libraries should expose actionable typed errors and preserve sources. Applications may add context and map errors to protocol/UI boundaries. Reserve panic for violated internal invariants or unrecoverable programmer errors; do not use it for routine input/database/network failure.
- **Iterators and closures:** prefer iterator adapters when they clarify transformations. Use explicit loops when early exits, mutation, or debugging are clearer.
- **Modules/macros:** use modules for privacy and cohesion. A macro is justified when ordinary functions, generics, or derive macros cannot express repeated syntax without obscuring diagnostics.
- **Smart pointers:** `Box<T>` for ownership indirection; `Rc<T>` for single-thread shared ownership; `Arc<T>` for cross-thread shared ownership. `Cell`/`RefCell` and `Mutex`/`RwLock` provide interior mutability with different runtime/thread guarantees.
- **Concurrency:** `Send` means ownership can move across threads; `Sync` means shared references can be sent across threads. Let the compiler enforce these bounds rather than bypassing them.

## Unsafe Rust

Default to safe Rust. Use `unsafe` only when a documented invariant cannot be expressed safely and the benefit is material (for example, a carefully measured low-level primitive or FFI boundary). Minimize the unsafe block, keep safe wrappers around it, document the safety preconditions immediately, validate pointer provenance/alignment/initialization/aliasing/lifetime requirements, and test boundary conditions. `unsafe` does not disable all Rust checks and does not make incorrect assumptions safe. Review every unsafe block when surrounding code changes.

## Example and references

See [`../../references/code-examples/domain-crud/`](../../references/code-examples/domain-crud/) for newtypes, enums, `Result`, trait boundaries, and unit tests. See the [anti-patterns guide](../../references/anti-patterns/rust-anti-patterns.md).
