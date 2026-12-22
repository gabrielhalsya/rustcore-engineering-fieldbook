#!/usr/bin/env python3
"""Offline validation for the Rust Engineering Fieldbook repository."""

from __future__ import annotations

import re
import sys
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
REQUIRED_FILES = (
    "README.md", "SKILL.md", "LICENSE", "CONTRIBUTING.md", "SECURITY.md",
    "CHANGELOG.md", ".gitignore", "docs/PORTABILITY.md", "docs/INSTALLATION.md",
    "docs/DESIGN.md", "docs/DEVELOPMENT.md", "references/research-sources.md",
)
EXPECTED_SKILLS = {
    "rust-fundamentals", "engineering-principles", "architecture-and-design",
    "data-access", "backend-and-api", "async-and-concurrency",
    "security-and-reliability", "testing-and-quality", "application-development",
    "rustcore-project-engineering",
}
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
HEADING_RE = re.compile(r"^#{1,6}\s+(.+?)\s*#*\s*$", re.MULTILINE)
FRONT_RE = re.compile(r"\A---\s*\n(.*?)\n---\s*(?:\n|$)", re.DOTALL)

errors: list[str] = []
checks = 0


def check(condition: bool, message: str) -> None:
    global checks
    checks += 1
    if not condition:
        errors.append(message)


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as exc:
        errors.append(f"Cannot read {path.relative_to(ROOT)}: {exc}")
        return ""


def heading_slug(text: str) -> str:
    text = re.sub(r"`([^`]*)`", r"\1", text.lower())
    text = re.sub(r"[^\w\- ]", "", text)
    return re.sub(r"\s+", "-", text.strip())


def validate_frontmatter(path: Path, expected_name: str | None = None) -> tuple[str, str]:
    content = read_text(path)
    match = FRONT_RE.match(content)
    check(match is not None, f"{path.relative_to(ROOT)}: missing YAML frontmatter")
    if not match:
        return "", ""
    fields: dict[str, str] = {}
    for line in match.group(1).splitlines():
        parsed = re.match(r"^([a-zA-Z][a-zA-Z0-9_-]*):\s*(.*?)\s*$", line)
        if parsed:
            fields[parsed.group(1)] = parsed.group(2).strip().strip("\"'")
    name, description = fields.get("name", ""), fields.get("description", "")
    check(bool(name), f"{path.relative_to(ROOT)}: missing name metadata")
    check(bool(description), f"{path.relative_to(ROOT)}: missing description metadata")
    check(1 <= len(description) <= 1024, f"{path.relative_to(ROOT)}: description must be 1..1024 characters")
    check(bool(re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name)), f"{path.relative_to(ROOT)}: invalid skill name {name!r}")
    if expected_name is not None:
        check(name == expected_name, f"{path.relative_to(ROOT)}: name {name!r} must match directory {expected_name!r}")
    return name, description


def validate_markdown_links(path: Path) -> None:
    text = read_text(path)
    headings = {heading_slug(h) for h in HEADING_RE.findall(text)}
    for match in LINK_RE.finditer(text):
        raw = match.group(1).strip().split()[0] if match.group(1).strip() else ""
        if not raw:
            continue
        if raw.startswith("<") and raw.endswith(">"):
            raw = raw[1:-1]
        parsed = urlparse(raw)
        if parsed.scheme or raw.startswith("//"):
            continue
        target_text, _, fragment = raw.partition("#")
        target_text = target_text.split("?")[0]
        target = (path.parent / target_text).resolve() if target_text else path.resolve()
        try:
            target.relative_to(ROOT.resolve())
        except ValueError:
            check(False, f"{path.relative_to(ROOT)}: relative link escapes repository: {raw}")
            continue
        check(target.exists(), f"{path.relative_to(ROOT)}: broken relative link {raw}")
        if target.exists() and fragment and target.is_file() and target.suffix.lower() in {".md", ".markdown"}:
            dest = read_text(target)
            dest_headings = {heading_slug(h) for h in HEADING_RE.findall(dest)}
            check(fragment in dest_headings, f"{path.relative_to(ROOT)}: missing heading #{fragment} in {target.relative_to(ROOT)}")


def main() -> int:
    for rel in REQUIRED_FILES:
        check((ROOT / rel).is_file(), f"missing required file: {rel}")

    root_name, root_desc = validate_frontmatter(ROOT / "SKILL.md")
    check(root_name == "rustcore-engineering-fieldbook", "root SKILL.md must use rustcore-engineering-fieldbook identifier")

    skill_dirs = {p.name for p in (ROOT / "skills").iterdir() if p.is_dir()} if (ROOT / "skills").is_dir() else set()
    check(skill_dirs == EXPECTED_SKILLS, f"skill directories differ; missing={sorted(EXPECTED_SKILLS-skill_dirs)}, extra={sorted(skill_dirs-EXPECTED_SKILLS)}")

    identifiers: dict[str, Path] = {}
    if root_name:
        identifiers[root_name] = ROOT / "SKILL.md"
    for skill in sorted(skill_dirs):
        skill_file = ROOT / "skills" / skill / "SKILL.md"
        check(skill_file.is_file(), f"missing skill file: skills/{skill}/SKILL.md")
        if not skill_file.is_file():
            continue
        name, _ = validate_frontmatter(skill_file, skill)
        if name in identifiers:
            check(False, f"duplicate skill identifier {name!r}: {identifiers[name]} and {skill_file}")
        else:
            identifiers[name] = skill_file
        ref_dir = ROOT / "skills" / skill / "references"
        check(ref_dir.is_dir() and any(ref_dir.glob("*.md")), f"skills/{skill}: missing local reference Markdown file")

    all_markdown = sorted(ROOT.rglob("*.md"))
    for path in all_markdown:
        validate_markdown_links(path)

    check("not a Rust compiler" in read_text(ROOT / "README.md"), "README must state this is not a compiler/runtime/framework/generator")
    check("not executed" in read_text(ROOT / "references/code-examples/domain-crud/README.md"), "CRUD fixture must disclose unexecuted tests")
    check((ROOT / "scripts/validate_skills.py").is_file(), "validator script missing")

    if errors:
        print(f"FAILED: {len(errors)} issue(s) across {checks} checks")
        for error in errors:
            print(f" - {error}")
        return 1
    print(f"PASS: {checks} checks; {len(all_markdown)} Markdown files; {len(skill_dirs)} skills; all local links resolve.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
