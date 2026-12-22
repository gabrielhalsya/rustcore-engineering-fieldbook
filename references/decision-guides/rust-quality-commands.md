# Rust local quality command matrix

| Command | What it provides | What it does not prove |
|---|---|---|
| `cargo fmt --check` | Reports formatting differences under rustfmt configuration | Correctness, lint quality, docs, or behavior |
| `cargo clippy --all-targets -- -D warnings` | Runs Clippy lints for selected targets; fails on warnings passed through | Complete bug detection, security, performance, or that every lint applies to this project |
| `cargo check` | Type-checks/compiles crate metadata and dependencies for selected target/features without normal codegen artifacts | Link success, runtime behavior, tests, all feature/target combinations |
| `cargo test` | Builds and runs discovered unit/integration/doc tests for selected package/target/features | Uncovered behavior, production database compatibility, concurrency correctness, or security |
| `cargo test --all-features --workspace` | Expands coverage across workspace and enabled feature combinations when applicable | Every possible feature combination (mutually exclusive feature sets may need separate runs) |
| `cargo build --release` | Builds optimized artifacts for selected target/features | Deployment correctness, reproducibility, or performance under real workload |
| `cargo tree -e features` | Shows resolved dependency graph/features | That dependency graph is safe or licenses are acceptable |
| `cargo audit` | Compares lockfile dependencies to RustSec advisory data | Unknown vulnerabilities, malicious packages without advisories, or code-level security |
| `cargo deny check` | Enforces configured advisory/license/source/duplicate policies | General correctness or actual license interpretation in every jurisdiction |
| `cargo doc --no-deps` | Builds API documentation for the selected crate | Documentation accuracy or complete example validity unless doc tests run |
| `cargo bench` / Criterion | Measures specified benchmark workload | Representative production performance absent a representative setup |

Use project-specific target triples, features, toolchain, and lockfile. Run CI-equivalent local commands where available. Record versions and exact commands. Add Miri, sanitizers, fuzzing, coverage, cross-compilation, and dependency policies when risk justifies their maintenance cost. No single command is a production-readiness certificate.
