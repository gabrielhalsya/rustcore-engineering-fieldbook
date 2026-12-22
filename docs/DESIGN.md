# Design and attribution policy

## Progressive disclosure

The root `SKILL.md` is a short router. Each skill's `SKILL.md` defines when the topic applies and points to deeper references. Detailed examples and decision records live in `references/`. Agents should load only the files relevant to the current task.

## Source categories

This edition separates three kinds of content:

1. **User-supplied source inspection:** the five URLs listed in the request were opened and reviewed for their purpose and available material. They are community/reference feeds, not a supplied personal engineering playbook.
2. **Verified modern practice:** language semantics, tools, frameworks, and platform conventions are supported by official documentation or crate documentation listed in `references/research-sources.md`.
3. **Public repository case studies:** twelve supplied GitHub URLs were inspected through their public repository pages, root/workspace manifests or trees where available, and representative source files where retrieved. Observations and limits are recorded in `references/architecture-examples/project-case-studies.md`. This is a bounded architecture review, not an exhaustive audit of every source file or commit.
4. **Fieldbook recommendations:** design decisions such as typed CRUD commands, minimal abstraction, and explicit boundary ownership are recommendations synthesized for practical use; they are not presented as quotations from the supplied sites.

No C# playbook, user-authored standards document, codebase, or attachment was supplied. Therefore this release cannot claim to have extracted or preserved that personal knowledge. It establishes a coherent baseline that can be reconciled against such material when it becomes available.

## Design choices

- Agent Skills-compatible folder layout with `SKILL.md` frontmatter and relative references.
- No provider-specific runtime, package, or paid API.
- No GitHub Actions or deployment automation.
- MIT license selected for this initial repository; contributors should retain notices.
- Examples have explicit assumptions. The std-only CRUD fixture is designed to be directly testable; the HTTP and SQL fragments illustrate integration seams and require project-specific production configuration.
- Architecture is not a mandatory Clean Architecture directory template. Modules are the default; crates, ports, trait objects, shared locks, and async are justified by concrete boundaries and requirements.
- Database support is documented per driver/version rather than implying feature parity across SQLx, Diesel, SeaORM, and Tiberius.
- Platform paths are host-specific and date-stamped in the portability matrix; a standard skill format does not guarantee universal native discovery.
