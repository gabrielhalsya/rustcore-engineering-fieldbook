# Rust Security, Memory, and Runtime Reliability Field Guide

**Research snapshot:** 2026-12-22. This is an engineering baseline, not a claim that any configuration makes a program secure or crash-proof. Verify toolchain, target, allocator, runtime, framework, and deployment behavior against the exact versions in use.

## Executive position

Rust's strongest default guarantee is memory safety for code that stays within the language's safe-Rust contracts. It does not automatically guarantee:

- bounded memory, CPU, stack, file descriptors, threads, tasks, sockets, or queue depth;
- absence of deadlocks, livelocks, starvation, leaks, panics, aborts, or logic bugs;
- safe behavior in `unsafe`, FFI, custom allocators, kernel interfaces, device drivers, or external libraries;
- authorization, confidentiality, input validation, cryptographic correctness, or secure configuration;
- trustworthy dependencies, build scripts, procedural macros, compiler plugins, native build tools, or CI runners;
- deterministic behavior across targets, compiler versions, feature combinations, and build profiles.

The practical rule: **safe Rust reduces memory-corruption risk; engineering controls bound resources, contain failures, and establish trust.**

## 1. The easily missed boundaries

### 1.1 Safe does not mean resource-safe

The Rust Reference explicitly classifies deadlocks, memory/resource leaks, and exiting without running destructors as behaviors that are not `unsafe`. A program can be 100% safe Rust and still exhaust RAM, exhaust descriptors, deadlock, or become unavailable.

Common causes:

- `Vec`, `String`, maps, caches, decoded images, and deserialized payloads grow without limits.
- `mpsc::unbounded_channel` or equivalent queues accept work faster than consumers can process it.
- A task is spawned for every request with no concurrency admission control.
- `Arc`/`Rc` cycles keep objects alive; `mem::forget` intentionally suppresses destruction.
- `Vec::clear` removes elements but retains its allocation; this is often desirable reuse, but can retain peak memory indefinitely.
- A recursive parser/tree walk consumes stack proportional to untrusted input depth.
- A slow downstream service causes queued requests, buffers, and in-flight futures to accumulate.

Controls:

- Set maximum body, frame, file, archive-entry, image-dimension, decompressed-size, query-row, and message sizes.
- Bound every queue and define what happens when full: reject, shed, block with a deadline, or persist durably.
- Bound concurrent requests, tasks, blocking jobs, database connections, and per-tenant work.
- Use streaming parsing/encoding for large payloads; avoid collecting whole streams without a hard cap.
- Put explicit depth, node-count, and time budgets on recursive or attacker-controlled algorithms.
- Track resident memory, allocation rate, queue depth, in-flight work, and high-water marks under load.

### 1.2 Allocation failure is not a recoverable `Result` by default

For ordinary `std` binaries, `std::alloc::handle_alloc_error` defaults to printing a message and aborting the process. A custom allocator may also abort on exhaustion. Do not design ordinary `Vec::push`, `String` growth, `Box::new`, or deserialization as though all OOM conditions will be returned as a recoverable error.

Implications:

- A process can terminate under memory pressure even when all code is safe.
- Catching panics does not catch process aborts.
- An application that must survive memory pressure needs limits and admission control before allocation, not an assumed universal OOM recovery path.
- For strict memory budgets, use bounded data structures, explicit allocation strategies, streaming, OS/container limits, and failure isolation. Verify platform-specific allocator semantics.

Do not write a custom global allocator casually. `GlobalAlloc` is an unsafe contract; allocator methods must not unwind, must obey exact layout/ownership rules, and must not recurse through allocation-using standard-library facilities. Instrumentation must not assume every source-level allocation necessarily reaches the allocator because optimizations may remove or transform allocations.

### 1.3 Rust has no automatic garbage collector

Ownership and `Drop` provide deterministic cleanup for normally dropped values, not a universal guarantee that all resources are promptly reclaimed:

- `Rc`/`Arc` cycles can leak.
- `mem::forget`, process abort, `process::exit`, and some panic paths can bypass destructors.
- A destructor can block or panic; destructors are not a safe place for complex fallible shutdown protocols.
- `Arc` makes shared ownership thread-safe, not the inner value automatically thread-safe; `Arc<RefCell<T>>` is not a substitute for synchronization.
- A reference-counted object can remain live because one task, cache, callback, or cycle retains a clone.

Prefer explicit lifecycle APIs for important resources: `close`, `flush`, `shutdown`, `join`, transaction commit/rollback, and bounded cleanup. Treat `Drop` as a best-effort final safety net, not the only business-critical persistence mechanism.

### 1.4 Stack overflow can abort

Deep recursion, large stack arrays, large futures/state machines, or oversized thread stacks can crash a process. Do not assume a stack overflow is a normal recoverable panic. For untrusted depth, use iterative algorithms and explicit depth limits. Test stack-sensitive code on each target; thread stack defaults vary by platform and runtime.

### 1.5 Panic strategy changes failure semantics

Cargo's standard `dev` and `release` profiles default to `panic = "unwind"` where supported. With `panic = "abort"`, a panic terminates the process without unwinding. Tests/build scripts/proc macros have special profile behavior; the test harness requires unwind in normal stable use.

- `catch_unwind` catches only unwinding panics, not aborts, OOM aborts, segmentation faults, or process termination.
- `catch_unwind` is not a general-purpose exception system and does not prove state remains logically valid.
- A panic across an FFI boundary must be prevented or handled according to the ABI contract; do not allow unwinding across C ABI boundaries.
- `AssertUnwindSafe` is a programmer assertion, not a repair mechanism.
- Keep `unwrap`/`expect` for invariants that are genuinely impossible to violate; turn environmental and user-controlled failures into typed `Result`s.

Do not switch production to `panic = "abort"` just to claim smaller binaries or faster performance without deciding the process-level failure model. In a desktop app or CLI, an unwind may permit cleanup; in a small embedded binary, abort may be the chosen policy. Neither is universally safer.

## 2. Build profile defaults are behavior, not just performance

Cargo's documented defaults (verify against the installed Cargo version):

| Setting | `dev` | `release` | Risk / consequence |
|---|---:|---:|---|
| `opt-level` | 0 | 3 | Performance and optimizer behavior differ. |
| `debug-assertions` | true | false | `debug_assert!` and `cfg(debug_assertions)` behavior differs. |
| `overflow-checks` | true | false | Integer overflow can panic in dev but wrap in release for ordinary integer arithmetic. |
| `panic` | unwind | unwind | Platform support and profile overrides matter. |
| `incremental` | true | false | Primarily build-time/storage behavior. |
| `debug` | true | false | Debug information and artifact exposure/size differ. |

A test suite passing in `cargo test` does not automatically prove release arithmetic behavior. Build and test the production profile too.

Recommended baseline for general-purpose production applications:

```toml
[profile.release]
overflow-checks = true
```

Keep the default unwind strategy unless the product's process-level failure policy explicitly requires abort. Avoid changing global compiler flags or target CPU features without a target-specific reason and deployment compatibility tests. `RUSTFLAGS`, Cargo config, build environment variables, linker flags, and profile overrides can materially change artifacts.

For integer domains:

- Use `checked_add`, `checked_mul`, and `TryFrom` when overflow/conversion is an input or business error.
- Use `saturating_*` only when saturation is the specified domain behavior.
- Use `wrapping_*` only when modular arithmetic is intended.
- Avoid unchecked `as` casts for values that can exceed the destination range.
- Test boundary values in release mode as well as debug mode.

## 3. The build is a code-execution trust boundary

The Rust project's own security policy says its toolchain generally assumes source code and dependencies are fully trusted, reviewed, and non-malicious. This is a critical boundary that many Rust users overlook.

Build-time execution can come from:

- `build.rs` scripts;
- procedural macro crates (`proc-macro = true`), which run during compilation and have the compiler process's file and process access;
- native build systems and helper tools invoked by build scripts (`cc`, CMake, bindgen, pkg-config, shell commands, etc.);
- compiler wrappers, linker scripts, custom targets, Cargo plugins/subcommands, and CI actions;
- tests, examples, benches, and code generators that are executed in CI.

A crate can contain entirely safe Rust in its runtime library and still run arbitrary build-time code when compiled. A malicious build script or proc macro can read environment variables, access files available to the build user, use the network if permitted, or tamper with generated outputs. Rust's type system does not sandbox this code.

Controls:

1. Treat dependency addition and version changes as code review, not harmless metadata edits.
2. Inspect new direct dependencies and transitive dependency changes in `Cargo.lock`.
3. Review `build.rs`, proc-macro dependencies, native build scripts, and generated code for high-risk packages.
4. Build untrusted projects in ephemeral, least-privilege environments with no production secrets and restricted network/filesystem access.
5. Separate dependency-fetch, compile, test, package, and deploy credentials. Never expose signing keys or deployment secrets to arbitrary pull-request builds.
6. Pin CI actions and external build tools to immutable versions/SHAs where the platform supports it.
7. Keep Cargo, rustup, rustc, linker, OS packages, and CI images patched.

`cargo check` is not a security sandbox. `cargo test` executes test code. `cargo install` may resolve dependencies differently unless lockfile behavior is controlled; inspect its lockfile and configuration semantics.

## 4. Dependency and registry policy

For deployable applications:

- Commit `Cargo.lock` and use `cargo build --locked` / `cargo test --locked` in CI to fail if dependency resolution would change the lockfile.
- Use `cargo update` as a reviewed maintenance operation, not an incidental CI side effect.
- Run `cargo audit` against RustSec advisories and `cargo deny` for license, source, duplicate, and advisory policy checks where appropriate.
- Consider `cargo vet` or an equivalent review/attestation process for critical dependency trees.
- Generate an SBOM and record provenance for release artifacts when the product's threat model or compliance requirements call for it.
- Review crate ownership, release history, repository health, MSRV, license, feature flags, transitive graph, and maintainer response—not download counts alone.
- Prefer a small dependency set and disable default features when doing so is safe and intentional; do not cargo-cult `default-features = false` without checking required security and platform features.
- Use `--offline` only after dependencies are fetched and lockfile behavior is understood. Offline resolution can differ from online resolution because it uses locally available index/package data.

No scanner proves that a crate is benign. A clean advisory report means no matching known advisory was found in the scanned graph at that time.

## 5. Unsafe, FFI, and abstraction boundaries

Memory safety guarantees stop where unsafe contracts are violated or external code is trusted. Risk concentrates at:

- raw pointer construction, pointer arithmetic, aliasing, provenance, initialization, and lifetime assumptions;
- `MaybeUninit`, `ManuallyDrop`, `from_raw_parts`, custom allocators, atomics, and hand-written synchronization;
- `Send`/`Sync` unsafe impls;
- C ABI layout, enum representation, callback lifetime, thread affinity, and ownership transfer;
- native libraries, kernel APIs, device drivers, OS handles, shared memory, and mapped files;
- serialization/deserialization code that uses unsafe optimizations or trusts lengths/offsets from input.

Controls:

- Minimize unsafe LOC and keep each unsafe block small and locally auditable.
- Document the safety invariant immediately adjacent to each unsafe block and unsafe public API.
- Centralize unsafe code behind a safe API whose invariants are validated at construction.
- Audit all unsafe impls separately; a wrong `Send` or `Sync` impl can invalidate assumptions across the entire program.
- Use Miri for supported undefined-behavior checks, sanitizers/fuzzing where available, and targeted tests; none is a proof.
- Treat FFI input as untrusted even when it originates from another component in the same process.
- Validate ABI layout and panic behavior at every language boundary.

## 6. Concurrency and async: safe code can still become unavailable

### 6.1 A mutex guard can silently serialize the whole service

A Tokio mutex makes it possible to hold a guard across `.await`; that does not make doing so a good design. If a handler holds a shared map lock while waiting for a database or HTTP request, otherwise independent requests can become serialized behind a network round trip. The code can be logically correct and still collapse under load. Prefer to lock briefly, clone a cheap handle (for example an `Arc`-backed pool), release the guard, and then await. If the resource truly requires exclusive access across I/O, model it as an owned task/actor with bounded messaging rather than a global lock where possible.

A synchronous mutex held across `.await` can block an executor worker; on a current-thread runtime, another future can block the only thread needed to release the lock, producing a deadlock. A compiler error catches some patterns, not every runtime topology. Use a lint such as `clippy::await_holding_lock`, inspect guard lifetimes, and test concurrency under load.

### 6.2 Mutex poisoning is not automatic recovery

`std::sync::Mutex` poisoning is advisory. It records that a thread panicked while holding the lock; it does not roll back mutations or prove that protected state is valid or invalid. Blindly calling `.unwrap()` converts subsequent lock attempts into further panics. Blindly recovering with `into_inner()` can expose corrupted invariants. Choose an explicit policy per protected state: terminate/fail closed, validate and repair, restore from durable state, or continue only when the invariant is known to survive interruption.

A subtle implementation detail: `PoisonError` contains the mutex guard. Propagating the error with `?` or retaining it can keep the lock held; attempting to reacquire the same mutex in an error path can deadlock. Avoid complex recovery logic while an error still owns the guard. Do not treat a forum/blog debate about removing poisoning as a settled language change; verify the actual standard-library version and API semantics.

### 6.3 Allocator selection is a workload-specific performance/memory trade-off

The system allocator is a sensible default, not a universal fastest allocator. Highly concurrent workloads that allocate on one thread and free on another can experience allocator contention, cache-line traffic, and tail-latency problems. Community reports in December 2026 describe large workload-specific improvements from alternative allocators, but separate desktop and Kubernetes benchmarks also show that an allocator can improve latency while increasing resident/working-set memory substantially. Never replace the global allocator solely because a blog post or benchmark says it is faster.

Profile the production-shaped workload first. Compare p50/p95/p99 latency, throughput, CPU, RSS, container working set, peak memory, fragmentation/retention after idle, and behavior across target OS/libc/architecture. Keep `#[global_allocator]` in binary entry points, not reusable library crates, unless there is a compelling and documented integration reason. Test all target triples and deployment memory limits.

Common failure modes:

- deadlocks from inconsistent lock ordering or awaiting while holding a synchronous mutex guard;
- lock convoying, starvation, priority inversion, and contention collapse;
- unbounded task spawning and unbounded channel growth;
- cancellation after a partial side effect, leaving state inconsistent;
- retry storms and thundering herds;
- blocking CPU/file/network work on an async executor worker;
- tasks detached without observing their `JoinHandle` result;
- shutdown that stops accepting work but never drains or joins active tasks.

Baseline:

- Prefer task ownership plus bounded channels for resources with a single logical owner.
- Use a synchronous mutex for short, non-awaiting critical sections when contention is low; choose an async mutex only when the guard must remain held across `.await` and the design is justified.
- Never hold a lock across `.await` by default. If unavoidable, document lock order, cancellation behavior, and maximum hold time.
- Bound channel capacity and define backpressure behavior.
- Bound task count and blocking-pool work; use semaphores/admission control for expensive operations.
- Make cancellation safety explicit around database writes, file replacement, message acknowledgements, and external API calls.
- Use idempotency keys or durable workflow state before retrying side effects.
- Signal shutdown, stop intake, drain within a deadline, cancel remaining tasks, join them, and report failures.
- Set timeouts for external operations and use retry budgets with jitter; retries must not multiply load without limit.

## 7. Input and protocol limits

Rust parsing code is not protected from algorithmic complexity or resource exhaustion merely because it is memory-safe.

Apply explicit caps before expensive work:

- HTTP request body and multipart field sizes;
- JSON nesting depth, collection length, string length, and numeric range;
- compressed and decompressed byte counts, archive entry count, and path length;
- image width, height, total pixels, frame count, and decoded byte estimate;
- regex size/complexity and execution limits for user-supplied patterns;
- database page size, query timeout, result count, and transaction duration;
- per-user/per-IP rate, concurrency, and queued work;
- filesystem traversal depth, symlink policy, and allowed roots.

Check size arithmetic with checked operations before allocation. Reject impossible dimensions before decoding. Treat decompression bombs, zip bombs, deeply nested documents, huge regular expressions, and pathological sorting/parsing inputs as first-class threat scenarios.

## 8. TLS trust roots are a packaging and platform policy

A Rust executable does not imply a particular certificate-authority trust-store strategy. Depending on the HTTP/TLS crate, feature flags, target, and platform, trust roots may come from the operating system, a bundled root store, a browser/runtime, or a platform verifier. A bundled store may require a crate update and application rebuild to pick up distrust/removal changes; a system store depends on OS package maintenance and the verifier's behavior. Inspect the exact dependency graph and TLS backend for every supported target, and test certificate rotation, expiry, distrust, and missing-root behavior. Do not infer the active trust source from the presence of a root-certificate crate in `Cargo.lock` alone; target-specific dependencies may not be active on the current build target.

## 9. Data confidentiality and cleanup

Dropping a `String` or `Vec<u8>` does not guarantee the underlying bytes are securely erased. The `Vec` documentation explicitly warns that removed elements are not overwritten and that even a normal zeroing write may be optimized away if it has no observable side effect.

For secrets:

- Minimize copies and lifetime of secret material.
- Avoid `Debug`/`Display` implementations that expose secrets; redact logs, traces, metrics, panic reports, and error context.
- Use a vetted zeroization crate or platform primitive where erasure is a requirement; understand optimizer guarantees and copies outside the buffer.
- Do not rely on `clear`, `drop`, or `shrink_to_fit` as secure erasure.
- Avoid putting credentials in environment variables or build-time environments when a narrower secret delivery mechanism is available.
- Consider swap, core dumps, crash dumps, hibernation, and process snapshots in the deployment threat model.

## 10. Recommended project configuration

### `Cargo.toml`

```toml
[package]
edition = "2024"
rust-version = "1.85" # Example floor only; choose and test the project's actual MSRV.

[profile.release]
overflow-checks = true

[lints.rust]
unsafe_op_in_unsafe_fn = "deny"

[lints.clippy]
# Enable selectively after reviewing project-specific false positives.
```

Do not copy the example `rust-version` blindly. Use the lowest compiler version the project actually supports and test it in CI. For a codebase with no unsafe code, consider crate-level `#![forbid(unsafe_code)]`; if FFI/unsafe is necessary, isolate it in a small audited crate rather than forbidding it indiscriminately across all dependencies.

### CI minimum

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features --locked
cargo build --workspace --release --locked
cargo audit
cargo deny check
```

Adjust `--all-features` if feature combinations are mutually exclusive or intentionally unsupported; add a feature-matrix job that tests valid combinations. Add MSRV CI, target-specific builds, fuzzing, Miri, Loom, sanitizers, coverage, and integration tests according to risk. A Clippy-clean build is not a proof of correctness.

### Build reproducibility and environment

- Pin the toolchain in `rust-toolchain.toml` for a repository or CI image when reproducibility matters; update it deliberately.
- Record target triple, linker, system libraries, environment variables, Cargo config, feature set, and profile for release builds.
- Inspect project `.cargo/config.toml`, user `$CARGO_HOME/config.toml`, environment variables (`RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_PROFILE_*`, target variables), wrappers, and linker configuration. These can override assumptions in `Cargo.toml`.
- Avoid `-C target-cpu=native` for portable artifacts unless deployment hardware is guaranteed to support the emitted instructions.
- Do not use nightly or `-Z` options in production without a deliberate toolchain policy and reproducible validation.
- Produce artifacts in clean, controlled CI environments; do not reuse writable build caches across mutually untrusted tenants.

## 11. Verification matrix

| Concern | Useful verification | What it does not prove |
|---|---|---|
| Known vulnerable dependencies | `cargo audit`, `cargo deny` | No unknown vulnerability or malicious crate |
| Unsafe undefined behavior | Miri, sanitizers, focused review | All possible executions are sound |
| Concurrency interleavings | Loom, stress tests | Every real-world schedule/platform behavior |
| Input edge cases | Proptest, fuzzing, boundary tests | Absence of all parser/logic flaws |
| Resource exhaustion | Load tests, quotas, memory profiling, queue metrics | Production behavior under every workload |
| Release profile differences | Release-mode tests and integration tests | Correctness on every target/compiler |
| Reproducibility | Locked dependencies, pinned toolchain, artifact provenance | Trustworthiness of all pinned inputs |
| Failure recovery | Fault injection, kill/restart tests, chaos tests | All external failure modes |

## 12. Review checklist for every Rust project

- [ ] Is the toolchain channel/version pinned or intentionally floating?
- [ ] Is the edition/MSRV explicit and tested?
- [ ] Is `Cargo.lock` committed for the application and CI locked?
- [ ] Were dependency changes reviewed, including build scripts and proc macros?
- [ ] Are builds of untrusted PRs isolated from secrets and privileged runners?
- [ ] Are Cargo config, environment variables, rustflags, target flags, and linker inputs known?
- [ ] Are release overflow checks enabled or is the alternative explicitly justified and tested?
- [ ] Is panic/unwind/abort policy intentional for this product and target?
- [ ] Are memory, stack, CPU, file, network, queue, task, and concurrency limits explicit?
- [ ] Are untrusted input sizes, nesting, decompression, image dimensions, and query results capped?
- [ ] Are all async queues bounded and all spawned task outcomes observed?
- [ ] Are cancellation, retry, idempotency, and graceful shutdown defined?
- [ ] Is unsafe code isolated, documented, tested, and audited, including unsafe trait impls?
- [ ] Are FFI boundaries checked for ABI, ownership, lifetime, thread, and panic rules?
- [ ] Are secrets redacted and securely erased where required?
- [ ] Are dependency, fuzz, concurrency, release, resource, and recovery checks appropriate to the threat model?
- [ ] Are metrics and alerts present for memory, queue depth, latency, task failures, restarts, and resource saturation?

## 13. What the community sources reveal—and do not prove

The Rust Community landing page is primarily a directory: Users Forum, Internals Forum, Zulip, learning links, events, moderation, and community standards. Its code of conduct is a social safety policy, not a software-security specification. The linked Rust security policy is much more operationally relevant: it describes reporting/disclosure and explicitly states that the Rust toolchain assumes source and dependencies are trusted; third-party crates are outside the Rust project's own vulnerability-response scope.

The latest This Week in Rust issue is a curated digest, not a security audit or normative specification. It is useful as a radar for emerging concerns. The December 2026 issues surfaced several themes directly relevant to this guide:

- Rust Tokio mutex versus standard mutex: synchronization choice is a correctness/lifecycle issue, not simply a speed contest.
- Allocator selection and cross-platform allocator behavior: memory behavior must be measured on the actual workload and target.
- Crates.io hardening, registry signing/TUF/Merkle-tree proposals: package provenance and registry integrity are separate from memory safety.
- BorrowSanitizer and end-to-end executable specifications: runtime instrumentation and stronger verification are active areas, not guarantees every application already receives.
- Unsafe/FFI and kernel boundary discussions: the safe-language subset does not remove the need to reason about external state and contracts.
- Certificate authority roots: a Rust binary does not automatically imply a correct or portable trust-store policy; TLS trust roots depend on libraries, platform integration, and packaging choices.
- Mutex poisoning discussions: poisoning is not a universal recovery guarantee; code must decide whether state is still valid after a panic, and error propagation can retain a lock guard.
- Async mutex examples: a lock held across `.await` can serialize independent network requests or deadlock a single-thread executor even when the code compiles.
- Allocator comparisons: allocator contention is possible, but an allocator that improves latency can also increase RSS/working-set memory; select only from production-shaped measurements.
- TLS trust-root analysis: inspect the actual target-specific TLS backend and trust store; a lockfile entry alone does not prove the crate is active on the deployed target.

Treat newsletter links as leads. Confirm technical claims against the Rust Reference, Cargo Book, standard-library documentation, RFC status, and the relevant crate/platform documentation before adopting a technique.

## Sources

- [Rust Reference: Behavior not considered unsafe](https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html)
- [Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Cargo Book: Build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [Rust Reference: Procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [`std::alloc::handle_alloc_error`](https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html)
- [`std::alloc::GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
- [`std::vec::Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [Cargo commands: `--locked` and `--offline`](https://doc.rust-lang.org/cargo/commands/cargo.html)
- [Cargo install lockfile behavior](https://doc.rust-lang.org/cargo/commands/cargo-install.html)
- [Rust security policy](https://rust-lang.org/policies/security/)
- [Rust community](https://rust-lang.org/community/)
- [Rust code of conduct](https://rust-lang.org/policies/code-of-conduct/)
- [This Week in Rust 682, 2026-12-16](https://this-week-in-rust.org/blog/2026/12/16/this-week-in-rust-682/)
- [This Week in Rust 681, 2026-12-09](https://this-week-in-rust.org/blog/2026/12/09/this-week-in-rust-681/)
- [Tokio Mutex vs standard Mutex: lifecycle and lock-scope analysis](https://pdiffley.dev/blog/rust_tokio_vs_std_mutex)
- [Allocator contention in a Tokio service](https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/)
- [Cross-platform allocator benchmark and memory trade-offs](https://vilgelm.com/blog/19-cross-platform-rust-allocators-why-i-chose-mimalloc-over/)
- [Mutex poisoning discussion](https://lucumr.pocoo.org/2026/11/25/poisoning/) and [counterpoint](https://bertptrs.nl/2026/11/16/mutex-poisoning-is-not-for-everyone.html)
- [TLS certificate-root handling in Rust projects](https://blog.legoktm.com/2026/11/15/most-rust-projects-dont-bundle-ca-roots.html)
- [This Week in Rust archive](https://this-week-in-rust.org/blog/archives/index.html)
