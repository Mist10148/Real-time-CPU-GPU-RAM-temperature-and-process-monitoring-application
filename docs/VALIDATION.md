# Development validation · 25 December 2026

These observations cover the local development checkout. They do not certify a release.

## Reference readings

Windows build 26300 x64, Ryzen 7 7435HS, 16 logical processors, 15.82 GiB usable physical memory. Rust 1.99.1 MSVC and Node 24.11.1. The release-mode example used one warmup and 60 consecutive one-second observations. PowerShell read the Windows Processor total percentage and Memory available bytes after each JSON line. Run `./scripts/compare-windows.ps1` in PowerShell 7 from the root on English Windows.

| Collector | Mean CPU | Windows mean | Max available memory difference as % of capacity | Max read lag |
|---|---:|---:|---:|---:|
| CPU and memory | 12.253% | 12.255% | 0.0155% | 1.59 ms |
| With disk and network, 6093814 | 26.276% | 26.241% | 0.0598% | 5.79 ms |

Both windows meet the PRD CPU and available-memory tolerances. The system workload varied between runs. The results cannot establish collector overhead. The second run overlapped compilation. Repeat with a controlled workload on reference hardware. Disk and network rates returned valid values and three lettered fixed volumes were available. Matched transfer, hotplug and partial-coverage tests remain open.

## Automated checks

- Locked Rust tests cover arithmetic, nulls, clock discontinuities, own-process access, PID reuse, adapter resets, activation and recovery boundaries, pause and CLI argument errors.
- Vitest exercises gaps, the rolling window, units, exact PID filters and stable missing-value ordering.
- The local Windows build runs strict Clippy, Rust formatting, TypeScript checking, Vite and optimized Cargo targets. The npm audit reported zero known vulnerabilities in the installed tree. Rust advisory review and redistribution clearance remain open.
- GitHub did not start the [first Windows job](https://github.com/Mist10148/Real-time-CPU-GPU-RAM-temperature-and-process-monitoring-application/actions/runs/51779857851) because of account billing or spending limits. No hosted result is claimed.

## Remaining release evidence

The initial desktop smoke test confirmed live readings, pause, resume and a visible gap. The optimized build at ae7f6f3 opened Overview, populated the process table, showed the empty incident state and exposed theme settings. The release CLI returned a consistent memory total and ten rows ordered by working set. Local checks passed for 12 Rust and six frontend tests.

Test 200% scaling, keyboard-only navigation, high contrast, restricted users, device removal and offline operation on representative machines. Complete the [roadmap](../ROADMAP.md) and [release checklist](../PRD.md#13-release-checklist) before distribution. No database, installer, full replay, usability or long-running performance qualification has been completed.
