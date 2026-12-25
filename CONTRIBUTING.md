# Development and verification

Install the [Windows prerequisites](https://v2.tauri.app/start/prerequisites/), stable MSVC Rust and Node LTS. Use [root commands](README.md#build-and-verification-contract). npm ci restores the desktop dependencies. Build frontend assets before compiling the workspace for production. If linking fails check the x64 C++ build tools and SDK. If the window fails check WebView2. A cold rate needs two observations.

## Completion rules

1. Pick a [task](ROADMAP.md) and reference its PRD ID. State the expected behavior and add a small fixture or reproduction. Use synthetic data only.
2. Run formatting, strict Clippy, locked tests, frontend checks and builds. Inspect layout in both themes and at compact width. Record skipped checks and reasons. CI should repeat on a fresh Windows runner with read-only repository permissions.
3. For collection changes compare against independent measurements over the same interval. Follow [benchmark protocol](PRD.md#11-performance-budgets). Record hardware, runtime, revision, sampling cadence, raw timing distribution and repeat count. Include the entire WebView tree. Compare idle, burst, process churn, battery and blocked-writer runs. Investigate missed deadlines before pooling, compression or adaptive scheduling.
4. Update the checklist and unreleased notes. Use focused Conventional Commits with a body explaining intent. Keep generated outputs, raw recordings, machine paths and credentials out of changes.

## Release gates

Run [all acceptance cases](PRD.md#12-verification-matrix) and the [release checklist](PRD.md#13-release-checklist). Test clean install, upgrade and uninstall in disposable standard-user profiles. Restore the compatible backup in an isolated profile before rollback. Never migrate a real user store for testing. Archive checksums, dependency notices, evidence and signing status with the exact revision. Owner approval is required for distribution.
