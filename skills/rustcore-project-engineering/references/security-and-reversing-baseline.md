# Security and reverse-engineering baseline

## Threat model first

Identify assets, actors, entry points, trust boundaries, attacker capabilities, impact, and mitigations. At minimum consider:

- Malicious or compromised local user/client.
- Malformed or hostile network/file/IPC input.
- Compromised dependency, registry account, build script, proc macro, native build tool, CI action, or release credential.
- Privilege escalation across process, service, plugin, or WebView boundaries.
- Data disclosure through logs, crash dumps, telemetry, debug formatting, and artifacts.
- Denial of service through memory, CPU, storage, concurrency, or algorithmic complexity.

## Reverse engineering: honest limits

A distributed binary is observable. Stripping symbols, LTO, obfuscation, anti-debugging, and encrypted strings may increase cost but do not provide a reliable confidentiality or authorization boundary. If the process can use a secret, a sufficiently capable analyst controlling that process may observe it. If a local check decides authority, a modified client may bypass it.

For online products, the server must validate identity, authorization, ownership, entitlement, quotas, and sensitive state transitions. Keep master secrets and reusable privileged credentials server-side. Use scoped, short-lived, revocable client credentials. For offline software, explicitly accept that a determined owner can inspect and modify local logic; use hardware-backed capabilities only where the threat model and platform justify them.

## Build and dependency trust

Cargo's build environment executes more than Rust application code: build scripts, procedural macros, native build tools, and dependency build logic may execute during compilation. The Rust toolchain's security policy assumes source code and dependencies are trusted and reviewed. Treat untrusted builds as code execution.

- Commit application lockfiles and use `--locked` in CI.
- Review dependency additions and updates, including transitive/build dependencies.
- Audit `build.rs`, proc macros, git sources, registry overrides, patches, and native code.
- Use RustSec advisory scanning; add license/source policies where required.
- Consider Cargo Vet for human review and Cargo Auditable for production artifact dependency traceability.
- Build untrusted pull requests in ephemeral, least-privileged workers with no production secrets.
- Separate build from signing; protect signing keys and verify update signatures.
- Record toolchain, dependencies, build provenance, and shipped artifact hashes.

`Cargo.lock` and `--locked` ensure resolution stability, not dependency benevolence. Advisory scanning does not detect every malicious release. SBOMs improve visibility, not safety by themselves.

## Rust-specific safe coding

- Prefer safe Rust and private invariants.
- For safe-only crates, consider `#![forbid(unsafe_code)]`.
- Isolate necessary unsafe and FFI; document the complete safety contract next to each unsafe block.
- Validate all data at trust boundaries, even when using strong types internally.
- Bound resource consumption for untrusted inputs.
- Avoid secrets in `Debug`, `Display`, logs, panics, metrics, and crash reports.
- Use vetted cryptographic libraries and established protocols; do not design cryptography.
- Use zeroization crates only for reducing residual copies/lifetime exposure; they cannot guarantee secrets are hidden from a process controller or erase every copy.

## Desktop and IPC

For Tauri/WebView and similar desktop apps:

- Treat frontend/WebView input as untrusted.
- Expose narrowly scoped commands and capabilities.
- Validate every command argument in Rust.
- Avoid generic filesystem/shell/process commands when narrow operations suffice.
- Keep privileged state and authorization in the trusted core or server.
- Sign updates and protect private signing keys outside normal build workers.

## Verification tools by question

| Question | Useful tool/control | Limitation |
|---|---|---|
| Known vulnerable crate? | `cargo audit` / RustSec | Does not detect all malicious code or unknown vulnerabilities |
| License/source/duplicate policy? | `cargo deny` | Policy needs project-specific configuration |
| Was a dependency reviewed? | `cargo vet` | Human review scope and trust configuration matter |
| Which crates are in shipped binary? | `cargo auditable` / binary audit | Metadata is visibility, not security validation |
| Where is unsafe used? | `cargo geiger` or source review | Counts do not prove soundness |
| Unsafe behavior? | Miri, tests, code review | Miri covers supported executed paths, not all possible behavior |
| Parser robustness? | Fuzzing/property tests | Coverage and input models determine value |
| Concurrency interleavings? | Loom/model tests | Model must represent the relevant synchronization |
| Artifact authenticity? | Signing and verification | Does not hide code or prove code is benign |

## Evidence and case-study caveat

Rust malware analysis and reverse-engineering research proves Rust binaries can be analyzed. It does not by itself prove that a benign commercial Rust product was compromised solely because it used Rust. Separate binary-analysis demonstrations, client-tampering weaknesses, supply-chain incidents, and Rust memory-safety vulnerabilities into distinct incident classes.
