# Agent platform compatibility

**Verification snapshot:** 2026-12-22. The Agent Skills specification defines a portable skill folder format, not a guarantee that every host discovers, executes, or exposes every skill feature. Paths below are project or personal locations described by the linked official documentation. Confirm the latest host version and local policy before relying on discovery.

| Platform | Native skill support | Expected installation | Limitations |
|---|---|---|---|
| OpenAI Codex | Yes; Agent Skills format | Project `.agents/skills/`; personal `~/.agents/skills/`. The built-in Codex integration in VS Code also discovers workspace `.github/skills/`. | Host must support local skills and the required filesystem/context access. API-hosted integrations have their own tool/package mechanism; do not assume they scan an arbitrary repo. |
| Claude Code | Yes; Agent Skills | Project `.claude/skills/`; personal `~/.claude/skills/` | Claude web/API products have distinct packaging, administration, and sandbox behavior. Local Claude Code paths do not imply automatic availability in every Claude product. |
| GitHub Copilot | Yes; agent skills in supported Copilot experiences | Repository `.github/skills/`; Copilot also documents `.agents/skills/` and `.claude/skills/` compatibility. Personal `~/.copilot/skills/` or `~/.agents/skills/` where supported. | Availability depends on product surface, agent mode, organization settings, and rollout. Legacy prompt/instruction files are separate mechanisms. |
| VS Code agent mode | Yes; Agent Skills reference integration | Copilot project `.github/skills/`, Claude project `.claude/skills/`, Codex project `.agents/skills/`; user locations vary by agent (`~/.copilot/skills/`, `~/.claude/skills/`, `~/.agents/skills/`). | VS Code routes discovery to the selected agent provider; user-level paths and capabilities are not identical. Check the provider's docs. |
| OpenCode | Yes; Agent Skills-compatible discovery | Project `.opencode/skills/`, `.agents/skills/`, or `.claude/skills/`; global `~/.config/opencode/skills/`, `~/.agents/skills/`, or `~/.claude/skills/`. | Multiple matching folders can create duplicate-name/precedence ambiguity. OpenCode documentation is the authority for its precedence. |
| Gemini CLI | Yes; Agent Skills | Workspace `.gemini/skills/` or `.agents/skills/`; user `~/.gemini/skills/` or `~/.agents/skills/`. | Feature availability depends on the installed CLI version/configuration. Reload/list skills using the CLI's documented commands. |
| Cursor | Yes; Agent Skills in editor and CLI | Project `.cursor/skills/`. Personal skill location should be confirmed in the installed version's official documentation/settings before use. | Do not assume Cursor automatically scans `.agents/skills/`. Its documented project path differs. The project path is verified; this edition does not assert a universal personal path. |
| Other LLMs / agents | Not assumed | Manual-load root `SKILL.md`, relevant `skills/<name>/SKILL.md`, and referenced Markdown files; or adapt into host's documented format. | No guaranteed frontmatter parsing, filesystem access, progressive disclosure, or tool execution. Include the content explicitly in context when necessary. |

## Canonical format

Each focused skill is a directory containing `SKILL.md`, with YAML frontmatter fields `name` and `description`. The name matches its directory and uses lowercase letters, digits, and single hyphens. Detailed references are local Markdown files linked with relative paths. This repository keeps the root router concise and divides guidance by task.

## Manual integration

1. Place the repository in a location accessible to the agent host.
2. Add the root `SKILL.md` to the agent's context/instructions.
3. For the current task, add only the relevant focused `SKILL.md` and any cited reference(s).
4. Tell the agent to follow the workflow and report commands it actually ran.
5. Do not claim automatic discovery; manual loading is an operator-managed context-injection method.

Do not copy this repository into every platform's directory unless the target platform documents that directory. Avoid redundant duplicate folders where one documented discovery path is sufficient. VS Code's Agent Skills reference also marks its legacy Local harness as deprecated with removal planned for February 2027; use the current Copilot/Claude/Codex harness paths instead of building new workflows around Local.
