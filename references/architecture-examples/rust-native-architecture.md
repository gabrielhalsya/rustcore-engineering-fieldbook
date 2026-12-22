# Rust-native architecture: design from ownership and data flow

This guide is the architectural baseline for the Fieldbook. Rust is a systems language with its own ownership, borrowing, type, module, and concurrency model. Do not begin by drawing a class diagram and translating each class into a `struct` plus `impl`.

## 1. Start with the shape of state and its owner

For each important piece of state, answer:

1. Who creates it?
2. Who owns it and controls mutation?
3. Which parts only borrow it?
4. Which operations require shared ownership, and why?
5. Does it cross a thread, task, process, or serialization boundary?
6. What invariants must remain true?

Prefer one clear owner and borrowed access over pervasive `Arc<Mutex<T>>`. Use `Arc` when multiple owners genuinely need shared lifetime; add `Mutex`/`RwLock` only when mutation must be shared. Consider message passing or an actor/task owner when it reduces shared mutable state. `Rc<RefCell<T>>` is a single-threaded runtime-borrowing tool, not a default application architecture.

## 2. Model domain states with types

Use enums for closed sets of states and commands, newtypes for identifiers and validated values, and private fields plus constructors/methods to protect invariants. Make illegal states difficult to represent. Avoid `String` flags, boolean mode parameters, and loosely related optional fields when a sum type is clearer.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountId(u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAddress(String);

impl EmailAddress {
    pub fn parse(value: impl Into<String>) -> Result<Self, EmailError> {
        let value = value.into();
        let valid = value.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty() && domain.contains('.') && !domain.starts_with('.')
        });
        if valid { Ok(Self(value)) } else { Err(EmailError) }
    }

    pub fn as_str(&self) -> &str { &self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmailError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountStatus {
    PendingVerification,
    Active,
    Suspended { reason: SuspensionReason },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuspensionReason { FraudReview, UserRequest, PolicyViolation }
```

The email check above is deliberately illustrative, not a complete RFC email validator. Real validation policy belongs to product requirements and may include normalization, internationalized addresses, and confirmation workflows.

## 3. Prefer functions and cohesive modules before service objects

A Rust module is a useful encapsulation boundary: it controls visibility, keeps related types/functions together, and can expose a small public API. A stateless use case can be a function. A stateful component can be a struct whose fields represent the state it owns. Do not create a one-method trait and heap-allocated service object for every operation.

Use traits when they express a meaningful capability, support multiple real implementations, define a reusable generic contract, or establish a test/IO boundary. Traits are not mandatory counterparts to every class/interface in an OOP design.

## 4. Static dispatch first when the implementation is known

Use generics and `impl Trait` for compile-time polymorphism and monomorphization when concrete types are known at composition time. Use `dyn Trait` when runtime selection, heterogeneous collections, plugin boundaries, or ABI-like indirection justify it. Dynamic dispatch may require `Box`, `Arc`, object-safe methods, and lifetime management. Neither approach is universally better.

```rust
pub trait Clock {
    fn now_unix_ms(&self) -> u64;
}

pub struct ExpiryPolicy<C> {
    clock: C,
}

impl<C: Clock> ExpiryPolicy<C> {
    pub fn new(clock: C) -> Self { Self { clock } }

    pub fn is_expired(&self, expires_at_ms: u64) -> bool {
        self.clock.now_unix_ms() >= expires_at_ms
    }
}
```

The generic form is simple and statically dispatched. If a runtime-configured collection of clock implementations is required, a trait object may be justified instead.

## 5. Put boundaries at effects, not at every function

Pure domain calculations should not know about HTTP, SQL, filesystem paths, environment variables, or a specific async runtime. Put effectful adapters at the edge. The application layer coordinates policy and effects. However, a small CRUD service can call SQLx directly if an extra repository trait only forwards the same call and creates no useful seam.

A practical dependency direction is:

- transport/UI/CLI adapters translate external input into application commands;
- application use cases coordinate workflows and ports where useful;
- domain modules own invariants and business rules;
- infrastructure adapters implement persistence, network, clock, filesystem, and messaging effects.

This is a dependency rule, not a mandatory directory tree. Keep modules in one crate until a crate boundary has a real purpose.

## 6. Error types should preserve meaning

Use `Result<T, E>` for expected failure paths. Use domain errors for decisions and invariants, adapter errors for I/O, and translate errors at boundaries. `thiserror` can derive error implementations for library/domain errors; `anyhow` is often convenient at an application boundary where contextual reporting matters more than programmatic matching. Do not erase every error into `String` or use `unwrap()` on user input, network, disk, or database operations.

## 7. Async is an effect and scheduling choice

Keep domain computations synchronous unless they genuinely wait on I/O or must compose with asynchronous APIs. Do not make every trait async. Async trait methods have trade-offs involving `async fn` in traits, `impl Future`, object safety, and boxing. Select the shape based on whether generic dispatch or `dyn Trait` is needed and on the MSRV/toolchain. Avoid holding synchronous mutex guards across `.await`; use bounded channels, explicit task ownership, and cancellation/shutdown protocols where appropriate.

## 8. SOLID, translated carefully

| Principle | Rust interpretation |
|---|---|
| Single Responsibility | Cohesive modules/types; keep state ownership and policy focused. Avoid class-per-function decomposition. |
| Open/Closed | Enums for closed variant sets; traits/generics for extensible behavior. Choose intentionally: adding enum variants is a compile-time breaking change for exhaustive matches. |
| Liskov Substitution | Trait contracts must preserve semantic invariants, not merely signatures. Prefer capability-sized traits over inheritance-shaped mega-traits. |
| Interface Segregation | Small capability traits where consumers need different behavior; avoid one trait per trivial type. |
| Dependency Inversion | High-level policy depends on abstractions at real effect boundaries; explicit constructor injection is usually enough. |

Composition is the default reuse mechanism. Traits model behavior, not fields or class inheritance. Newtypes and enums can encode domain distinctions more strongly than a generic object hierarchy.

## 9. Patterns that often fit Rust

- **Newtype:** validated identifiers, units, secrets, and domain values.
- **Typestate:** encode lifecycle transitions in types when invalid transitions are costly or unsafe; avoid excessive generic-state complexity for ordinary workflows.
- **Builder:** construct complex configuration while validating required fields; avoid builders for simple structs.
- **Strategy:** generic parameter or enum dispatch for known algorithms; trait object for runtime-loaded strategy.
- **Adapter:** translate external DTOs/errors into domain/application types.
- **Command enum:** represent finite operations such as Insert/Edit/Delete explicitly.
- **State machine:** enums plus transition functions; use typestate only when compile-time enforcement pays off.
- **Actor/message passing:** give one task ownership of mutable state and communicate through bounded channels.
- **RAII/guard:** scope resource acquisition/release and cleanup to ownership/drop semantics.
- **Functional core, imperative shell:** keep deterministic transformations pure; isolate I/O at the edges.

## 10. Patterns to challenge before adopting

- Generic repository interface for every table/entity.
- Service locator or global mutable singleton.
- Dependency injection container that hides ownership and construction.
- Deep inheritance emulation with nested trait objects.
- `Arc<Mutex<Everything>>` shared application state.
- Async for CPU-only functions without a scheduling reason.
- One crate per module or one trait per concrete implementation.
- Domain entities that mirror database rows and HTTP DTOs exactly.
- Excessive `Box<dyn Error>` where callers need structured error matching.

## 11. A practical decision sequence

1. Inspect the existing repository, Cargo manifests, MSRV, enabled features, tests, and runtime.
2. Identify domain invariants and external effects.
3. Define the smallest coherent modules and private APIs.
4. Decide who owns each stateful resource.
5. Use values/enums/newtypes for domain meaning.
6. Add traits only at actual polymorphic or effect boundaries.
7. Choose generic vs dynamic dispatch deliberately.
8. Add async only for real async work.
9. Split crates only for stable API/reuse/build/feature/security/team boundaries.
10. Test behavior at pure, adapter, and end-to-end boundaries.

## References

- [Rust Book: Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rust Reference: Traits](https://doc.rust-lang.org/reference/items/traits.html)
- [Rust Reference: Trait objects](https://doc.rust-lang.org/reference/types/trait-object.html)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Tokio shared state](https://tokio.rs/tokio/tutorial/shared-state)
- [Tokio channels](https://tokio.rs/tokio/tutorial/channels)
