# Research source register

**Access date for all links below:** 2026-12-22. Web pages and crate releases can change. Version observations are a dated snapshot, not permanent compatibility guarantees. Official language and tool docs take precedence over community opinion. The source register distinguishes user-supplied portals from independently verified engineering/agent documentation.

## A. User-supplied sources inspected

| Source | Title / material inspected | Purpose and supported use in this playbook | Limits |
|---|---|---|---|
| https://doc.rust-lang.org/stable/std/index.html | The Rust Standard Library documentation index | Authoritative entry point to stable standard-library modules and APIs; supports std API lookup | Dynamic stable docs; not a complete Rust language specification or third-party crate guide |
| https://internals.rust-lang.org/ | Rust Internals forum portal and category index | Community discussion categories for language design, compiler, libraries, tools/infrastructure and project direction; useful for discovering design debates | Community discussion, proposals and opinions are not automatically accepted, stable, or normative |
| https://this-week-in-rust.org/ | This Week in Rust; current issue inspected: issue 682, 2026-12-16 | Community newsletter aggregating releases, articles, calls for participation and project news; useful as a discovery feed | Newsletter links are not authoritative API documentation; each claim should be checked at its primary source |
| https://users.rust-lang.org/ | Rust Users Forum portal | Peer-support and practical usage discussions; supplementary source for common problems and trade-offs | Answers vary in quality and may become outdated; verify solutions against current official documentation |
| https://goals.rust-lang.org/ | Rust Project Goals 2026 portal | Roadmap and stated project goals; useful to understand areas of project activity and planned work | A project goal is not proof a feature has shipped or is stable; distinguish planned work from released behavior |

**Source-access note:** these five supplied web portals were reachable and inspected at their public entry points and relevant current listings. This is not a claim that every post, archived newsletter, forum thread, or linked discussion was exhaustively read. No C# Engineering Playbook, personal conventions document, source-code attachment, or other user-authored source material was attached or linked. No personal engineering knowledge is attributed to these portals.

## B. Official Rust language, tooling, and API guidance

| Source | Supported claim / use |
|---|---|
| [The Rust Programming Language — Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) | Ownership, borrowing, references, moves and borrowing rules |
| [The Rust Book — Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) | `Result`, `Option`, recoverable errors and panic concepts |
| [The Rust Book — Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html) | Threads, shared state and concurrency foundations |
| [The Rust Reference — Traits](https://doc.rust-lang.org/reference/items/traits.html) | Trait definitions and implementation behavior |
| [The Rust Reference — Trait Objects](https://doc.rust-lang.org/reference/types/trait-object.html) | Trait object semantics and dynamic dispatch concepts |
| [Rust Standard Library](https://doc.rust-lang.org/std/) | Stable library API reference |
| [Rust 2024 Edition Guide](https://doc.rust-lang.org/stable/edition-guide/rust-2024/index.html) | Edition migration and edition behavior; Rust 2024 edition floor is Rust 1.85 |
| [Rust 1.100.0 release announcement](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/) | Current stable compiler snapshot verified on the research date (released 2026-11-12); not the playbook MSRV |
| [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) | Workspace package membership, shared configuration and dependency management |
| [Cargo SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) | Compatibility and public API versioning concepts |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) and [Checklist](https://rust-lang.github.io/api-guidelines/checklist.html) | Public library API naming, ergonomics, documentation, compatibility recommendations; guidance rather than compiler-enforced rules |
| [Clippy](https://doc.rust-lang.org/clippy/) | Lint usage and lint configuration |
| [rustfmt](https://rust-lang.github.io/rustfmt/) | Rust formatting tool and configuration |
| [Rust compiler codegen options](https://doc.rust-lang.org/rustc/codegen-options/index.html) | Compiler/codegen options, including panic strategy context |
| [Rust Security Policy](https://rust-lang.org/policies/security/) | Rust project's security reporting and policy context |

## C. Frameworks, persistence, testing, and operations

| Source | Supported claim / use |
|---|---|
| [Tokio documentation](https://tokio.rs/tokio/) and [crate docs](https://docs.rs/tokio/latest/tokio/) | Tokio runtime/task/synchronization model. Crate docs showed Tokio 1.55.0 at research time; verify latest version before pinning |
| [Tokio Shared State tutorial](https://tokio.rs/tokio/tutorial/shared-state) | Mutex and shared-state selection guidance |
| [Tokio Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown) | Shutdown signaling, cancellation and task lifecycle guidance |
| [Axum crate documentation](https://docs.rs/axum/latest/axum/) | Axum handlers, extractors, routing, state and Tower ecosystem; docs showed 0.8.9 in the research snapshot |
| [Actix Web documentation](https://docs.rs/actix-web/latest/actix_web/) and [official guide](https://actix.rs/docs/) | Actix Web framework APIs and usage; docs showed 4.24.2 in the research snapshot |
| [SQLx crate docs](https://docs.rs/sqlx/latest/sqlx/) | Async SQL-first client and supported core database options |
| [SQLx SQL Server crate docs](https://docs.rs/sqlx-sqlserver/latest/sqlx_sqlserver/) | Separate SQL Server driver package; do not conflate it with SQLx's standard Postgres/MySQL/SQLite feature list |
| [Diesel Getting Started](https://diesel.rs/guides/getting-started) | Diesel setup, database support and minimum Rust version documented by project |
| [SeaORM database/runtime configuration](https://www.sea-ql.org/SeaORM/docs/install-and-config/database-and-async-runtime/) | Standard SeaORM database and async runtime feature selection |
| [SeaORM documentation](https://www.sea-ql.org/docs/sea-orm-x/sea_orm/) | Separately documented MSSQL support/availability; verify version and commercial/license requirements |
| [Tiberius crate docs](https://docs.rs/tiberius/latest/tiberius/) | Rust SQL Server/TDS client and async usage |
| [Utoipa crate docs](https://docs.rs/utoipa/latest/utoipa/) | OpenAPI schema/documentation integration for Rust APIs |
| [Criterion crate docs](https://docs.rs/criterion/latest/criterion/) | Statistical benchmarking framework and benchmark setup |
| [cargo-audit crate docs](https://docs.rs/cargo-audit/latest/cargo_audit/) | Dependency advisory checking against RustSec data; not a full security proof |
| [Tauri v2 documentation](https://v2.tauri.app/) | Desktop application architecture, commands and capability model |
| [egui crate docs](https://docs.rs/egui/latest/egui/) | Immediate-mode GUI APIs and eframe ecosystem |

Crate documentation provides current API information but does not by itself establish long-term maintenance quality. Before adopting any crate, verify recent releases, issue/PR activity, security advisories, MSRV, license, compatibility with your toolchain, transitive dependency risk, and suitability for the actual target.

## D. Rust patterns, ownership, concurrency, and verification

| Source | Supported claim / use |
|---|---|
| [Rust Book — Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) | Ownership/borrowing and compile-time memory management foundations |
| [Rust API Guidelines — Type safety](https://rust-lang.github.io/api-guidelines/type-safety.html) | Newtype pattern, builders, type-driven API constraints |
| [Rust API Guidelines — Dependability](https://rust-lang.github.io/api-guidelines/dependability.html) | Validate inputs and prefer statically constrained arguments where practical |
| [Rust API Guidelines — Flexibility](https://rust-lang.github.io/api-guidelines/flexibility.html) | Trait-object compatibility and public API design trade-offs |
| [Rust Reference — Trait objects](https://doc.rust-lang.org/reference/types/trait-object.html) | Trait-object type semantics and dynamic-dispatch model |
| [Rust Book — Smart pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) and [`RefCell`](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html) | `Box`, `Rc`, `Arc`, runtime borrow checking, and interior mutability choices |
| [`std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html) | Borrowed-or-owned clone-on-write values |
| [Rust Book — Drop](https://doc.rust-lang.org/book/ch15-03-drop.html) | Scope-based resource cleanup through destructors |
| [Rustonomicon — Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html) | Thread transfer/sharing contracts and unsafe marker-trait implications |
| [Tokio — Shared State](https://tokio.rs/tokio/tutorial/shared-state) and [Channels](https://tokio.rs/tokio/tutorial/channels) | Mutex versus message-passing ownership for async applications |
| [Tokio — Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown) and [Async Book — Cancellation](https://rust-lang.github.io/async-book/part-reference/cancellation.html) | Cancellation, task shutdown, joining and cancellation-safety concerns |
| [The Rust Book — Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html) | Lazy iterator pipelines and composition |
| [Rust Blog — GAT stabilization](https://blog.rust-lang.org/2022/10/28/gats-stabilization/) and [GAT initiative — lending patterns](https://rust-lang.github.io/generic-associated-types-initiative/design_patterns/iterable.html) | Generic associated types and specialized lending-iterator APIs |
| [`std::pin`](https://doc.rust-lang.org/std/pin/) | Pinning contract and address-sensitive data/futures |
| [Cargo — Features](https://doc.rust-lang.org/cargo/reference/features.html), [Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), and [Rust Reference — Conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html) | Additive feature design, feature unification, workspace boundaries and target-specific compilation |
| [Proptest introduction](https://proptest-rs.github.io/proptest/intro.html) | Property-based generation and shrinking; complementary to example-based tests |
| [Tokio Loom](https://github.com/tokio-rs/loom) | Model/permutation testing for concurrent Rust synchronization algorithms; only sees operations using Loom replacements |
| [Miri](https://github.com/rust-lang/miri) | Interpreter-based detection of supported undefined-behavior classes in unsafe code; not a proof |
| [Criterion book](https://criterion-rs.github.io/book/) | Statistics-driven microbenchmarking and regression measurement |

## E. Agent Skills format and platform discovery

| Source | Supported claim / use |
|---|---|
| [Agent Skills home](https://agentskills.io/home) and [Specification](https://agentskills.io/specification) | Open folder-based skill format, `SKILL.md`, metadata, naming constraints and progressive disclosure |
| [OpenAI Skills guide](https://developers.openai.com/api/docs/guides/tools-skills) | OpenAI's documented skill integration concepts; product surfaces may have distinct hosting/packaging requirements |
| [OpenAI Developers: Using skills to accelerate OSS maintenance](https://developers.openai.com/blog/skills-agents-sdk) | OpenAI Codex repo-local `.agents/skills/` workflow and progressive-disclosure usage |
| [OpenAI Codex skill practices](https://developers.openai.com/blog/rethinking-skills-and-prompts-for-gpt-6-astra) | Current Codex skill composition and instruction-size trade-offs |
| [Claude Agent Skills overview](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview) | Claude's support, local filesystem use and hosted-product distinctions |
| [GitHub Copilot: Add skills to coding agent](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/add-skills) | Copilot skill locations and supported repository/user skill configuration |
| [VS Code Agent Skills reference](https://code.visualstudio.com/docs/agents/reference/agent-skills-reference) | Agent-specific project/user directories and integration behavior in VS Code |
| [OpenCode Skills docs](https://opencode.ai/docs/skills) | OpenCode project/global and compatibility skill directories |
| [Gemini CLI Agent Skills](https://geminicli.com/docs/cli/using-agent-skills/) and [Skills docs](https://geminicli.com/docs/cli/skills/) | Gemini CLI skill discovery, workspace/user locations and commands |
| [Cursor 2.4 changelog](https://cursor.com/changelog/2-4) and [Cursor SDK announcement](https://cursor.com/blog/typescript-sdk) | Cursor Agent Skills availability in editor/CLI and `.cursor/skills` project convention |

## F. Conflicts and resolutions

- **Community sources vs normative documentation:** forum discussions and newsletters are useful discovery sources, but Rust Reference/Book/std docs and crate maintainers' official docs control claims about semantics and APIs.
- **Roadmaps vs releases:** Project Goals describes priorities and ongoing/planned efforts. It is not treated as proof of stable compiler functionality; only released official documentation is used for implementation guidance.
- **Skill format vs host conventions:** Agent Skills provides common content structure, but project/global discovery folders differ by agent and some products have distinct hosted workflows. The portability guide lists each host's documented locations and calls out uncertainty rather than asserting universal support.
- **Database backend labels:** SQLx, Diesel, SeaORM, and Tiberius are not interchangeable. SQL Server support is treated separately where the project docs show a separate driver/package or availability path.

## G. Research methodology

The research snapshot was taken on 2026-12-22. Primary-source documentation was preferred for language and API behavior. Crate versions mentioned are contextual observations only. Platform support statements are date-stamped and should be re-verified before installation. The Fieldbook's additional design guidance (for example, typed Insert/Edit/Delete commands and minimal ports) is identified as a recommendation, not a claim extracted from a supplied source.


## H. User-supplied GitHub repositories inspected

Research snapshot: 2026-12-22. The review covered repository landing pages/README files and available root or workspace manifests/tree listings. Representative source files were retrieved for selected projects. The case-study document states the precise scope and access limits for each repository; this is not an exhaustive audit of every file or historical commit.

| Repository | Material used | Claims supported |
|---|---|---|
| [TheAlgorithms/Rust](https://github.com/TheAlgorithms/Rust) | README, root `Cargo.toml`, `src/lib.rs`, tree | Educational algorithm catalog, topic modules, edition 2021, optional features, QuickCheck dev dependencies and lint configuration. |
| [juspay/hyperswitch](https://github.com/juspay/hyperswitch) | README architecture overview, workspace `Cargo.toml`, router manifest and `crates/router/src/lib.rs` | Multi-crate payments platform, Actix router, feature composition, explicit crate boundaries and workspace lint/release policy. |
| [Kuberwastaken/claurst](https://github.com/Kuberwastaken/claurst) | README, `src-rust/Cargo.toml`, `crates/api/src/provider.rs`, `crates/api/src/registry.rs` | Rust 2021 workspace decomposition, runtime-selected `Arc<dyn LlmProvider>` adapters, focused async streaming trait, provider registry and TUI-sensitive unwind panic policy. |
| [storytold/filmcraft](https://github.com/storytold/filmcraft) | Workspace manifest, `crates/project/src/lib.rs`, `crates/engine/src/lib.rs`, README | Edition 2024 workspace, domain crate decomposition, serializable project model, Arc/copy-on-write description, stable command façade shared by multiple frontends. |
| [storytold/pdfcraft](https://github.com/storytold/pdfcraft) | Workspace manifest, app entry point, README | Edition 2024 workspace, app/CLI/library separation, shared framework facade and explicit UI/engine responsibility notes. |
| [farion1231/cc-switch](https://github.com/farion1231/cc-switch) | README, `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, database module and migration source | Tauri 2/Rust 2021 backend, agent-specific config modules, service/command boundaries, rusqlite connection sharing and transactional JSON-to-SQLite migration. URL was supplied twice and reviewed once. |
| [rust-lang/rustlings](https://github.com/rust-lang/rustlings) | README, root manifest and `src/main.rs` | Edition 2024 CLI, clap/serde/TOML usage, platform-specific dependencies, unsafe/lint policy. |
| [tw93/Pake](https://github.com/tw93/Pake) | README, `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/src/app/invoke.rs` | Tauri Rust backend, application module boundaries, startup visibility atomics, target-specific native integration and feature-gated capabilities. |
| [storytold/photocraft](https://github.com/storytold/photocraft) | Workspace manifest, README | Edition 2024 workspace and domain-specific decomposition for image codecs, raster/vector, engine, UI, platform and testkit. |
| [tauri-apps/tauri](https://github.com/tauri-apps/tauri) | Workspace manifest, README, runtime crate entry point | Framework-level multi-crate split across facade, runtime, macros, utilities, build/codegen, CLI, bundler, plugins and tests. |
| [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) | Root manifest, README and repository tree | Cross-platform remote desktop package with target-specific dependencies, features, library/binary outputs and native integration. |
| [morluto/rea](https://github.com/morluto/rea) | README, repository tree and `.agents/skills/` paths | Evidence-oriented reverse-engineering workflow and modular agent skill/reference organization. It is not a Rust-only implementation; do not treat it as Rust architecture evidence. |

See [`architecture-examples/project-case-studies.md`](architecture-examples/project-case-studies.md) for observations, transferable lessons, cautions, and a synthesized Rust-native default architecture. See [`decision-guides/rust-leverage-patterns.md`](decision-guides/rust-leverage-patterns.md) for the distilled pattern catalogue and application criteria.

## I. Security, memory, build integrity, and runtime reliability

| Source | Supported claim / use |
|---|---|
| [Rust Reference: Behavior not considered unsafe](https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html) | Deadlocks, resource leaks, destructor bypass, and integer overflow are not automatically `unsafe`; distinguishes memory safety from availability/correctness. |
| [Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) | Built-in dev/release defaults, overflow-check behavior, panic strategy, debug assertions, and profile overrides. |
| [Cargo Book: Build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) | `build.rs` compiles and executes before package compilation; build-time native/code-generation integration. |
| [Rust Reference: Procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html) | Procedural macros execute during compilation with compiler process resources and share build-script security concerns. |
| [`std::alloc::handle_alloc_error`](https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html) and [`GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html) | Standard allocation failure behavior and unsafe custom allocator contracts; ordinary `std` default abort behavior is documented. |
| [`std::vec::Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html) | Capacity/heap behavior and explicit warning that removal/drop is not secure memory erasure. |
| [Cargo commands](https://doc.rust-lang.org/cargo/commands/cargo.html) and [`cargo install`](https://doc.rust-lang.org/cargo/commands/cargo-install.html) | `--locked`, `--offline`, lockfile and resolution caveats. |
| [Rust Security Policy](https://rust-lang.org/policies/security/) | Toolchain trust assumptions, third-party crate scope, vulnerability reporting and disclosure. |
| [Tokio Mutex vs standard Mutex](https://pdiffley.dev/blog/rust_tokio_vs_std_mutex) | Guard lifetime across `.await`, lock-scope bottlenecks, and executor deadlock scenarios; community engineering article, not normative API documentation. |
| [Allocator contention in a Tokio service](https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/) and [cross-platform allocator comparison](https://vilgelm.com/blog/19-cross-platform-rust-allocators-why-i-chose-mimalloc-over/) | Workload-specific allocator contention, cross-thread frees, and latency/RSS trade-offs; benchmark reports are not universal defaults. |
| [Mutex poisoning discussion](https://lucumr.pocoo.org/2026/11/25/poisoning/) and [counterpoint](https://bertptrs.nl/2026/11/16/mutex-poisoning-is-not-for-everyone.html) | Poisoning semantics, recovery-policy disagreement, and the risk that a `PoisonError` retains a guard; community analysis. |
| [TLS certificate-root handling in Rust projects](https://blog.legoktm.com/2026/11/15/most-rust-projects-dont-bundle-ca-roots.html) | Platform verifier/system store versus bundled roots and target-specific dependency interpretation; verify against the chosen TLS crate/version. |
| [Rust Community](https://rust-lang.org/community/), [Code of Conduct](https://rust-lang.org/policies/code-of-conduct/) | Official community venues and social moderation policy; not technical security specifications. |
| [This Week in Rust 682](https://this-week-in-rust.org/blog/2026/12/16/this-week-in-rust-682/), [681](https://this-week-in-rust.org/blog/2026/12/09/this-week-in-rust-681/), [680](https://this-week-in-rust.org/blog/2026/12/02/this-week-in-rust-680/), [679](https://this-week-in-rust.org/blog/2026/11/25/this-week-in-rust-679/), [678](https://this-week-in-rust.org/blog/2026/11/18/this-week-in-rust-678/) | Community-news discovery leads on allocator selection, Tokio mutex semantics, supply-chain hardening, registry signing/TUF, BorrowSanitizer, unsafe/FFI, mutex poisoning, and certificate-root packaging; verify claims against normative sources. |



## J. Rust binary reverse engineering, client tampering, and release hardening

Research snapshot: 2026-12-22. The following sources support the new [Rust Binary Reverse Engineering and Hardening Field Guide](decision-guides/rust-binary-reversing-hardening.md). Distinguish malware reverse-engineering case studies from evidence of commercial-product compromise.

| Source | Supported claim / use |
|---|---|
| [JPCERT/CC — Study of Binaries Created with Rust through Reverse Engineering (2026-03-12)](https://blogs.jpcert.or.jp/en/2026/03/rust_research_en.html) and [sample-study repository](https://github.com/JPCERTCC/rust-binary-analysis-research-en) | Rust-specific binary study covering Cargo profiles, strings, names, closures, enums, panic, iterators, traits, collections, generics, smart pointers, and binary layout. Lab used Rust/Cargo 1.82.0, Windows MSVC, and IDA 8.3. |
| [Microsoft Threat Intelligence — Unveiling RIFT (2025-06-27)](https://www.microsoft.com/en-us/security/blog/2025/06/27/unveiling-rift-enhancing-rust-malware-analysis-through-pattern-matching/) and [RIFT repository](https://github.com/microsoft/RIFT) | Reverse-engineering case study: compiler fingerprints, extracted dependency clues, FLIRT signatures, binary diffing, and analysis of RALord/SPICA. Metrics in the article are from its specific comparison experiment. |
| [Check Point Research — Inside Akira Ransomware's Rust Experiment (2024-12-03)](https://research.checkpoint.com/2024/inside-akira-ransomwares-rust-experiment/) | Optimized Rust binary case study showing recovered control flow, closures, iterators, inlined library behavior, and embedded cryptographic design. |
| [Check Point Research — Rust Binary Analysis, Feature by Feature (2023-06-06)](https://research.checkpoint.com/2023/rust-binary-analysis-feature-by-feature/) | Rust-specific compiler/assembly idioms; bounded lab sample, not a blind stripped-binary case study. |
| [Kaspersky Securelist — A Bad Luck BlackCat (2022-04-07)](https://securelist.com/a-bad-luck-blackcat/106254/) | Early documented Rust ransomware analysis; supports the fact that binary strings, command behavior, and dependency/library details can be recovered. |
| [The rustc Book — Codegen Options](https://doc.rust-lang.org/rustc/codegen-options/index.html) | Exact `strip` behavior and explicit warning that symbol stripping is not a meaningful security or obfuscation measure against disassemblers/decompilers. |
| [Cargo Book — Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) | Dev/release profile defaults, debug info, symbols, overflow checks, and config/env overrides. |
| [The rustc Book — Remap Source Paths](https://doc.rust-lang.org/rustc/remap-source-paths.html) | `--remap-path-prefix` behavior and best-effort path remapping. |
| [MITRE CWE-602](https://cwe.mitre.org/data/definitions/602.html), [CWE-603](https://cwe.mitre.org/data/definitions/603.html), and [CWE-321](https://cwe.mitre.org/data/definitions/321.html) | Client-side enforcement, client-side authentication, and hard-coded cryptographic key weaknesses; language-independent. |
| [OWASP MASWE-0004](https://mas.owasp.org/MASWE/MASVS-STORAGE/MASWE-0004/), [OWASP anti-reversing defenses](https://mas.owasp.org/MASTG/0x05j-Testing-Resiliency-Against-Reverse-Engineering/), and [OWASP MASVS Resilience](https://mas.owasp.org/MASVS/11-MASVS-RESILIENCE/) | Client package secrets and anti-reversing limitations. OWASP material is mobile-centric; use as a threat-model analogue, not a Rust desktop standard. |
| [Tauri Security](https://tauri.app/security/), [Permissions](https://tauri.app/security/permissions/), [Capabilities](https://tauri.app/security/capabilities/), [Isolation Pattern](https://tauri.app/concept/inter-process-communication/isolation/), and [Updater](https://tauri.app/plugin/updater/) | Rust/WebView trust boundaries, permissions, IPC isolation, and signed update design. |
| [RustSec](https://rustsec.org/), [`cargo-audit`](https://github.com/rustsec/rustsec), [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny), and [Cargo Vet](https://mozilla.github.io/cargo-vet/) | Rust dependency advisory scanning, source/license/bans policy, and third-party crate auditing. |
| [`zeroize`](https://docs.rs/zeroize/latest/zeroize/) and [`secrecy`](https://docs.rs/secrecy/latest/secrecy/) | Secret-memory wiping and reducing accidental exposure; not protection for embedded constants or against a process owner. |
| [Rust Security Response Team — Supply chain attack on arrayref (2026-08-20)](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/), [RustSec RUSTSEC-2026-0260](https://rustsec.org/advisories/RUSTSEC-2026-0260), [RUSTSEC-2026-0265](https://rustsec.org/advisories/RUSTSEC-2026-0265), and [Wiz incident analysis](https://www.wiz.io/blog/rust-supply-chain-attack-on-arrayref-significant-overlap-with-dprk-campaigns) | Documented compromised crate releases and malicious build-script execution; distinguishes Cargo supply-chain compromise from binary reverse engineering and clarifies that `--locked` does not validate a malicious locked version. |



## K. Rustcore project engineering, secure coding, and model-neutral workflow

Research snapshot: 2026-12-22. These sources support `skills/rustcore-project-engineering/`.

| Source | Supported claim / use |
|---|---|
| [Rust Secure Code Working Group](https://github.com/rust-secure-code/wg) | Ecosystem mission: reduce need for dangerous features, make security mistakes machine-detectable, and improve security-sensitive Rust practices; links to cargo-audit, cargo-geiger, cargo-supply-chain, and safety-dance. |
| [Microsoft Pragmatic Rust Guidelines — Universal](https://microsoft.github.io/rust-guidelines/guidelines/universal/) | Practical engineering guidance including static verification with compiler lints, Clippy, rustfmt, cargo-audit, cargo-hack, cargo-udeps, and Miri; recommendations must still be adapted to project constraints. |
| [ANSSI — Programming Rules to Develop Secure Applications with Rust](https://www.ssi.gouv.fr/uploads/2020/06/anssi-guide-programming_rules_to_develop_secure_applications_with_rust-v1.0.pdf) | Security-oriented Rust programming guidance; cautions against overriding important development checks and hidden compiler environment configuration. Verify applicability against current Rust/Cargo versions. |
| [Rust Security Policy](https://rust-lang.org/security.html) | Rust toolchain trust assumptions: source and dependencies are expected to be trusted/reviewed; third-party crates are handled under separate policies. |
| [Cargo Manifest — lint configuration](https://doc.rust-lang.org/cargo/reference/manifest.html) and [rustc allowed-by-default lints](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html) | Project-level lint configuration and `unsafe_code` lint behavior; use `forbid`/`deny` according to crate requirements, not blindly across all FFI crates. |
| [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable) | Embedding dependency metadata in production binaries to support artifact-level dependency inventory and auditing; metadata is not a safety proof. |
| [Google — Open-sourcing our Rust crate audits](https://opensource.googleblog.com/2023/05/open-sourcing-our-rust-crate-audits.html) | Shared human dependency audits and Cargo Vet policy; demonstrates risk-based dependency review and the distinction between safe-to-run and safe-to-deploy. |
| [OWASP MASVS Resilience](https://github.com/OWASP/masvs/blob/master/Document/11-MASVS-RESILIENCE.md) | Anti-reversing/anti-tampering are defense-in-depth resilience measures, not substitutes for other security controls; the source is mobile-focused and must be adapted to desktop/server threat models. |
| [OWASP MASTG — Resilience Against Reverse Engineering](https://mas.owasp.org/MASTG/0x05j-Testing-Resiliency-Against-Reverse-Engineering/) | Threat-based assessment of anti-reversing controls and their limitations. |
| [Counterexamples in Safe Rust (ASE 2024)](https://web.cs.ucdavis.edu/~cdstanford/doc/2024/ASEW24a.pdf) | Research discussing unsafe abstractions, safe API pitfalls, and verification/supply-chain tools; use as research context, not a claim that all examples are exploited in the wild. |
| [USENIX Security 2023 — Understanding Unsafe Rust](https://www.usenix.org/system/files/usenixsecurity23-holtervennhoff.pdf) | Empirical study of unsafe Rust practices and tooling such as Miri; supports targeted unsafe-code review and verification. |

The Rustcore skill uses these sources to define a decision process, not a universal configuration profile. Resource budgets, target support, security controls, and tool selection must be established from each project's facts.
