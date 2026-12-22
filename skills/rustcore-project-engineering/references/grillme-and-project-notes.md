# GrillMe and native project notes

Use this reference before architecture or scaffolding. Ask one question at a time. Do not ask the entire list unless the user requests a structured workshop.

## Question priority

1. What must the software do for its users? What is explicitly not required?
2. Is it a library, CLI, server, desktop app, mobile app, embedded target, WASM module, or something else?
3. Who controls the machine where it runs? Is the binary distributed to potentially hostile users?
4. Which data is sensitive, authoritative, persistent, or irreplaceable?
5. What happens if the process crashes during a write or operation?
6. What are the maximum input size, concurrency, dataset size, and expected burst rate?
7. What memory, CPU, latency, startup, and binary-size limits actually matter?
8. Which operating systems, architectures, databases, protocols, and external services are mandatory?
9. Is there an existing Rust version, edition, MSRV, deployment toolchain, or dependency policy?
10. How are releases signed, distributed, updated, rolled back, and supported?

Ask the question that blocks the next design decision. If the user does not know a number, propose a measurement plan instead of inventing a budget.

## Project context template

Create `docs/PROJECT_CONTEXT.md` for non-trivial work and fill only known facts:

```markdown
# Project Context

## Purpose
- Problem:
- Users:
- Required workflows:
- Non-goals:

## Requirements
- Functional:
- Non-functional:
- Compatibility:

## Facts and assumptions
| Item | Confirmed / assumed / unknown | Evidence or decision | Follow-up |
|---|---|---|---|

## Runtime and targets
- Application category:
- OS / architecture / deployment:
- Rust edition / MSRV / toolchain:
- Distribution / update model:

## Data and durability
- Data classification:
- Source of truth:
- Persistence:
- Atomicity / durability expectations:
- Backup / restore / migration:

## Threat model
- Assets:
- Trust boundaries:
- Attacker capabilities:
- Security objectives:
- Explicit residual risks:

## Resource budgets
- Peak memory:
- CPU / throughput:
- p95 / p99 latency:
- Input / payload / dataset limits:
- Concurrency / queue limits:
- Overload behavior:
- Measurement method:

## Architecture decisions
- State ownership:
- Mutation model:
- Sync / async:
- Module / crate boundaries:
- External-effect boundaries:
- Error and panic policy:

## Dependencies and operations
- Direct dependencies and reasons:
- Build-time dependencies:
- CI / signing:
- Logs / metrics:
- Release / rollback:

## Verification
- Tests:
- Fuzz / property / model tests:
- Security checks:
- Benchmarks:
- Commands actually run:
```

## Decision record template

For consequential choices, use a short ADR:

- Context and evidence.
- Decision.
- Alternatives considered.
- Trade-offs and failure modes.
- Validation method.
- Revisit trigger.

Do not create an ADR for every variable or module. Use it for choices with meaningful cost, security, compatibility, or migration impact.

## Unknowns policy

- `UNKNOWN`: evidence is missing; ask or investigate.
- `ASSUMPTION`: temporary default; document why and how to validate.
- `CONFIRMED`: supported by user decision, repository evidence, or authoritative source.
- `REJECTED`: considered and excluded, with reason.

Never silently promote an assumption to a fact. Do not infer authorization or data semantics from field names alone.
