# Rust language engineering reference notes

## Borrowing shape

Borrow inputs when the caller retains ownership and the operation does not need to store them:

```rust
fn contains_case_insensitive(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}
```

This example allocates lowercase strings; it is readable for non-hot paths. For large/high-throughput text processing, choose a Unicode/case-folding strategy and benchmark rather than assuming bytewise lowercase is free or semantically sufficient.

## Choose static or dynamic dispatch

```rust
trait Clock { fn now_ms(&self) -> u64; }
fn report<C: Clock>(clock: &C) -> u64 { clock.now_ms() } // generic/static dispatch
fn report_dyn(clock: &dyn Clock) -> u64 { clock.now_ms() } // runtime dispatch
```

Use generics when concrete types are known and monomorphization is acceptable. Use `dyn Trait` for a heterogeneous collection or runtime-selected implementation. Trait objects require object-safe traits and generally add indirection/dynamic dispatch.

## Error boundary

```rust
fn parse_port(raw: &str) -> Result<u16, std::num::ParseIntError> {
    raw.parse::<u16>()
}
```

Let parsing failure remain explicit. An application can attach context and map it to a CLI/API error; do not turn invalid external input into a panic. Preserve the original error when callers need to inspect its source.

For a deeper worked example, see the repository's [domain CRUD fixture](../../../references/code-examples/domain-crud/README.md).
