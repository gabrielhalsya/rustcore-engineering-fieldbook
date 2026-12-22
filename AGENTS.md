# Repository instructions for AI coding agents

For Rust engineering tasks in this repository:

1. Read [`SKILL.md`](SKILL.md) as the router.
2. For new projects or substantial architecture work, read [`skills/rustcore-project-engineering/SKILL.md`](skills/rustcore-project-engineering/SKILL.md) first.
3. Read only the focused skills and reference files relevant to the task.
4. Inspect the actual project before proposing changes. Do not invent requirements, schemas, deployment constraints, authorization rules, or performance budgets.
5. Keep unknowns explicit. Ask one consequential question at a time when a decision cannot be made safely from available evidence.
6. Prefer idiomatic safe Rust, explicit ownership, domain types, narrow interfaces, bounded resources, and minimal justified dependencies.
7. Do not promise unhackable binaries, zero memory/CPU use, zero crashes, or zero data loss. Explain trust boundaries and residual risks.
8. Run `python3 scripts/validate_skills.py` after changing skill files or internal documentation links.
9. Run project-appropriate Rust formatting, linting, builds, tests, and security checks when a Rust toolchain and dependencies are available. Report exactly what ran and what could not be run.
10. Update relevant documentation and `CHANGELOG.md` for user-visible repository changes.
