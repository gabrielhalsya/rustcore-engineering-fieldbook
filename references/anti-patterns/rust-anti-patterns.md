# Rust engineering anti-patterns

| Anti-pattern | Why it hurts | Better direction |
|---|---|---|
| Translate every class into a struct + trait | Produces boilerplate and artificial indirection | Model data with structs/enums; add traits for real behavior boundaries |
| Generic `Repository<T>` everywhere | Hides query semantics and often leaks ORM concerns | Use focused query functions or a domain-specific port where it helps |
| Clone to satisfy borrow checker without analysis | May allocate, duplicate state, or hide ownership errors | Reconsider ownership/lifetimes; clone only when semantic duplication is intended |
| `unwrap()` for ordinary external failure | Turns routine errors into process panic | Propagate/map `Result`; validate before unwrap only when invariant is local and proven |
| `unwrap_or_default()` for meaningful errors | Silently converts failure to plausible data | Preserve error and make fallback policy explicit |
| Add `Arc<Mutex<_>>` to all state | Adds contention and shared mutable complexity | Keep ownership local; share only when access genuinely crosses tasks/threads |
| Hold a lock over `.await` | Extends critical section and can create contention/deadlocks | Copy required data under short lock, drop guard, then await; use async mutex only with deliberate need |
| Spawn detached tasks per operation | Work may outlive request/service and errors are lost | Supervise tasks, own handles, bound concurrency, implement shutdown |
| Unbounded channels / queues | Memory grows during overload | Bounded queues with explicit full-queue policy |
| Retry every error | Can amplify overload or duplicate side effects | Classify transient errors, cap retries, use idempotency, budget time |
| SQL string concatenation from user input | SQL injection risk | Bind values and allow-list identifiers/order fragments |
| Expose DB/stack errors to API clients | Leaks internal details | Stable error codes and sanitized messages with internal correlation |
| `unsafe` as a borrow-checker escape hatch | Unsound invariants escape compiler enforcement | Keep safe code or document and isolate a proven invariant |
| More crates/layers than real seams | Costs navigation and maintenance | Start in one crate; split only for stable boundaries |
| Overuse async | Adds runtime, cancellation and state complexity | Keep sync unless concurrent I/O or async interface justifies it |
| Claim quality from one green command | Leaves untested targets, paths, and threats | Report scope of tests/lints/audits and remaining risks |
