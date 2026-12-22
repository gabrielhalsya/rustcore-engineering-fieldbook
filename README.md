# Rustcore Engineering Fieldbook

**A Rust-native engineering playbook and model-neutral AI-agent skill suite** for architecture, secure coding, memory and CPU reliability, performance, testing, and project setup.

Rustcore helps developers and AI coding agents make deliberate engineering decisions before writing Rust: understand the project, identify constraints, record assumptions, choose native Rust patterns, establish resource budgets, and verify the result.

> **Scope:** This repository is an engineering knowledge base, documentation set, and collection of Agent Skills. It is not a Rust compiler, runtime, framework, or code generator; it is not a security certification or promise of unhackable binaries, zero resource use, zero crashes, or zero data loss.

## Start here

| Your task | Start with |
|---|---|
| Start a new Rust project | [`skills/rustcore-project-engineering/SKILL.md`](skills/rustcore-project-engineering/SKILL.md) |
| Ask an agent to inspect an existing Rust project | [`SKILL.md`](SKILL.md), then the relevant focused skill |
| Learn Rust ownership, types, traits, lifetimes, and errors | [`skills/rust-fundamentals/SKILL.md`](skills/rust-fundamentals/SKILL.md) |
| Design Rust-native modules and boundaries | [`skills/architecture-and-design/SKILL.md`](skills/architecture-and-design/SKILL.md) |
| Review security, memory, CPU, and runtime risks | [`skills/security-and-reliability/SKILL.md`](skills/security-and-reliability/SKILL.md) |
| Harden a shipped binary against tampering and reverse-engineering-derived abuse | [`rust-binary-reversing-hardening.md`](references/decision-guides/rust-binary-reversing-hardening.md) |

**Recommended first instruction to an AI agent:**

```text
Read SKILL.md and skills/rustcore-project-engineering/SKILL.md first.
Inspect the repository and existing project notes before proposing changes.
Ask one consequential question at a time. Do not invent requirements.
Create an assumption ledger, constraints summary, threat model, and resource
budgets before selecting architecture. Prefer the smallest idiomatic Rust design.
Do not implement until the requirements and decision-critical unknowns are clear.
Verify every material claim and report checks that were not run.
```

## What is included

- **Root skill router:** [`SKILL.md`](SKILL.md) directs an agent to the smallest relevant set of skills and references.
- **Rustcore Project Engineering:** a model-neutral project workflow with discovery, GrillMe questioning, project notes, assumption tracking, architecture selection, resource budgets, security boundaries, and verification gates.
- **Nine focused engineering skills:** Rust fundamentals, engineering principles, architecture, data access, backend/API, async/concurrency, security/reliability, testing/quality, and application development.
- **Rust-native architecture guidance:** ownership-first design, newtypes, enum state machines, typestate, RAII, traits at real boundaries, static/dynamic dispatch choices, functional core/imperative shell, and meaningful crate boundaries.
- **Resource and reliability guidance:** memory/CPU budgets, bounded concurrency, backpressure, cancellation, shutdown, allocation behavior, panic/OOM boundaries, and production measurement.
- **Security guidance:** threat modeling, dependency/build trust, secrets, unsafe boundaries, client/server authority, reverse engineering, release integrity, and update verification.
- **Decision guides and examples:** backend/framework choices, persistence, async boundaries, quality commands, domain CRUD, Axum, Tokio worker, and SQLx references.
- **Research register and project case studies:** sources, scope notes, repository observations, and evidence boundaries.
- **Offline validator:** `python3 scripts/validate_skills.py` checks repository structure, Agent Skill metadata, and local Markdown links.

## Installation

### Clone the repository

```sh
git clone https://github.com/<OWNER>/rustcore-engineering-fieldbook.git
cd rustcore-engineering-fieldbook
python3 scripts/validate_skills.py
```

Replace `<OWNER>` with the GitHub account or organization that owns the repository.

### Install the full skill suite

Copy the focused skill directories into the skill directory documented by your AI coding host. For hosts using the `.agents/skills/` convention:

```sh
mkdir -p .agents/skills
cp -R skills/* .agents/skills/
```

Load the root [`SKILL.md`](SKILL.md) as project instructions or manually. The root router is not itself a focused skill directory. Preserve each skill's `references/` folder when copying it.

### Install only Rustcore Project Engineering

```sh
mkdir -p .agents/skills
cp -R skills/rustcore-project-engineering .agents/skills/
```

### Manual loading for any model or agent

When the host does not support automatic Agent Skill discovery, provide the root `SKILL.md`, the task-specific `SKILL.md`, and its linked reference files in the model context. A Markdown-based workflow can be used by any model that can read the files, but automatic discovery, tool access, context limits, and instruction-following behavior vary by host. See [`docs/PORTABILITY.md`](docs/PORTABILITY.md).

For detailed platform-specific instructions, updates, and project-level versus user-level installation, see [`docs/INSTALLATION.md`](docs/INSTALLATION.md).

## Repository structure

```text
.
├── AGENTS.md
├── SKILL.md
├── README.md
├── LICENSE
├── SECURITY.md
├── CONTRIBUTING.md
├── CHANGELOG.md
├── .github/
│   ├── ISSUE_TEMPLATE/
│   └── workflows/validate.yml
├── docs/
│   ├── DESIGN.md
│   ├── DEVELOPMENT.md
│   ├── INSTALLATION.md
│   ├── PORTABILITY.md
│   └── PUBLISHING.md
├── skills/
│   ├── rustcore-project-engineering/
│   └── <nine focused Rust engineering skills>/
├── references/
│   ├── anti-patterns/
│   ├── architecture-examples/
│   ├── code-examples/
│   ├── decision-guides/
│   └── research-sources.md
└── scripts/
    └── validate_skills.py
```

## Validate locally

Requirements: Python 3.10 or newer. The validator uses only the Python standard library and does not access the network.

```sh
python3 scripts/validate_skills.py
```

The validator checks structure, skill metadata, duplicate identifiers, expected files, relative Markdown links, and local link targets. It does not fully render Markdown, verify external URLs, prove the correctness of engineering advice, compile Rust examples, or establish application security.

For Rust fixtures, follow the commands in [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md). Rust compilation and runtime tests require a compatible Rust toolchain and, for selected examples, dependency/network/database setup.

## Engineering principles

1. **Understand before changing:** inspect source, project notes, toolchain, target platforms, data contracts, deployment, and existing conventions.
2. **No invented requirements:** keep unknowns visible; ask targeted questions and maintain an assumption ledger.
3. **Use Rust as Rust:** prefer explicit ownership, types, enums, module privacy, composition, and `Result` over mechanical translation of class-oriented patterns.
4. **Bound resources:** establish input, memory, CPU, concurrency, queue, timeout, and storage limits where the system requires them.
5. **Separate trust from implementation:** safe Rust does not make a distributed binary confidential or tamper-proof. Enforce authority at trusted boundaries.
6. **Minimize configuration:** add dependencies, features, abstraction, unsafe code, and runtime machinery only when requirements justify them.
7. **Verify honestly:** report exact commands and results. Never claim a build, test, benchmark, or security check was run when it was not.

## Compatibility and limitations

Guidance and platform matrices are dated research snapshots. Rust editions, compiler versions, crate APIs, agent-host conventions, and security practices evolve. Check the target project's `rust-version`, edition, dependencies, platform, and official host documentation before adopting a recommendation. Examples may require adaptation. No single architecture or configuration is correct for every Rust project.

Rust examples target Rust 2024 where labeled; the 2024 edition requires Rust 1.85 or newer. This is not a universal MSRV promise. Use the target project's declared compiler and dependency compatibility policy.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`docs/DESIGN.md`](docs/DESIGN.md). Contributions should be evidence-backed, scoped, reproducible, and explicit about assumptions and limitations.

## Security

See [`SECURITY.md`](SECURITY.md). Do not submit secrets, private data, or exploit details in public issues. This repository contains guidance and examples, not a deployed product or security guarantee.

## Research and attribution

See [`references/research-sources.md`](references/research-sources.md) for the source register, inspection scope, supported claims, and research limitations. Community discussions and newsletters are treated as discovery sources, not normative specifications.

## License

MIT. See [`LICENSE`](LICENSE). Verify that you have the rights to publish all content in your fork or distribution and retain applicable attributions.
