# Contributing

Contributions should improve correctness, clarity, portability, or practical engineering value.

## Before proposing a change

- Read the affected skill and referenced decision guide.
- Check the official language, crate, or agent-platform documentation.
- Preserve distinctions between established behavior, a situational recommendation, and an open question.
- State edition, MSRV, dependency versions, target platform, and assumptions when material.

## Documentation and examples

Use idiomatic Rust and complete examples. Do not label an example production-ready unless it handles relevant validation, errors, resource lifecycle, and security boundaries. Never use placeholders or omitted code for essential behavior. Add tests where practical and provide exact commands. If you cannot execute them, say so.

External claims need a source-register entry with title, URL, access date, and supported claim. Prefer official primary sources. Forum discussions and newsletters may provide context but should not be the sole basis for language or API claims.

## Skill format

Each skill lives in `skills/<skill-name>/SKILL.md`. The YAML `name` must match the directory and use lowercase letters, numbers, and single hyphens. Keep descriptions concise and task-oriented. Put detailed material in local `references/` files and link them relatively. Avoid duplicating large content between skills.

## Validation

Run `python3 scripts/validate_skills.py`. For Rust fixtures, run the commands documented beside the fixture with the declared toolchain. Update `CHANGELOG.md` for user-visible changes. Do not add CI, external services, or paid dependencies without a clearly justified proposal.

## Pull requests

Describe the engineering problem, chosen approach, alternatives and trade-offs, changed files, validation commands and results, and known limitations. Do not include personal secrets, credentials, customer data, or private contact information.
