# Rustcore pattern selection

Choose patterns because they enforce a real invariant or simplify a real change. A pattern is not a goal.

| Need / invariant | Prefer first | Consider when justified | Avoid by default |
|---|---|---|---|
| Distinguish identifiers or units | Newtype | Validated private-field type, `NonZero*` | Primitive obsession and repeated runtime checks |
| Model finite states or commands | Enum + `match` | Typestate for lifecycle protocols | Boolean flags with invalid combinations |
| Validate construction | Private fields + `TryFrom` / constructor | Consuming builder for many optional fields | Public mutable fields for invariant-bearing data |
| Share read-only data | `&T`, `Arc<T>` | `Cow`, `Arc::make_mut` after profiling | Clone everything or global mutable state |
| Mutate shared state | One owner | `Mutex`/`RwLock` with short critical sections | `Arc<Mutex<T>>` everywhere |
| Coordinate async work | Task ownership + bounded channels | Shared async mutex when lock-across-await is necessary | Unbounded queues and unbounded task spawning |
| Select implementation | Generic/static dispatch | `dyn Trait` for runtime choice/plugin boundary | Trait per struct or dynamic dispatch without need |
| Isolate effects | Explicit functions/modules | Ports/adapters for stable policy boundaries | Pass-through services and repository interfaces for every table |
| Manage resources | RAII and lexical scopes | Explicit lifecycle/shutdown protocol | Relying on `Drop` for async I/O or durable commit |
| Handle large data | Borrowed views and streaming | Arena/IDs, `Bytes`, specialized buffers | Copying entire unbounded inputs |
| Handle errors | Domain error enum + `Result` | Context/reporting crate at application edge | `String` for every error or panic for expected failures |
| Organize code | Modules in one crate | Workspace crates for stable/API/security/platform/team boundary | Micro-crates without independent value |
| Unsafe interoperability | Safe wrapper around narrow unsafe module | Dedicated FFI crate with documented contracts | Scattered unsafe blocks |

## Ownership decision questions

For every important state object, answer:

1. Who creates it?
2. Who owns it now?
3. Who may mutate it?
4. Can ownership be transferred instead of shared?
5. Does it need to outlive a request/task/scope?
6. Can references be borrowed instead of cloned?
7. If shared, is it immutable, atomically updated, lock-protected, or message-owned?
8. What breaks if the owner panics, exits, or is cancelled?

Use `Box<T>` for owned indirection, `Rc<T>` for single-thread shared ownership, `Arc<T>` for cross-thread shared ownership, `Cell`/`RefCell` for single-thread interior mutability with runtime checks, and synchronization primitives only for actual concurrent access. These types are not interchangeable performance decorations.

## Architecture boundary rules

- Domain code should not know about HTTP, SQL, UI, filesystem paths, environment variables, or runtime handles unless those are genuinely part of the domain.
- Keep transport DTOs and persistence rows separate from domain types when their validation, semantics, or lifecycle differ.
- Put authorization at the trusted boundary and enforce it on every relevant operation; a typed `UserId` is not authorization.
- Use an interface/trait only when there are multiple implementations, a test seam with meaningful value, a plugin boundary, or a stable external-effect boundary.
- Split crates for independently useful API, compile/feature isolation, security/platform boundary, or team ownership—not to imitate enterprise diagrams.

## Async selection

Use async when the program needs many concurrent I/O waits or integrates with an async ecosystem. Do not make CPU-bound code async by default. Bound concurrency, queue length, payload size, retries, and time. Define cancellation safety and shutdown. Avoid holding synchronous locks across `.await`; keep critical sections short. Choose runtime from ecosystem and deployment constraints, not popularity.

## Performance selection

1. State a measurable hypothesis.
2. Create representative workload and baseline.
3. Profile before changing data structures or allocator.
4. Change one variable.
5. Compare throughput, tail latency, CPU, memory, and code complexity.
6. Keep the change only if it improves the relevant objective without unacceptable regressions.

Avoid premature custom allocators, unsafe optimizations, hand-written SIMD, global caches, and elaborate lock-free structures.
