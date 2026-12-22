# Application platform decision notes

| Application | Start with | Check before committing |
|---|---|---|
| Small CLI | `std` or a focused argument parser | Exit codes, config, shell behavior, testability of business logic |
| Complex CLI | Clap and library/binary separation | Command stability, completion/help, error/output conventions |
| Desktop with web UI | Tauri v2 | IPC capabilities, webview support, signing, packaging, OS-specific APIs |
| Rust-native tool UI | egui/eframe | Immediate-mode fit, accessibility, platform backends and rendering needs |
| Embedded firmware | `no_std` ecosystem | Target, allocator, HAL, interrupts, memory map, panic/unsafe boundary |
| Browser/WASI | wasm target + host APIs | Browser/WASI split, imports, threading, filesystem/network APIs, deployment |

Do not choose a UI framework because it appears most popular. Prototype the hardest platform-specific integration early, and isolate OS-specific code only where there is a stable seam.
