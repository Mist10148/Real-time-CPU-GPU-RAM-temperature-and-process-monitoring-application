# Sentinel

A developer finishes a build and wants to know why the editor froze. A student on a shared laptop needs to know what a diagnostic report will reveal. Both need an offline Windows 11 x64 tool that works without elevation.

## Operating context

Users glance at a busy machine during a build and inspect a short interval afterward. They may use keyboard navigation, high contrast, a small laptop or a scaled external display. Keep monitoring cheap and numbers stable as they change.

## Principles

- Put the observation time beside the evidence. Align resources in time and expose gaps.
- Let people compare a completed workload against its baseline. Explain uncertainty before suggesting a reversible check.
- Start live only. Keep recording, storing names and sharing names separate.
- Use the same Rust measurement contract for the Tauri desktop and CLI. Respect the [release criteria](PRD.md) even when a sensor is unavailable.

The supplied build example is illustrative. Usability and performance targets await measurement.
