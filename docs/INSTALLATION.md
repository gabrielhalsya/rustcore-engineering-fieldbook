# Installation and usage

The canonical repository stays provider-neutral. Install all focused skill directories or a selected subset into a path recognized by the target agent. Keep a copy of the repository elsewhere for updates and source history. The root `SKILL.md` is the suite router, not a directly discoverable skill folder when placed alone in a host skill directory; add it to the host's documented project-instructions file or load it manually.

## Install the whole suite

From the repository root, copy `SKILL.md` and the `skills/` directory into the host's documented project or personal skill directory. The platform-specific table in [`PORTABILITY.md`](PORTABILITY.md) lists verified conventions as of 2026-12-22. Do not assume all hosts use the same path.

For example, for a project using Codex's documented project convention:

```sh
mkdir -p .agents/skills
cp -R /path/to/rustcore-engineering-fieldbook/skills/* .agents/skills/
```

Add the root router's instructions to the host's documented repository-instructions file (for Codex, preserve any existing `AGENTS.md`) or manually load `SKILL.md`. For Copilot's repository convention, copy individual skill folders under `.github/skills/`. For Claude Code, use `.claude/skills/`; for Cursor, use `.cursor/skills/`. Consult the portability matrix and official host documentation before executing any copy command. Do not place the root router in the native skill directory as a loose `SKILL.md` file; the standard expects a skill directory containing `SKILL.md`.

## Install an individual skill

Copy only the selected directory, preserving its complete `SKILL.md` and any local `references/` directory:

```sh
cp -R skills/data-access /path/to/agent/skills/data-access
```

Replace `/path/to/agent/skills` with the documented directory for the target host. A skill without its referenced files may be incomplete.

## Manual loading

For an agent without native skill discovery, include the root `SKILL.md`, the task-specific skill file(s), and the relevant linked reference files in context. Start with one skill; add more only when the task crosses boundaries. Keep these files available in the working tree if the agent can read files. If the agent cannot inspect local files, paste or attach the selected Markdown content directly.

## Repository-level vs global

Project-level installation makes the instructions versioned with the codebase and visible to collaborators. Personal/global installation supplies preferences across projects but is not automatically shared or reproducible. Prefer repository-level instructions for team-specific policies; use global skills for general engineering guidance. Do not mix sensitive organization policy into a public skill repository.

## Updating

Fetch or download the desired repository revision, review `CHANGELOG.md`, compare skill files, run the offline validator, and re-copy updated folders. Avoid overwriting local customizations without reviewing diffs. Pin a tag or commit in team documentation if consistent behavior matters.

## Validate

```sh
python3 scripts/validate_skills.py
```

This verifies the repository's local structure and relative links. It does not test whether a given agent actually discovers or obeys the skills; test that inside the target host after installation.
