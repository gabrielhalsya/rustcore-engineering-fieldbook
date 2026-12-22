# Typed domain CRUD fixture

**Assumptions:** Rust edition 2024, minimum Rust 1.85 (edition floor), standard library only. This fixture intentionally implements an in-memory adapter so its types, use-case boundary, and tests do not depend on a database or async runtime.

## Run

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Design

`WorkItemId` is a newtype; invalid zero IDs are rejected at construction. `WorkItem` protects its fields and validates title updates. `GetListQuery` makes filters, sort mode, and pagination explicit and rejects empty filters or unreasonable page sizes. `ProcessCommand` is a closed enum with distinct `Insert`, `Edit`, and `Delete` payloads—there are no magic operation strings or characters. The service is generic over a real repository port; the included in-memory implementation provides a deterministic test adapter. `get_record` distinguishes a missing record (`Ok(None)`) from an error.

The implementation is intentionally a small teaching fixture, not a persistence adapter: it has no concurrent access, transaction semantics, durable IDs, database constraints, logging, or production pagination token. In a small application, direct SQL calls may be simpler than adopting this trait shape. For a DB-backed service, map database rows to domain types at an appropriate boundary and translate unique/not-found/timeout failures explicitly.

## Test coverage

Tests cover insert/get/edit/delete, duplicate IDs, missing edits, filtering, deterministic sorting, pagination, and invalid page size. They are included but were **not executed** when this archive was created because the build environment did not have `rustc` or `cargo` installed.
