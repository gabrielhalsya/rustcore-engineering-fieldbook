# Rust repository case studies

Research snapshot: 2026-12-22. These are observations from public repository entry points, README material, root Cargo manifests/workspace trees, and representative source files listed below. They are not a claim that every file, commit, issue, or subsystem in these large repositories was exhaustively audited. Repository default branches move; re-check the linked source before copying an implementation.

## Scope and evidence

| Repository | Material inspected | Observed architecture signals | Transferable lesson | Caution |
|---|---|---|---|---|
| [TheAlgorithms/Rust](https://github.com/TheAlgorithms/Rust) | README, root `Cargo.toml`, `src/lib.rs`, root tree | Single package, topic-oriented modules, algorithm-focused functions, optional `big-math` feature, QuickCheck dev dependencies, strong Clippy configuration. Root manifest uses edition 2021 in the inspected revision. | Keep focused algorithms independently testable; use modules for topic boundaries; use feature flags for genuinely optional capability; property-based testing suits algorithmic invariants. | Educational algorithm catalog, not a production application architecture. Do not infer service/domain layering from it. |
| [juspay/hyperswitch](https://github.com/juspay/hyperswitch) | README architectural overview, workspace manifest, `crates/router/src/lib.rs`, `crates/router/Cargo.toml` | Cargo workspace with `crates/*`; explicit domain models, interfaces, connector and storage crates visible in workspace; Actix Web router; extensive feature composition; workspace lint policy forbids unsafe in the root config; production-oriented release profile. | Large systems benefit from explicit capability/domain crates, feature discipline, clear router/adapters, strict lint baselines, and operationally meaningful module boundaries. | This is a mature payments platform with large-team and product constraints. Its crate count, features, and layering are not a default for small services. Feature matrices can become expensive to maintain. |
| [Kuberwastaken/claurst](https://github.com/Kuberwastaken/claurst) | README, `src-rust/Cargo.toml`, `crates/api/src/provider.rs`, `crates/api/src/registry.rs` | Rust 2021 workspace split into core, API, tools, query, TUI, commands, MCP, bridge, CLI, plugins and ACP crates. `LlmProvider: Send + Sync` is a focused async trait with streaming events; registry stores `Arc<dyn LlmProvider>` and constructs concrete adapters from provider IDs. Release profile uses unwind because the TUI panic hook restores terminal state. | This is a strong case for trait objects: provider implementation is selected dynamically at runtime, and multiple providers share a stable capability contract. Keep auth concerns separate from the provider contract; represent streaming with provider-neutral event types. Runtime behavior such as TUI restoration can determine panic strategy. | It is an actively evolving agent product with many integrations and preview dependencies. The workspace scale and async-trait/dynamic-dispatch design are justified by plugin-like provider selection, not a default for every application. |
| [storytold/filmcraft](https://github.com/storytold/filmcraft) | README, workspace `Cargo.toml`, `crates/project/src/lib.rs`, `crates/engine/src/lib.rs` | Edition 2024 workspace, MSRV declared 1.95 at inspected revision; many domain-oriented crates; project model is serializable data; engine façade exposes stable command IDs/JSON parameters through one `Session::execute` entry point used by UI/CLI/control/MCP; project held behind `Arc` with copy-on-write snapshots; strict Clippy panic/unwrap bans outside tests. | Separate domain model from orchestration and UI; command façade can unify multiple frontends; serializable value-oriented models and snapshot history can simplify undo/redo and background reads; expose a stable application protocol. | The `Arc`/copy-on-write approach is domain-specific and must be benchmarked for the data shape. Do not copy its large crate graph or command bus into ordinary CRUD services. |
| [storytold/pdfcraft](https://github.com/storytold/pdfcraft) | README, workspace `Cargo.toml`, `apps/pdfcraft/src/main.rs` | Edition 2024 workspace, MSRV 1.95 at inspected revision; app and library crates separated; feature facade for shared framework libraries; dedicated CLI and desktop app; source comments identify engine ownership of document edits/history and UI draft/session responsibilities. | Keep application entry points thin; separate reusable engine/domain crates from app shells; document ownership of edit history and draft/session state; centralize dependency revisions for related internal crates. | Manifest-level evidence does not prove every dependency or internal boundary is ideal. Shared Git dependencies pinned by revision create supply-chain and reproducibility obligations. |
| [farion1231/cc-switch](https://github.com/farion1231/cc-switch) | README, root repository page/tree; README identifies Tauri 2 and multi-platform product shape | Cross-platform desktop configuration manager using Tauri 2; Rust backend plus frontend integration; manages multiple agent configuration formats and skills/MCP/prompts. Root `Cargo.toml` not retrieved at attempted location. | Desktop app should isolate OS/config filesystem effects behind adapters; treat each external agent config as a versioned schema/adapter; validate and safely write configuration rather than using ad-hoc string edits. | Need source-level review of `src-tauri` crates before asserting its exact state-management or command structure. |
| [rust-lang/rustlings](https://github.com/rust-lang/rustlings) | README, root `Cargo.toml`, `src/main.rs` | Rust 2024, declared MSRV 1.88 in inspected manifest; focused CLI package; `clap` derive for CLI; serde/TOML for exercise metadata; platform-specific `rustix`; build script; unsafe forbidden; Clippy denies selected risky APIs; panic abort configured for this educational executable. | Use derive-based CLI parsing, typed config deserialization, target-specific dependencies, build-time generation only when it reduces runtime complexity, and strict unsafe policy. | A teaching CLI has different runtime/reliability needs than a long-running service or reusable library. Panic-abort is not a universal application default. |
| [tw93/Pake](https://github.com/tw93/Pake) | README and repository page | Tauri-based cross-platform wrapper for websites; differentiates the open-source CLI from separate desktop distribution; uses system WebView rather than bundling Chromium. Attempted root `Cargo.toml` path returned 404. | Choose platform integration based on actual product constraints; make packaging/deployment boundaries explicit; avoid embedding a large runtime when the host platform provides a suitable one. | Rust manifest and implementation paths need targeted `src-tauri` review before making detailed Rust-code claims. |
| [storytold/photocraft](https://github.com/storytold/photocraft) | README, workspace `Cargo.toml` | Edition 2024 workspace, MSRV 1.95 at inspected revision; domain/engine/UI crates; separate geometry, color, raster, codecs, raw, paint, vector, engine, UI, testkit; internal and shared codec/framework crates pinned to a common Git revision; feature-selective format dependencies. | Multimedia/image workloads benefit from separating format parsing, pixel/domain operations, engine orchestration, UI and platform adapters; feature selection can keep optional codec footprint explicit. | This domain requires specialized data/format boundaries. Do not use its decomposition level for business CRUD applications without measured need. |
| [tauri-apps/tauri](https://github.com/tauri-apps/tauri) | README, workspace `Cargo.toml`, `crates/tauri-runtime/src/lib.rs` manifest/workspace evidence | Edition 2024 workspace, MSRV 1.92 at inspected revision; separate public facade, runtime abstraction, runtime implementation, macros, utils, build/codegen, CLI, bundler, plugins, tests and benches; runtime trait boundary enables alternate runtime implementations. | A framework can justify a multi-crate workspace when public API, runtime abstraction, code generation, platform support and tooling are genuinely independent responsibilities. | Framework architecture is not an application template. Runtime abstractions have high compatibility and maintenance costs. |
| [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) | README, root `Cargo.toml`, root tree | Edition 2021, declared MSRV 1.75 at inspected manifest; single root package with `rlib`/`staticlib`/`cdylib`, binaries, local support libraries, extensive target-specific dependencies and feature gates; async networking alongside platform-specific native APIs and FFI. | Cross-platform systems apps need explicit target cfg boundaries, feature-gated platform capabilities, clear FFI/unsafe containment, and separation of reusable libraries from process entry points. | Large platform matrices and legacy/native integration make it unsuitable as a simple baseline; inspect current branches and target build matrix before borrowing patterns. |
| [morluto/rea](https://github.com/morluto/rea) | README, root tree, `.agents/skills/*/SKILL.md` and reference-file paths visible in tree | The README describes an agent-facing reverse-engineering tool; the repo contains `.agents/skills/` with focused skills, per-skill `agents/openai.yaml`, references, plus MCP/CLI tool contracts and evidence-oriented workflows. It is not a Rust-only application; root Cargo manifest returned 404. | Useful agent skill-suite example: narrow skills, supporting references, explicit tool contracts, evidence provenance, limits/uncertainty, and workflows that ask agents to show observations rather than assert guesses. | Do not treat this repository as evidence of Rust architecture. Its skill structure is a workflow/design reference, not a Rust implementation template. |

## Cross-project synthesis

### 1. Architecture follows product and state shape

The repositories span an educational algorithm library, payment platform, terminal coding agent, media editors, desktop wrappers, remote desktop system, Rust learning CLI, framework, and agent tooling. Their architectures appropriately differ. A universal `Domain/Application/Infrastructure/Presentation` directory tree would erase those differences.

### 2. Rust workspaces are a boundary tool, not a badge

TheAlgorithms and Rustlings show focused single-package approaches. Hyperswitch, FilmCraft, PdfCraft, PhotoCraft, and Tauri use workspaces because they have multiple independently meaningful crates, shared dependencies/configuration, feature surfaces, platform boundaries, or public APIs. Start with modules; split when a crate boundary has an explicit benefit.

### 3. Types and protocols are architectural assets

The observed codebases expose typed domain structures, feature-gated capabilities, stable command/event contracts, and explicit adapter boundaries. In Rust, a well-designed enum/newtype/trait boundary can prevent invalid state and reduce runtime defensive code. Use JSON at external protocols when needed, but deserialize into validated internal types before applying domain rules.

### 4. A single application façade can be more useful than a class hierarchy

FilmCraft's engine comments describe one command execution entry point reused by GUI, CLI, control channel, and MCP. This is a strong pattern when multiple frontends must share behavior. It does not mean every application needs a command bus; direct function calls are simpler when there is one caller and no stable protocol requirement.

### 5. Strict lints and unsafe boundaries should be intentional

Hyperswitch's workspace forbids unsafe and warns on panic-prone patterns; FilmCraft denies unwrap/expect/panic-related Clippy lints outside tests; Rustlings forbids unsafe and denies selected risky APIs. These examples support explicit lint policy, but not blindly enabling every Clippy restriction lint. Set policy according to library/application risk and document justified exceptions.

### 6. Feature flags and target cfg are part of architecture

The inspected workspaces use features for optional connectors, codecs, runtimes, or platform support. Feature flags create a combinatorial test matrix. Use them for real compile-time product choices, avoid feature flags as a substitute for runtime configuration, and test supported combinations. Put platform-specific dependencies under Cargo target sections and isolate OS-specific code behind narrow modules/adapters.

### 7. Separate data model, engine, UI and platform concerns when complexity demands it

The media editors and Tauri show that domain models, engines, UI adapters, file formats, codecs, and platform integrations can have distinct lifecycles and dependency constraints. For a normal backend, the equivalent may be only a handful of modules inside one crate.

### 8. Agent-facing software needs contracts and evidence

Claurst, CC Switch, and REA are useful for tool/config integration lessons. External tools, model providers, agent config files, and MCP calls are untrusted boundaries. Validate inputs, model operations and outcomes with enums/structs, enforce permissions, bound resource usage, and record evidence/limitations. REA is especially relevant as a design reference for evidence-backed agent workflows and progressive-disclosure skills.

## Revised default architecture guidance

For a new Rust backend or CLI, begin with one crate and a shape such as:

```text
src/
  main.rs                 # composition root / process startup
  lib.rs                  # optional library surface
  domain/                 # invariants, newtypes, enums, pure domain operations
  application/            # use cases, commands, ports only where justified
  adapters/
    http/                 # transport DTOs, handlers, mapping
    persistence/          # SQL queries and DB mapping
    external/             # network/filesystem/platform integrations
```

This is a starting point, not a mandated clean-architecture template. A library, CLI, GUI, media engine, embedded system, or algorithm catalog should use a structure that fits its domain. Avoid empty folders and pass-through layers. Keep `main.rs` as the composition root; inject concrete dependencies explicitly.

## Review checklist for agents

- [ ] Read the actual workspace manifest, crate manifests, `rust-toolchain.toml`, features and MSRV before editing.
- [ ] Trace ownership and mutation for each shared state object.
- [ ] Identify whether each trait is a real contract, test seam, or unnecessary indirection.
- [ ] Prefer enum/newtype modeling over magic strings and boolean flags.
- [ ] Check for unnecessary `Arc<Mutex<_>>`, clones, `Box<dyn Trait>`, and async boundaries.
- [ ] Keep transport/database DTOs separate from domain types when semantics differ.
- [ ] Add crates only for explicit dependency/API/build/platform/team boundaries.
- [ ] Audit feature combinations and target-specific dependencies.
- [ ] Document and contain unsafe/FFI code.
- [ ] Test domain invariants, adapter behavior, and integration contracts independently.
- [ ] Distinguish repository observations from recommendations and from assumptions.
