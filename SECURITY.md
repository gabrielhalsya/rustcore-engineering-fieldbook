# Security policy

## Scope

This repository is documentation and example code. It is not itself a deployed service and does not provide a security support SLA. Reports about vulnerabilities in Rust, Cargo, crates, operating systems, or agent hosts should be sent through the upstream project's documented security process.

## Reporting a repository issue

Do not publish credentials, exploit payloads against third parties, customer information, or sensitive personal data in a public issue. For a suspected security defect in an example or instruction, use the repository host's private vulnerability-reporting feature when available. If private reporting is unavailable, open a minimal issue that does not disclose exploit details and request a private channel.

Include the affected file and revision, impact, prerequisites, reproducible safe steps, and a suggested mitigation. No private email address is published in this repository.

## Safe-use notes

Examples are educational starting points, not a substitute for threat modeling. Verify dependency provenance, versions, permissions, secrets handling, transport security, authorization boundaries, resource limits, and deployment configuration. Never commit secrets. Do not assume `cargo audit`, Clippy, tests, or a successful build proves an application secure.
