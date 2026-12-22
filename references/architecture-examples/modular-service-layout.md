# Example modular service layout

A simple service can start as one crate and use modules for boundaries:

```text
src/
  main.rs                 # composition root, config, runtime, listener
  lib.rs                  # public library surface (optional)
  domain/
    mod.rs                # entities, value types, domain errors
  application/
    mod.rs                # use cases and ports owned by policy
  infrastructure/
    mod.rs                # SQL driver, external clients, adapters
  transport/
    mod.rs                # HTTP DTOs, handlers, error mapping
```

Conceptual dependency direction:

```text
transport ───────┐
infrastructure ──┼──> application ───> domain
composition root ┘
```

Adapters depend on application/domain contracts; domain does not import the web framework or database client. The composition root creates concrete adapters and supplies them to use cases. This is a direction guideline, not a requirement to create one trait for every data call.

Split a module into a workspace crate only when an independent public API, reuse, compilation/features, security boundary, or team ownership makes the cost worthwhile. Extra crates increase versioning and dependency complexity. See Cargo workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html .
