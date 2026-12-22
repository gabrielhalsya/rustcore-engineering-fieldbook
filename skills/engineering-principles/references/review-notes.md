# Engineering judgment reference notes

## SOLID translated to Rust

| Principle | Rust application | Do not do this automatically |
|---|---|---|
| Single responsibility | Cohesive modules, types and use cases | One module/type per trivial function |
| Open/closed | Enum for closed variants; trait for real extension seam | Trait object for every dependency |
| Liskov | Document behavioral contracts, error and cancellation semantics | Permit implementations to silently weaken guarantees |
| Interface segregation | Focused traits for roles clients actually need | Fragment one cohesive contract into tiny pass-through traits |
| Dependency inversion | Stable policy owns a port; adapters implement it | Introduce a container/framework for one concrete dependency |

## Abstraction test

Before adding a trait or generic wrapper, write down: (1) the independent implementations or change boundary, (2) which direction dependencies should flow, (3) what the abstraction lets tests or consumers do, and (4) the cost in indirection and maintenance. If no concrete benefit exists today, prefer direct code and refactor when a second use case appears.

## Good vs overbuilt

Good: a small domain enum expresses a finite operation mode. Overbuilt: a configurable command framework, factory registry, and generic handler hierarchy for three fixed CRUD operations. Start with the enum and explicit `match`; evolve only when the domain grows.

See [anti-patterns](../../../references/anti-patterns/rust-anti-patterns.md) and [modular architecture](../../../references/architecture-examples/modular-service-layout.md).
