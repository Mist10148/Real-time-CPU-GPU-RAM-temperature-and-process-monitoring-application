# Sentinel

**A Windows system monitor that remembers what happened before your PC slowed down.**

Sentinel is a Rust desktop and command-line monitor for Windows 11 x64. It shows live CPU and RAM usage, disk and network rates, fixed volume space, a searchable process list and sustained pressure incidents. The goal is to make a slowdown inspectable after the workload exits.

> **Development preview.** The dashboard keeps a minute of readings and up to 100 completed incidents in memory. Closing the app discards them. Persistent Time Machine, reports, tray behavior and an installer are still planned. See the [task checklist](ROADMAP.md) and [acceptance tests](PRD.md).

## Run the preview

Install stable Rust with MSVC, the Windows C++ build tools and SDK, WebView2 and Node.js 24 with npm. See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Run from the repository root in PowerShell.

```powershell
cargo run --locked -p sentinel-cli -- status --json
cargo run --locked -p sentinel-cli -- processes --sort cpu --limit 10
cd apps/desktop
npm ci
npm run tauri -- dev
```

For a standalone local build, run `npm run tauri -- build --no-bundle` from `apps/desktop`. Open `target/release/sentinel-desktop.exe` under the workspace root. These development builds are unsigned.

Open Overview with Ctrl+1. Focus the charts and use the arrow keys to inspect samples. Escape returns to the latest. Use Ctrl+2 then Ctrl+F to search processes by name or exact PID. Ctrl+4 opens live incidents. Ctrl+, opens appearance settings. Process names stay in memory unless you redirect the CLI output yourself.

[Documentation](docs/README.md) · [Features](FEATURES.md) · [Design](DESIGN.md) · [Local validation](docs/VALIDATION.md)

## What happened at 2:35?

You start a Rust build. Your editor stops responding for a few seconds. By the time you open a monitor, the build has finished and CPU usage is back to normal.

With Sentinel recording, you could open **Time Machine**, select the spike, and see an incident like this one.

| Local time | CPU | Physical memory used | Largest sampled CPU contributor |
| --- | ---: | ---: | --- |
| 14:34:58 | 24% | 58% | editor.exe · 8% |
| 14:35:10 | 96% | 81% | rustc.exe · 52% |
| 14:35:20 | 98% | 84% | rustc.exe · 55% |
| 14:35:35 | 29% | 64% | editor.exe · 9% |

*Illustrative data. Percentages for processes use the whole machine as the denominator.*

A useful finding would say “CPU stayed at or above 90% for 20 seconds. At the peak, rustc.exe used 55% of total CPU capacity.” You could try the same build with fewer parallel jobs and compare the two intervals. The measurements alone cannot prove what made the editor freeze.

## Planned first release

| Surface | What you will be able to do |
| --- | --- |
| Overview | See CPU, physical memory, volume space, disk activity and network rates. Check when each value was last updated. |
| Processes | Sort and filter running processes by name, PID, CPU and working set. See which readings Windows restricted. |
| Time Machine | Scrub through the last hour at the recorded resolution and review older summaries for up to seven days, subject to the storage budget. |
| Incidents | Inspect sustained CPU or memory pressure, view evidence before and after a spike, and see when it cleared. |
| Reports | Preview and export a selected interval as redacted JSON. |
| Settings | Control sampling, recording, process-name retention, alerts, storage and startup. |
| CLI | Read a snapshot, list processes, query recorded history, inspect incidents and export reports. |

### Boundaries

- Initial target is Windows 11 x64, one signed-in user on one PC. No administrator privileges required for the core workflow.
- No account, cloud upload, external AI, network listener or internet connection required during use.
- Monitoring starts when you launch Sentinel. Recording requires an explicit choice. There is no way to recover activity from before collection began.
- Historical process detail covers a limited set of top contributors. Older summaries preserve representative peaks. Short-lived tasks can disappear between samples.
- The first release observes and explains. It cannot end tasks, change services, clean storage or modify power settings.
- GPU sensors, thermal readings and battery health depend on hardware support and belong to later milestones.

## Planned first run

1. Launch Sentinel and choose **Live only** or **Record history**. Live only is preselected. Decide separately whether to save executable names.
2. Check **Overview**. Rate counters may briefly show “Warming up.” Unavailable readings display a reason.
3. With recording enabled, reproduce a slowdown or let Sentinel run in the tray. The tray icon shows whether recording is active.
4. Open **Time Machine** and select a time or incident. Compare the peak with the preceding minute. Check the time resolution and any gaps.
5. Open **Export**, review omitted fields, then choose a destination. Reports stay on your PC unless you share them.
6. Choose **Pause** to stop collecting or **Quit** to close the recorder. Closing the window while recording minimizes it to the tray after a first-use explanation.

## Planned command line

Help, status and processes are available in the preview. History, incidents and report commands below are planned. Examples assume the CLI is on your PATH.

```powershell
sentinel --help
sentinel status
sentinel status --json
sentinel processes --sort cpu --limit 10
sentinel history --last 1h
sentinel incidents --last 24h --json
sentinel report --last 15m --output .\incident.json
```

Live commands can take a brief foreground sample when the desktop is closed. History commands only read previously recorded data. No command silently starts a recorder. Use an explicit offset for absolute ranges.

```powershell
sentinel history --from 2026-12-25T14:30:00+08:00 --to 2026-12-25T14:40:00+08:00
```

JSON goes to standard output, diagnostics go to standard error, and reports refuse to overwrite an existing file. See the [CLI and export contract](PRD.md#8-cli-and-reports) for options and exit codes.

## Architecture

The desktop owns one recorder per user. A small Rust core handles measurements, history and rules. The interface receives bounded summaries. The CLI reuses the same Rust libraries.

```mermaid
flowchart TD
    W[Windows collectors] --> N[Normalize samples]
    N --> L[Live snapshot]
    N --> R[Incident rules]
    N --> Q[Bounded write queue]
    R --> Q
    Q --> S[(SQLite history)]
    L --> U[Desktop and tray]
    R --> U
    S --> U
    S --> C[CLI history and reports]
    W --> F[Foreground CLI sample]
    F --> N2[CLI live output]
```

### Proposed workspace

| Path | Responsibility |
| --- | --- |
| `crates/sentinel-core` | Unit types, clocks, snapshots, capability states, rule engine and report schema |
| `crates/sentinel-windows` | Windows collectors, process identity and permission handling |
| `crates/sentinel-store` | SQLite migrations, bounded recording, rollups and report queries |
| `apps/cli` | Rust package `sentinel-cli` with binary `sentinel` |
| `apps/desktop/src-tauri` | Recorder lifecycle, tray, notifications and typed UI commands |
| `apps/desktop/src` | React and TypeScript views, accessible charts and tables |
| `fixtures` | Synthetic traces for normal load, spikes, restricted processes and gaps |
| `docs` | Architecture decisions, benchmark protocols and release notes |

Start with a Cargo workspace. Prefer modules inside these packages until a separate crate has a clear owner and test boundary. Keep platform handles and UI types out of the core.

### Candidate tools

- [Rust](https://www.rust-lang.org/tools/install), [Cargo](https://doc.rust-lang.org/cargo/) and [Clap](https://docs.rs/clap/) for the workspace and CLI.
- [sysinfo](https://docs.rs/sysinfo/) for initial collector experiments and [windows-rs](https://github.com/microsoft/windows-rs) for missing Windows measurements.
- [SQLite](https://www.sqlite.org/) through [rusqlite](https://docs.rs/rusqlite/) for local storage. Use a single writer and short read transactions.
- [Tauri](https://v2.tauri.app/start/prerequisites/), React, TypeScript and [Apache ECharts](https://echarts.apache.org/) for the desktop.

The preview uses windows-sys for native counters and SVG for short traces. SQLite, sysinfo and ECharts are candidates for later work. See [decisions](docs/RESEARCH.md).

## Starting development

See the [documentation index](docs/README.md), [feature catalog](FEATURES.md) and [phased checklist](ROADMAP.md). Build the live desktop and CLI together against the same sampling contract.

### First working milestone

Prepare a Windows 11 x64 development machine with Git, stable Rust using the MSVC toolchain, the Visual Studio C++ build tools and Windows SDK. Add Node.js LTS, npm and the Tauri prerequisites when desktop work begins.

1. Create a root workspace and the core, Windows and CLI packages. Set the CLI binary name to `sentinel`.
2. Define the snapshot schema and a fake clock. Add a fixture with two valid counter readings and one missing reading.
3. Implement `status --json` for CPU and memory. Use measured elapsed time. Display an unavailable state when a denominator is missing.
4. Connect Overview to the same readings. Compare the output with a reference monitor over the same interval. Document the machine, counter definitions and differences.
5. Add the SQLite writer and prove that a spike remains inspectable after the contributing process exits.

### Build and verification contract

Run the Rust checks from the repository root.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked -p sentinel-cli -- status --json
cargo build --release --locked -p sentinel-cli
```

Run desktop checks from the same root. Stop the development server before building the standalone binary.

```powershell
cd apps/desktop
npm ci
npm run typecheck
npm run test:ci
npm run tauri -- dev
npm run tauri -- build
```

Run the [release checklist](PRD.md#13-release-checklist) before distributing a binary. Replace planned commands with tested setup steps as milestones land.

## Data and privacy

The proposed per-user directory is `%LOCALAPPDATA%\Sentinel\`. History can reveal when you use your computer and which applications you run. Treat the database as private. The first release makes no promise of database encryption.

| Item | Default behavior |
| --- | --- |
| Settings | Local configuration. Launch at sign-in is off. |
| Live samples | Kept in memory during use. Recording is off until chosen. |
| Recorded history | Up to seven days within a 512 MiB history budget. Oldest records expire first. |
| Process names | Visible live when accessible. Saving names and including them in exports are separate opt-ins. |
| Logs | Rotating operational errors with no process names, arguments, paths or raw samples. |
| Reports | Written only on request. Deleting history does not delete exported copies. |

Sentinel will exclude window titles, command lines, keystrokes, clipboard contents, packet contents, remote addresses and credentials from its telemetry. Use **Settings → Clear history** to delete recorded samples and incidents.

## Troubleshooting guide for the planned release

| Symptom | What to check |
| --- | --- |
| No history | Check recording status, selected range, storage warnings and retention. |
| A value is blank | Inspect the capability message. A counter may need a second sample or be inaccessible. |
| An app name is missing in history | Check name retention and whether the process was among the recorded contributors. |
| A peak looks different after an hour | Older buckets show a mean and maximum. Inspect the peak timestamp and coverage. |
| The chart has a gap | Check for sleep, pause, an inactive recorder or dropped writes. A gap means no observation. |
| No notification appeared | Check the incident list, cooldown, notification preference and Windows notification settings. |

## Roadmap

1. **Live desktop and collector** — prove the metric definitions with synchronized charts, a CLI and repeatable traces.
2. **Historical recorder** — add bounded storage, incident detection and replay.
3. **Windows MVP** — deliver the desktop, tray, privacy controls, reports and installer.
4. **Hardware and diagnostics** — evaluate GPU, thermal, battery, SMART, event correlation and before/after comparisons.
5. **Extensions** — consider a terminal dashboard, automation, authorized remote agents, plugins and optional MemoryCore integration.

## Contributing and license

Use a small change for each observable behavior. Include its PRD requirement ID, a test or reproduction trace and any impact on resource usage. Use synthetic data in public issues. Report the Windows build, Sentinel revision, steps, expected behavior and actual result. Keep private reports and raw databases out of public discussions.

License and vulnerability reporting contact are undecided. Add a `LICENSE` and a private reporting route before inviting external contributions or distributing builds. The project name is provisional pending availability checks.
