# Development and local validation

## Requirements

- Python 3.10+ for `scripts/validate_skills.py` (standard library only).
- Rust toolchain for compiling the Rust fixtures. Use the edition and MSRV stated in each fixture. Dependency versions should be checked against the package's current documentation before updating a project.

## Repository validation

```sh
python3 scripts/validate_skills.py
```

The validator is offline and checks repository structure, metadata, link targets, and key files. It does not parse arbitrary Markdown fully, verify external URLs, inspect semantic correctness, or compile Rust.

## Rust fixture validation

Run each fixture in its own directory:

```sh
cd references/code-examples/domain-crud
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The CRUD fixture has no external dependencies. For the Axum fixture, network access is required to resolve crates unless they are already cached:

```sh
cd references/code-examples/axum-http-api
cargo fmt --check
cargo check
cargo test
```

The SQLx reference is a source fragment rather than a standalone crate; integrate it into a project with a compatible SQLx release, Postgres feature, database configuration, migrations, and tests.

## Execution report for this archive

The build container had Python 3.13.5. Neither `rustc` nor `cargo` was installed (`command -v` returned no path), so Rust examples could not be compiled, formatted, linted, or tested here. Do not interpret the source fixture's included tests as executed validation. Python repository validation and ZIP integrity are performed separately and their exact results are reported with the deliverable.
