# Rust leverage patterns: proven ways to use the language well

**Research snapshot:** 2026-12-22
**Scope:** Stable Rust concepts and current official documentation, cross-checked against the supplied repositories. This is an engineering decision guide, not a universal architecture template.

## Core position

The largest return from Rust comes from moving guarantees into the compiler-visible design. Model ownership, valid states, mutation, effects, and concurrency explicitly. Do not maximize the amount of Rust syntax, generic parameters, traits, macros, or crates. Maximize the useful guarantees and measured efficiency obtained for the least conceptual complexity.

The guiding sequence is:

1. Model the domain with values, newtypes, enums, and private invariants.
2. Decide who owns each value and who may mutate it.
3. Put side effects at explicit boundaries.
4. Choose compile-time or runtime polymorphism based on actual variability.
5. Use concurrency primitives that match the ownership model.
6. Measure before introducing performance complexity.

Rust's ownership rules are checked by the compiler and do not impose runtime garbage-collection work. Rust's type and trait system also supports abstractions that can be statically dispatched, while trait objects provide runtime dispatch with a different code-size/runtime-cost trade-off. See the [Rust Book: ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [Rust Blog: traits and abstraction without overhead](https://blog.rust-lang.org/2015/05/11/traits.html), and [Rust Reference: trait objects](https://doc.rust-lang.org/reference/types/trait-object.html).

## High-value pattern catalogue

| Pattern | What it exploits | Use it when | Avoid or defer when |
|---|---|---|---|
| Newtype / validated type | Static type distinction and invariant protection | IDs, units, normalized values, validated inputs, security-sensitive identifiers | A wrapper adds no semantic distinction and only creates noise |
| Enum-driven state machine | Exhaustive pattern matching | A set of states or operations is closed and known | Variants are truly open-ended plugins chosen at runtime |
| Typestate | Ownership-consuming transitions and compile-time state guarantees | A protocol has illegal sequences that matter (handshake, transaction builder, initialized resource) | It makes ordinary mutable workflow state cumbersome or explodes generic types |
| Ownership-first design | Move semantics, borrowing, lifetimes | Every value has a clear owner and mutation path | A design uses lifetimes as a substitute for a clear ownership model |
| Borrowed / zero-copy input | References, `AsRef`, `Borrow`, `Cow` | Read-only processing, parsers, hot paths, large input | Data must outlive the input or is routinely mutated/retained |
| RAII | `Drop` and lexical scope | Locks, files, sockets, transactions, temporary resources | Cleanup requires async work or must be guaranteed across process abort/power loss |
| Traits as ports | Trait bounds and generic parameters | A real external effect or substitution boundary exists | Every struct receives a one-method trait for no practical reason |
| Selective `dyn Trait` | Runtime dispatch and type erasure | Runtime-selected providers, plugins, registries, heterogeneous collections | Concrete implementation is known at compile time and abstraction is not needed |
| Functional core / imperative shell | Pure functions and explicit effects | Domain decisions can be isolated from I/O and frameworks | It is turned into a rigid multi-layer framework for a small feature |
| Actor / task-owned resource | Ownership plus channels | One async task should exclusively own a socket, actor, subprocess, or mutable async resource | State is small and synchronous; a simple lock is clearer |
| Copy-on-write sharing | `Arc::make_mut`, `Cow` | Many readers, relatively rare writes, snapshot/undo workloads | Writes are frequent or clone cost is large and unmeasured |
| Feature-gated composition | Cargo features and `cfg` | Optional capabilities, platform integration, binary-size/build customization | Features are mutually exclusive, confusing, or silently change semantics |
| Workspace / crate boundary | Explicit dependency graph and package APIs | Reuse, independent compilation, platform/security boundary, team ownership, stable contracts | A small app is split into many tiny crates without independent value |
| Property / model-based tests | Generated inputs and state-space exploration | Parsers, algorithms, invariants, concurrent state transitions | It replaces readable example-based tests or the reference oracle is not independent |

## 1. Encode domain meaning in types

### Newtypes and validated constructors

A `String`, `u64`, or `f64` often represents several different concepts. Rust newtypes make those concepts distinct to the compiler. Keep fields private when construction must enforce an invariant. Expose a checked constructor and a read-only accessor.

**Assumption:** Rust 2021 or later; standard library only.

```rust
use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CustomerId(NonZeroU64);

#[derive(Debug, Eq, PartialEq)]
pub struct InvalidCustomerId;

impl CustomerId {
    pub fn new(raw: u64) -> Result<Self, InvalidCustomerId> {
        NonZeroU64::new(raw)
            .map(Self)
            .ok_or(InvalidCustomerId)
    }

    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageSize(NonZeroU64);

impl PageSize {
    pub fn new(raw: u64) -> Result<Self, &'static str> {
        if raw > 200 {
            return Err("page size must not exceed 200");
        }
        NonZeroU64::new(raw)
            .map(Self)
            .ok_or("page size must be greater than zero")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customer_id_rejects_zero() {
        assert_eq!(CustomerId::new(0), Err(InvalidCustomerId));
    }

    #[test]
    fn page_size_enforces_both_bounds() {
        assert!(PageSize::new(1).is_ok());
        assert!(PageSize::new(200).is_ok());
        assert!(PageSize::new(0).is_err());
        assert!(PageSize::new(201).is_err());
    }
}
```

The `&'static str` error above is sufficient for a tiny example; a production domain with several validation failures should use a named error enum. Do not let arbitrary callers bypass an invariant through public tuple fields. Implement `Display`, `Error`, `FromStr`, `TryFrom`, or serialization only where the public contract needs them. `#[repr(transparent)]` is for explicit representation/ABI requirements, not a general performance incantation.

Rust API Guidelines explicitly recommend newtypes for static distinctions and validating arguments, preferring types that rule out invalid inputs over loosely typed primitives. See [Type safety](https://rust-lang.github.io/api-guidelines/type-safety.html) and [Dependability](https://rust-lang.github.io/api-guidelines/dependability.html).

### Enums as closed-world state and operation models

For known alternatives, use an enum rather than strings, characters, boolean combinations, or loosely coupled nullable fields. Exhaustive matching forces code to account for newly added variants.

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProcessCommand<T> {
    Insert(T),
    Edit(T),
    Delete { id: u64 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaymentState {
    Pending,
    Authorized,
    Captured,
    Refunded,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaymentEvent {
    Authorize,
    Capture,
    Refund,
    Fail,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransitionError {
    CaptureRequiresAuthorization,
    RefundRequiresCapture,
    TerminalState,
    InvalidTransition,
}

impl PaymentState {
    pub fn transition(self, event: PaymentEvent) -> Result<Self, TransitionError> {
        match (self, event) {
            (Self::Pending, PaymentEvent::Authorize) => Ok(Self::Authorized),
            (Self::Pending, PaymentEvent::Fail) => Ok(Self::Failed),
            (Self::Authorized, PaymentEvent::Capture) => Ok(Self::Captured),
            (Self::Authorized, PaymentEvent::Fail) => Ok(Self::Failed),
            (Self::Captured, PaymentEvent::Refund) => Ok(Self::Refunded),
            (Self::Captured, PaymentEvent::Fail) => Ok(Self::Failed),
            (Self::Pending, PaymentEvent::Capture) => {
                Err(TransitionError::CaptureRequiresAuthorization)
            }
            (Self::Pending | Self::Authorized, PaymentEvent::Refund) => {
                Err(TransitionError::RefundRequiresCapture)
            }
            (Self::Refunded | Self::Failed, _) => Err(TransitionError::TerminalState),
            _ => Err(TransitionError::InvalidTransition),
        }
    }
}

#[cfg(test)]
mod state_tests {
    use super::*;

    #[test]
    fn payment_requires_authorization_before_capture() {
        assert_eq!(
            PaymentState::Pending.transition(PaymentEvent::Capture),
            Err(TransitionError::CaptureRequiresAuthorization)
        );
    }

    #[test]
    fn captured_payment_can_be_refunded() {
        let state = PaymentState::Pending
            .transition(PaymentEvent::Authorize)
            .and_then(|s| s.transition(PaymentEvent::Capture))
            .and_then(|s| s.transition(PaymentEvent::Refund));
        assert_eq!(state, Ok(PaymentState::Refunded));
    }
}
```

For persisted or externally versioned state machines, define compatibility behavior for unknown values and migrations. Exhaustive Rust enums are especially valuable inside a bounded domain, but external wire formats may require tolerant parsing at the boundary.

### Builder: ergonomic construction, not mandatory ceremony

Use a builder when a value has many optional settings, validation across fields, or resource-acquisition steps. Prefer a direct constructor when there are only a few required parameters.

```rust
#[derive(Debug, Eq, PartialEq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub max_connections: usize,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ConfigError {
    EmptyHost,
    InvalidPort,
    ZeroConnections,
}

pub struct ServerConfigBuilder {
    host: String,
    port: Option<u16>,
    max_connections: usize,
}

impl ServerConfigBuilder {
    pub fn new(host: impl Into<String>) -> Self {
        Self { host: host.into(), port: None, max_connections: 100 }
    }

    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    pub fn max_connections(mut self, max_connections: usize) -> Self {
        self.max_connections = max_connections;
        self
    }

    pub fn build(self) -> Result<ServerConfig, ConfigError> {
        if self.host.trim().is_empty() {
            return Err(ConfigError::EmptyHost);
        }
        let port = self.port.ok_or(ConfigError::InvalidPort)?;
        if port == 0 {
            return Err(ConfigError::InvalidPort);
        }
        if self.max_connections == 0 {
            return Err(ConfigError::ZeroConnections);
        }
        Ok(ServerConfig { host: self.host, port, max_connections: self.max_connections })
    }
}

#[cfg(test)]
mod builder_tests {
    use super::*;

    #[test]
    fn builder_validates_cross_field_configuration() {
        let config = ServerConfigBuilder::new("127.0.0.1")
            .port(8080)
            .max_connections(25)
            .build();
        assert_eq!(config, Ok(ServerConfig {
            host: "127.0.0.1".to_owned(),
            port: 8080,
            max_connections: 25,
        }));
    }

    #[test]
    fn builder_rejects_missing_required_port() {
        assert_eq!(
            ServerConfigBuilder::new("127.0.0.1").build(),
            Err(ConfigError::InvalidPort)
        );
    }
}
```

The example uses a consuming builder, so each method takes and returns `self`. The official API Guidelines discuss both consuming and non-consuming builders and recommend selecting according to ownership and resource-transfer needs: [Type safety — builders](https://rust-lang.github.io/api-guidelines/type-safety.html).

### Typestate: compile-time protocols, not decorative generics

Typestate uses different types for different lifecycle states, with transitions that consume the previous state. It can make illegal operation order unrepresentable.

```rust
use std::marker::PhantomData;

pub struct Disconnected;
pub struct Connected;

pub struct Session<State> {
    endpoint: String,
    state: PhantomData<State>,
}

impl Session<Disconnected> {
    pub fn new(endpoint: String) -> Self {
        Self { endpoint, state: PhantomData }
    }

    pub fn connect(self) -> Result<Session<Connected>, String> {
        if self.endpoint.starts_with("https://") {
            Ok(Session { endpoint: self.endpoint, state: PhantomData })
        } else {
            Err("endpoint must use HTTPS".to_owned())
        }
    }
}

impl Session<Connected> {
    pub fn send(&self, body: &[u8]) -> Result<usize, String> {
        if body.is_empty() {
            return Err("request body must not be empty".to_owned());
        }
        Ok(body.len())
    }
}

#[cfg(test)]
mod typestate_tests {
    use super::*;

    #[test]
    fn connected_session_can_send() {
        let session = Session::new("https://example.invalid".to_owned())
            .connect()
            .expect("valid HTTPS endpoint");
        assert_eq!(session.send(b"hello"), Ok(5));
    }

    #[test]
    fn non_https_endpoint_is_rejected() {
        assert!(Session::new("http://example.invalid".to_owned()).connect().is_err());
    }
}
```

This is a pedagogical lifecycle example; it does not perform real network I/O. A production connection type must own the actual resource and implement meaningful close/drop behavior. Use typestate for meaningful protocols such as `Uninitialized -> Ready`, `Transaction -> Committed/RolledBack`, or authenticated/unauthenticated capabilities. Prefer a runtime enum when states are persisted, user-driven, frequently revisited, or need dynamic transitions. Typestate can make APIs harder to use and can increase monomorphized code.

## 2. Treat ownership as an architectural decision

Before introducing a repository, service, shared state object, or lifetime parameter, answer:

- Who creates this value?
- Who owns it after construction?
- Who may mutate it?
- Does it need to outlive the current call?
- Is sharing truly required, or should ownership be transferred?

Use `T` when the callee should own a value, `&T` for read-only borrowing, and `&mut T` for exclusive mutation. Do not clone simply to silence a borrow-checker error before understanding why the borrow is needed. Do not contort the whole program around a reference that should instead be an owned ID, message, or snapshot.

### Borrow first, own only when necessary

For APIs that consume text only during the call, accept `&str`; do not require an owned `String`. For generic input, consider `impl AsRef<str>` or `impl Into<String>` only when it improves the API. `Cow<'a, str>` is useful when the common path can borrow and only some transformations need ownership.

The standard library's [`Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html) is a clone-on-write smart pointer: it can expose borrowed data and allocate an owned form only when mutation or ownership is required. That is useful for parsers, normalizers, and serializers, but not automatically faster for every API.

### Model relationships with IDs when references would create cycles

For trees, graphs, editor documents, syntax trees, and workflow models, do not assume every relationship should be an owned Rust reference. A document can own its records in a map/arena and let edges refer to typed IDs. This keeps ownership centralized and allows cycles or multiple incoming edges without `Arc<Mutex<Node>>` graphs. FilmCraft's project model uses typed ID newtypes and maps for project items/tracks while the project owns the model. When deletion and ID reuse are possible, consider generation counters in handles so stale IDs cannot silently refer to a newly allocated object; select a maintained arena/slot-map crate only after checking its API, MSRV, and suitability.

### Shared ownership and copy-on-write

Choose the smallest ownership tool that matches the graph:

- `Box<T>`: one owner, heap allocation, recursive-sized structures, or trait-object ownership.
- `Rc<T>`: shared ownership within one thread.
- `Arc<T>`: shared ownership across threads/tasks when `T` satisfies the required thread-safety constraints.
- `Cell<T>` / `RefCell<T>`: single-threaded interior mutability when compile-time borrowing cannot express the access pattern; runtime borrow violations can panic.
- `Mutex<T>` / `RwLock<T>`: synchronized access to shared mutable state.
- `Arc::make_mut` / `Cow`: copy-on-write when readers dominate and writes are relatively uncommon.

`Arc<T>` does not itself make arbitrary inner data safe to mutate. `Arc<Mutex<T>>` is not a default shape; it is a deliberate shared-mutation policy. The Rust Book describes the smart-pointer and interior-mutability trade-offs in [Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) and [`RefCell<T>`](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html).

FilmCraft's project documentation describes `Arc<Project>` with copy-on-write edits and snapshot-oriented undo. This is an evidence-backed example for immutable-reader-heavy document state, not a prescription for ordinary CRUD entities. See [FilmCraft project model](https://github.com/storytold/filmcraft/blob/main/crates/project/src/lib.rs) and [engine façade](https://github.com/storytold/filmcraft/blob/main/crates/engine/src/lib.rs).

## 3. Use traits and dispatch deliberately

Traits are Rust's interface mechanism, but a trait does not need to exist for every concrete type. A trait is useful when it expresses a stable capability or substitution boundary.

### Prefer static dispatch when composition knows the implementation

```rust
pub trait Clock {
    fn unix_seconds(&self) -> i64;
}

pub struct BillingService<C> {
    clock: C,
}

impl<C: Clock> BillingService<C> {
    pub fn new(clock: C) -> Self {
        Self { clock }
    }

    pub fn issued_at(&self) -> i64 {
        self.clock.unix_seconds()
    }
}
```

A generic parameter allows the compiler to monomorphize a concrete implementation. It is usually a good fit for reusable libraries, internal adapters selected in the composition root, and hot paths. The costs can include longer compile times and code-size growth from multiple instantiations.

### Use `dyn Trait` when runtime choice is real

```rust
use std::sync::Arc;

pub trait PaymentProvider: Send + Sync {
    fn provider_name(&self) -> &'static str;
    fn authorize(&self, amount_minor: u64) -> Result<String, String>;
}

pub struct ProviderRegistry {
    providers: Vec<Arc<dyn PaymentProvider>>,
}

impl ProviderRegistry {
    pub fn new(providers: Vec<Arc<dyn PaymentProvider>>) -> Self {
        Self { providers }
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.providers.iter().map(|p| p.provider_name()).collect()
    }
}
```

A registry of runtime-selected integrations is a valid `dyn Trait` use case. Claurst uses a related design for provider adapters with `Arc<dyn LlmProvider>`. Dynamic dispatch adds an indirection and can inhibit inlining, but may reduce code duplication compared with generic instantiations. See [Rust Reference: trait objects](https://doc.rust-lang.org/reference/types/trait-object.html) and [Rust API Guidelines: flexibility](https://rust-lang.github.io/api-guidelines/flexibility.html).

Decision rule:

- Known concrete type at compile time: start with generics or a concrete type.
- Small, closed set of variants: start with an enum.
- Runtime plugin/provider chosen from configuration or user input: use a trait object or an explicit registry.
- Heterogeneous values stored together: consider `Box<dyn Trait>`/`Arc<dyn Trait>` or an enum.
- Benchmark shows dispatch/code size matters: measure both alternatives rather than assuming.

Avoid making every trait object-safe pre-emptively. If the trait is intended for `dyn Trait`, design around dyn compatibility. Generic methods and some `Self`-returning methods are not callable through trait objects; see the [API Guidelines](https://rust-lang.github.io/api-guidelines/flexibility.html).

## 4. Keep a functional core and an imperative shell

A robust default for business applications is to isolate deterministic decisions from I/O:

- **Core:** calculations, validation rules, state transitions, authorization policy decisions, mapping, and pure domain operations.
- **Shell:** HTTP, SQL, filesystem, environment, clocks, message brokers, process execution, GUI runtime, and telemetry.

This does not require separate crates or a `domain/application/infrastructure` folder for every feature. Often it means a pure function plus a small adapter at the edge. In a larger codebase, traits or generic parameters can make the edge substitutable for tests.

A use case should coordinate meaningful work and express a business operation. It should not become a pass-through class that merely renames one SQL statement. Use repository ports only if they create a meaningful boundary (multiple adapters, domain isolation, test seam, transaction boundary, or reusable persistence behavior).

Clean Architecture's dependency rule can be retained: policy should not depend on an HTTP framework or a database driver. The number of layers and crates is an independent choice.

## 5. Make resource lifetimes visible with RAII

Rust calls destructors when owned values go out of scope. This gives predictable cleanup for files, locks, sockets, temporary directories, and other resources. Prefer standard-library guards and established safe wrappers over hand-written cleanup paths.

```rust
use std::sync::{Mutex, MutexGuard};

pub struct Inventory {
    quantity: Mutex<u64>,
}

impl Inventory {
    pub fn new(quantity: u64) -> Self {
        Self { quantity: Mutex::new(quantity) }
    }

    pub fn reserve(&self, requested: u64) -> Result<(), &'static str> {
        let mut available: MutexGuard<'_, u64> =
            self.quantity.lock().map_err(|_| "inventory lock poisoned")?;

        if requested > *available {
            return Err("insufficient inventory");
        }

        *available -= requested;
        Ok(())
    }
}

#[cfg(test)]
mod inventory_tests {
    use super::*;

    #[test]
    fn reserve_is_atomic_with_respect_to_the_guard() {
        let inventory = Inventory::new(10);
        assert_eq!(inventory.reserve(4), Ok(()));
        assert_eq!(inventory.reserve(7), Err("insufficient inventory"));
        assert_eq!(*inventory.quantity.lock().expect("test lock"), 6);
    }
}
```

The guard is dropped on every return path, including errors. Do not implement async cleanup in `Drop`: destructors are synchronous and cannot be awaited. Use explicit `async fn close`/`shutdown` for operations such as flushing a protocol, then let `Drop` provide a synchronous fallback if appropriate. Also do not assume `Drop` runs after process abort, power loss, or other abnormal termination. See [The Rust Book: Drop](https://doc.rust-lang.org/book/ch15-03-drop.html).

## 6. Concurrency: ownership, message passing, and bounded work

Rust's `Send` and `Sync` auto traits make cross-thread ownership and sharing part of the type system. `Send` means a value can be transferred between threads; `Sync` means shared references can be sent between threads. Do not add unsafe implementations to force a type across a thread boundary. See [Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html).

For Tokio applications:

- Use a mutex for simple shared data when critical sections are short and synchronous.
- Use a dedicated owner task plus channels for async resources or state with serialized operations.
- Use bounded channels to define a queue limit and backpressure.
- Do not hold a synchronous mutex guard across `.await`.
- Track spawned tasks, cancellation, shutdown, and join behavior.
- Treat cancellation safety as a correctness property: a future can be dropped at an await point, and operations that partially consume state may not be safe to retry.

Tokio explicitly recommends a mutex for simple synchronous state and message passing for resources requiring async work. Its shutdown guide shows cancellation tokens and task tracking. See [Shared State](https://tokio.rs/tokio/tutorial/shared-state), [Channels](https://tokio.rs/tokio/tutorial/channels), and [Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown). Read the [Async Book: cancellation](https://rust-lang.github.io/async-book/part-reference/cancellation.html) before using `select!` around stateful operations.

An actor-style design is not automatically superior. A single owner task can reduce lock contention and centralize lifecycle, but channels add queueing, message types, and response routing. Use it when exclusive resource ownership or async I/O makes that trade worthwhile.

## 7. Use iterators and borrowed views without turning them into dogma

Rust iterators are lazy and composable. They are useful for expressing transformations and can avoid intermediate collections when the pipeline remains iterator-based. Collect only when ownership, random access, persistence, reuse, or an API boundary requires a collection.

```rust
pub fn active_emails<'a>(emails: &'a [Option<String>]) -> Vec<&'a str> {
    emails
        .iter()
        .filter_map(Option::as_deref)
        .map(str::trim)
        .filter(|email| !email.is_empty())
        .collect()
}

#[cfg(test)]
mod iterator_tests {
    use super::*;

    #[test]
    fn ignores_missing_and_blank_addresses() {
        let emails = vec![
            Some("a@example.com".to_owned()),
            None,
            Some("  ".to_owned()),
            Some("b@example.com".to_owned()),
        ];
        assert_eq!(active_emails(&emails), vec!["a@example.com", "b@example.com"]);
    }
}
```

The returned references borrow from the input slice; no `String` clones are needed for the returned view. The final `Vec` still allocates because the caller asked for a collected result. For a one-pass consumer, return an iterator or process items in place instead. See [The Rust Book: iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html).

### Advanced features: GATs and lending APIs

Generic Associated Types (GATs) allow associated types parameterized by lifetimes/types/consts. A notable use is a lending iterator whose item can borrow from the iterator itself. This is valuable for APIs such as overlapping mutable windows, streaming decoders, and parsers that yield borrowed views into internal buffers. It is not a default replacement for `Iterator`: it has more complex trait bounds and fewer standard iterator combinators. See [Rust Blog: GAT stabilization](https://blog.rust-lang.org/2022/10/28/gats-stabilization/) and the [GAT initiative: lending patterns](https://rust-lang.github.io/generic-associated-types-initiative/design_patterns/iterable.html).

### Advanced features: `Pin`

`Pin` is for address-sensitive values and guarantees associated with pinning; it commonly appears in async futures and self-referential structures. Do not add `Pin<Box<T>>` as a generic indirection or performance trick. Learn the pinning contract before implementing `Unpin`, projecting pinned fields, or using unsafe pin APIs. See [`std::pin`](https://doc.rust-lang.org/std/pin/).

## 8. Cargo features, `cfg`, and crate boundaries

Cargo features are compile-time capability switches and optional dependency selectors. Cargo feature unification means dependency features are combined; features should therefore be additive and should usually be safe to enable together. Mutually exclusive features create coordination problems and should be rare. See [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html) and [workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html).

Use `#[cfg(target_os = "...")]` and related predicates for platform-specific implementation, with a stable cross-platform API above them. Avoid scattering platform conditionals throughout domain logic. See [Rust Reference: conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html).

Create a workspace when packages have meaningful independent contracts or build needs. Good boundaries include:

- reusable domain or protocol types shared by more than one application;
- adapters that depend on heavyweight or platform-specific libraries;
- independently versioned public libraries;
- binaries and libraries with distinct dependencies;
- security boundaries or independently owned teams;
- compile-time/feature isolation that demonstrably helps.

Start with modules in one crate for cohesive parts of one application. A crate boundary is a real dependency/API boundary, not merely a folder. Hyperswitch, Tauri, Claurst, FilmCraft, PdfCraft, and PhotoCraft demonstrate multi-crate decomposition at substantial scale. Pake and CC Switch also demonstrate that useful modular Rust applications can keep much of the backend in a single crate with focused modules. The correct choice depends on reuse, ownership, compilation, and interface stability.

## 9. Error strategy: typed where semantics matter, contextual at the edge

Use `Result<T, E>` for fallible operations. In domain/library APIs, expose a meaningful error enum when callers need to branch on failure kinds. In application orchestration and top-level binaries, an error-erasing report type can be ergonomic when the caller only needs context and display. A common combination is `thiserror` for domain/adapter errors and `anyhow` at the executable/application boundary.

Avoid stringly typed errors when program logic needs to distinguish cases. Avoid converting every error to `String` too early because it discards source-chain and variant information. Add context at layer boundaries. Document panics when they are part of a public API contract; ordinary invalid input should generally be a `Result`, not a panic.

See [Rust Book: error handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html), [Rust API Guidelines: documentation](https://rust-lang.github.io/api-guidelines/documentation.html), and [`anyhow` documentation](https://docs.rs/anyhow/latest/anyhow/).

## 10. Use advanced type machinery only when it buys a real guarantee

| Feature | Good use | Bad use |
|---|---|---|
| Associated types | A trait has one natural output/item type for each implementor | Add associated types to avoid a simple generic parameter without a reason |
| GATs | Returned items borrow from the implementor/call lifetime | Make a normal collection API hard to understand |
| `PhantomData` | Correctly model a logically owned/borrowed type/lifetime or marker state | Add marker parameters merely to look type-driven; especially risky in unsafe abstractions |
| Sealed traits | Prevent external implementations where invariants require library-controlled implementations | Seal a trait that is intentionally an extension point |
| `#[non_exhaustive]` | Public enums/structs may gain variants/fields in future compatible releases | Apply it to every internal type with no public evolution need |
| Macros | Remove repetitive syntax or generate code that cannot be expressed clearly otherwise | Hide normal control flow or make simple code unsearchable |
| `unsafe` | A measured low-level boundary with a documented safety invariant | Bypass ownership/borrowing because the architecture is awkward |

`PhantomData` affects variance, drop checking, and auto traits in addition to being zero-sized; it is an advanced correctness tool, particularly in unsafe code. See [Rustonomicon: PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html). `Pin` and unsafe abstractions require similarly deliberate treatment.

## 11. Test the guarantees Rust cannot prove

The compiler proves type and memory-safety properties under the language's rules; it does not prove business invariants, protocol correctness, absence of all races in application logic, performance, or that an unsafe abstraction's invariants are implemented correctly.

Use complementary validation:

- unit tests for deterministic domain rules and state transitions;
- integration tests for public behavior and real adapter wiring;
- property-based tests for broad input spaces and invariants;
- golden/fixture tests for parsers, codecs, serializers, and compatibility;
- concurrency permutation/model tests with Loom for small synchronization algorithms;
- Miri for supported classes of undefined behavior in unsafe code;
- fuzzing for parsers and hostile input boundaries;
- Criterion or another suitable benchmark harness for measured performance questions.

Proptest generates inputs and shrinks failing cases; property tests complement rather than replace curated examples. Loom explores many possible concurrent interleavings, but only observes synchronization operations routed through Loom's replacement types. Miri detects many categories of undefined behavior but is not a proof of correctness. Criterion is statistical microbenchmarking, not a substitute for representative application profiling. Sources: [Proptest](https://proptest-rs.github.io/proptest/intro.html), [Loom](https://github.com/tokio-rs/loom), [Miri](https://github.com/rust-lang/miri), and [Criterion](https://criterion-rs.github.io/book/).

## 12. Measure performance, then use Rust's strengths

A practical optimization order:

1. Establish a representative workload and a correctness oracle.
2. Profile to find the actual hot path, I/O wait, allocation, lock contention, or code-size problem.
3. Fix algorithmic complexity and data layout first.
4. Avoid unnecessary ownership conversions, clones, allocations, and serialization passes.
5. Consider borrowing, `Cow`, `Bytes`-style shared immutable buffers, iterators, or copy-on-write when workload evidence supports them.
6. Compare generic/static dispatch with trait-object/dynamic dispatch when call overhead or code size is material.
7. Consider SIMD, unsafe code, custom allocators, lock-free algorithms, or specialized data structures only after simpler changes are measured.
8. Re-run correctness, security, and performance tests after optimization.

Do not claim that iterators are always faster than loops, that `&str` always eliminates allocations in the whole pipeline, that static dispatch always wins, or that `Arc::make_mut` is always cheaper. Rust gives you control and compiler-checked constraints; measurement tells you which implementation is better for the workload.

## 13. What the supplied repositories demonstrate (observations, not templates)

| Repository evidence | Transferable Rust lesson | Do not copy blindly |
|---|---|---|
| TheAlgorithms/Rust groups implementations by topic and includes generated/property-style checking dependencies | Pure algorithms and focused modules make strong unit/property-test targets | An educational catalog structure is not a production application architecture |
| Hyperswitch uses a workspace with domain, interface, connector, storage, router and supporting crates; it applies workspace lint policy including an unsafe-code prohibition | Split crates around meaningful contracts, teams, compile boundaries and dependency direction; enforce quality centrally | Its large feature matrix and crate count are appropriate to a complex payments platform, not a small service |
| Claurst defines a focused provider trait and stores runtime-selected providers behind `Arc<dyn LlmProvider>` | Dynamic dispatch is appropriate for providers selected from runtime configuration | Do not make every service a trait object or hide static composition unnecessarily |
| FilmCraft models typed entity IDs and project data, then exposes commands through a shared engine façade | Typed IDs, explicit state ownership and one application command boundary can serve GUI/CLI/agent frontends | Copy-on-write snapshots are valuable for document editing/undo; ordinary row CRUD may not need them |
| PhotoCraft and PdfCraft split substantial codecs, formats, geometry, engine, UI and app/CLI responsibilities into crates | Large media/document domains benefit from clear low-level format and higher-level policy boundaries | Do not create tiny crates without reuse, independent contracts, or build isolation |
| CC Switch keeps a large Tauri backend in one Rust package but groups commands, services, DB, migrations and provider-specific configuration; migration uses an explicit transaction | A modular single crate is a valid architecture; transactions and domain-specific adapters matter more than total crate count | Its SQLite connection sharing is application/runtime-specific, not a default pattern for async server databases |
| Pake separates application modules and uses platform-specific dependencies and state transitions | `cfg` boundaries and narrowly exposed platform adapters help isolate native integration | Excessive platform conditionals in domain code make behavior hard to reason about |
| Tauri separates public facade, runtime implementations, macros, build/codegen, plugins and tooling | Frameworks and reusable platforms need stable, explicit crate contracts | A product application rarely needs framework-level decomposition |

These observations are grounded in the source files listed in [the repository case-study register](../research-sources.md) and the detailed [case-study notes](../architecture-examples/project-case-studies.md). They show successful project choices in their own context; they are not controlled experiments proving that the same structure is best elsewhere.

## 14. Rust architecture adaptations of SOLID and Clean Architecture

| Concept | Rust-appropriate interpretation |
|---|---|
| Single Responsibility | Cohesive modules, domain types, and functions with one reason to change; avoid class-per-operation |
| Open/Closed | Enums for closed variants; traits for intentional extension; feature-gated adapters for optional compile-time capabilities |
| Liskov Substitution | Trait implementations must preserve semantic preconditions, postconditions, failure behavior, and concurrency contracts |
| Interface Segregation | Small capability traits where a caller genuinely needs only part of a contract; avoid one trait per struct |
| Dependency Inversion | Domain policy independent of adapters; use generic or trait-based ports at real external-effect boundaries |
| Clean Architecture dependency rule | Keep business policy from depending on DB/HTTP/UI/runtime frameworks; layers/crates are sized to the project, not the diagram |
| Repository pattern | Use when it provides a meaningful persistence boundary, multiple storage backends, transaction orchestration, or test seam; otherwise direct typed SQL/ORM access can be clearer |
| Unit of Work | Use the database transaction itself or a clear transaction-scoped API; do not build a generic abstraction unless multiple operations need the contract |
| Strategy | Enum for a closed algorithm set; generic strategy for compile-time selection; `dyn Trait` for runtime plugin selection |
| Factory | Plain constructor or `From`/`TryFrom` first; factory module only when creation policy has real complexity |
| Observer / Pub-Sub | Channels or explicit event streams when decoupling is valuable; avoid hidden global event buses |
| Command | A typed enum/struct representing an operation; useful for audit, undo, queueing, external APIs, and shared UI/CLI/agent entrypoints |
| Adapter | Thin boundary mapping external protocol/storage/platform types to domain types |

## 15. Patterns to resist

- Translating a C# class diagram directly into one Rust struct plus one trait per node.
- Creating `IWhatever`-style traits that have exactly one implementation and no test, extension, or architectural boundary.
- Wrapping every function in a service object even when a free function or small cohesive type is clearer.
- Using `Arc<Mutex<_>>` everywhere to avoid learning ownership or to make all state globally accessible.
- Returning `String` errors from every layer and losing typed error information.
- Making every function async even if it does no asynchronous work.
- Introducing `Box<dyn Trait>` in hot paths without a runtime selection requirement or measurement.
- Splitting every module into its own crate.
- Adding typestate/GAT/PhantomData/Pinned abstractions where runtime enums or a simpler ownership model suffice.
- Using `unsafe` before testing safe API alternatives.
- Building a performance story around intuition rather than profiles and benchmarks.

## 16. Decision checklist for an AI coding agent

Before implementing a non-trivial Rust feature, state:

1. **Domain:** What types and invariants make invalid input/state hard to express?
2. **Ownership:** Who owns each value? Which APIs borrow, mutate, move, or share it?
3. **State:** Is the state closed (enum), lifecycle-constrained (typestate), or genuinely open/runtime-defined?
4. **Effects:** Which functions perform I/O, clock reads, logging, environment access, or persistence?
5. **Dispatch:** Is implementation selection compile-time, closed-world, or runtime plugin selection?
6. **Concurrency:** What owns mutable state? Mutex or channel/owner task? Are queues bounded? How does shutdown complete?
7. **Architecture:** Are modules enough, or does a crate boundary create an independently meaningful contract?
8. **Errors:** Which failures are domain variants, which are contextual application errors, and which conditions are truly programmer bugs?
9. **Verification:** Which examples, properties, integration boundaries, concurrency schedules, unsafe invariants, and performance claims need tests?
10. **Complexity check:** What is the simplest Rust design that satisfies the real requirements?

An agent should not introduce a pattern just because it appears in this catalogue. It must name the requirement the pattern satisfies and the cost it adds.
