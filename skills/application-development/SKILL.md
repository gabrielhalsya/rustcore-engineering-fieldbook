---
name: application-development
description: Use when choosing or building Rust CLIs, desktop interfaces, cross-platform tools, embedded firmware, or WebAssembly applications.
---

# Application development

## Match the application model

- **CLI:** use `std::env` for very small tools; add a parser such as Clap when commands/options, help, completion, or validation justify it. Return actionable errors and use exit codes intentionally. Keep business logic in a library so it can be tested.
- **Desktop:** evaluate Tauri when a web frontend plus native Rust shell, system integration, and controlled IPC fit. Treat the webview/IPC boundary as a security boundary: validate commands, scope capabilities, and avoid exposing unrestricted filesystem/process APIs. Evaluate egui/eframe for Rust-native immediate-mode UI and tools where that interaction model fits. Neither is a universal replacement for native UI stacks.
- **Cross-platform:** identify target triples and OS APIs early. Isolate platform-specific code behind modules/traits and compile-test each target. Be explicit about filesystem path, case sensitivity, permissions, signals, TLS, and packaging differences.
- **Embedded / `no_std`:** check target architecture, allocator availability, panic handler, HAL ecosystem, interrupt/concurrency model, memory budgets, and peripheral safety. Do not assume the standard library or a desktop runtime exists.
- **WebAssembly:** decide browser vs WASI/component host, required imports, JS interop, threading, networking, and deployment toolchain. Avoid assuming native filesystem/thread APIs are available.

Keep core policy independent from UI/platform adapters where reuse warrants it. Do not build one abstraction layer to unify fundamentally different host environments unless a real common contract exists.

See official [Tauri v2](https://v2.tauri.app/) and [egui](https://docs.rs/egui/latest/egui/) docs; check current platform support before choosing.
