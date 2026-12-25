# Sentinel — Product requirements document

| Field | Decision |
| --- | --- |
| Document revision | 0.1 · 25 December 2026 |
| Status | Proposed baseline for implementation |
| Target release | v0.1.0, Windows desktop and CLI |
| Owner | Repository maintainer |
| Audience | Product, Rust, desktop, test and release contributors |
| Companion | [Repository overview](README.md) |
| Primary success test | Investigate a completed slowdown using only locally recorded evidence |

All scope choices and numerical budgets below are proposed. No measurements, user studies or released capabilities are implied. **P0** means required for v0.1.0. **P1** means a follow-up candidate. **P2** means exploratory. Sections 3–13 define P0 unless marked otherwise. “Must” describes release behavior. Implementation suggestions may change if the observable behavior and budgets still hold.

See the [delivery checklist](ROADMAP.md) and [research and alternatives](docs/RESEARCH.md).

## Contents

1. [Problem and users](#1-problem-and-users)
2. [Outcomes and scope](#2-outcomes-and-scope)
3. [User journeys](#3-user-journeys)
4. [Desktop requirements](#4-desktop-requirements)
5. [Measurement contract](#5-measurement-contract)
6. [History and storage](#6-history-and-storage)
7. [Incident detection](#7-incident-detection)
8. [CLI and reports](#8-cli-and-reports)
9. [Architecture and interfaces](#9-architecture-and-interfaces)
10. [Privacy and reliability](#10-privacy-and-reliability)
11. [Performance budgets](#11-performance-budgets)
12. [Verification matrix](#12-verification-matrix)
13. [Release checklist](#13-release-checklist)
14. [Delivery plan and future work](#14-delivery-plan-and-future-work)

## 1. Problem and users

A brief slowdown often ends before a user can inspect it. A current CPU percentage cannot identify the application that was active a minute ago. An unsorted event log makes it difficult to tell whether several symptoms occurred together. A permanently running monitor can also consume the resources it is meant to measure.

Sentinel should answer four questions in order.

1. What changed and when?
2. Which resources were under pressure?
3. Which observed processes contributed most at that time?
4. What can the user check next, and what evidence is missing?

| User | Situation | Job to be done | Successful result |
| --- | --- | --- | --- |
| Student developer | A build interferes with the editor or a video call | Compare the build interval with the prior minute | Identify a CPU or memory peak and test a smaller workload |
| Laptop owner | The system periodically feels slow | Review earlier activity after the computer recovers | Locate the time, duration and observed contributors without needing admin access |
| Technical helper | Someone asks for troubleshooting help | Request a limited, inspectable report | Understand the selected interval without receiving unrelated activity |
| CLI user | A script needs a machine-readable snapshot | Read stable JSON and distinguish unavailable values | Parse a versioned response without scraping terminal formatting |

**Primary use case.** A user knows approximately when the slowdown occurred. The contributing process may already have exited. A successful investigation must still work without a network connection, an AI model or an elevated account.

## 2. Outcomes and scope

### Validation targets

| ID | Outcome | Proposed pass condition | How to measure |
| --- | --- | --- | --- |
| O1 | Find a past spike | At least 4 of 5 first-time testers find the correct peak and top contributor within 60 seconds | Use a seeded 30-minute trace, names enabled, timer starts at Overview, no coaching |
| O2 | Understand uncertainty | At least 4 of 5 recognize a recording gap and avoid attributing it to zero load | Ask what happened during a two-minute sleep interval |
| O3 | Safe sharing | All 5 export a selected interval with no names using defaults | Inspect output for planted identifiers and timestamps outside the requested range |
| O4 | Useful evidence | All deterministic traces return the expected incident boundaries, peak and quality flags | Automated replay suite in section 12 |
| O5 | Sustainable recording | Pass the background, storage and responsiveness budgets | Reproducible release-build runs in section 11 |

Use volunteer testing with consent and synthetic traces. Record success counts and observed confusion in the release report. Do not add in-product analytics to measure these targets.

### Scope decisions

| Area | P0 commitment | Deferred |
| --- | --- | --- |
| Platform | Windows 11 x64 on a single machine, signed-in standard user | Windows ARM64, Linux, macOS, system-wide service |
| Collection | CPU, memory, supported disk and network counters, processes, volume capacity | GPU, NPU, fan control, thermal sensors, battery wear and SMART |
| Investigation | Local rolling history, top contributors, gaps, two sustained-load rules | Automated root cause claims, long-term prediction, event log correlation |
| Delivery | Desktop, tray, CLI, JSON export, per-user installation | TUI, gaming overlay, web dashboard, fleet management |
| Actions | Read measurements, manage Sentinel's own settings and history | Process control, startup cleanup, service changes, registry tuning |
| Intelligence | Deterministic explanations with observed values | External models, MemoryCore, autonomous remediation |

A machine with unsupported disk rate counters must still show CPU, memory, available volumes and a clear explanation of missing activity data. Capability fallback must never substitute an unrelated metric.

## 3. User journeys

### J1 — First launch and consent

1. A new user opens the application. Explain the two modes, the per-user data directory, expected storage limit and effect of closing the window.
2. Preselect **Live only**. Leave process-name history, notifications and launch at sign-in off. Explain that a past investigation will be impossible without recording.
3. If the user selects **Record history**, offer a separate checkbox to save executable basenames. Show an example of anonymized and named history.
4. Open Overview immediately. Show a visible mode indicator and sample timestamp. Keep collection usable when initial settings cannot be saved, in live-only mode with a warning.
5. Persist a successful choice across launches. A dismissed setup flow must never imply consent to recording.

### J2 — Investigate a completed build

1. The user has enabled recording and saved names. A build drives CPU above 90% for 26 seconds and then exits.
2. The user opens the most recent CPU incident. Select the affected interval with up to 60 seconds of surrounding context on each side.
3. Highlight the highest system CPU sample in the incident. Display that sample's contributor list, even if the process exited. Show average CPU over the preceding 60 seconds and coverage.
4. Explain that high CPU coincided with the build. Offer a reversible check such as repeating the workload with fewer jobs. Never run the command automatically.
5. If names were disabled, show a local process alias. Never resolve an old PID against the current process list.

### J3 — Share a report

Select a time range, choose **Export JSON**, inspect a field summary and a sample of the redacted output, then select a new file. Show timestamps, measurement units, coverage, omitted fields and estimated size. Cancel leaves no output. After success, show the saved location and explain that clearing history cannot remove copies.

### J4 — Pause, sleep and resume

Pausing stops new sampling and recording. Historical browsing remains available. Resume begins a fresh counter baseline. A sleep interval shows a visible discontinuity. Pending rule timers restart. An interrupted incident remains visible with an interruption reason. Never draw a line across the missing interval.

## 4. Desktop requirements

| ID | Surface | Required behavior |
| --- | --- | --- |
| UI-01 | Shell | Persistent navigation to Overview, Processes, Time Machine, Incidents and Settings. Show Live only, Recording, Paused or Recording unavailable in text. Distinguish the selected historical time from live time. |
| UI-02 | Overview | Display CPU, physical memory, disk read/write, volume free space and network send/receive. Each card has units, latest value, last update and availability. Rate charts retain up to 60 seconds in memory. |
| UI-03 | Processes | Case-insensitive substring search and exact PID filter. Sort CPU, working set, name or PID. Use stable tie breaking, keep selection by process instance, and mark an exited selection. Unavailable values sort last. |
| UI-04 | Time Machine | Offer 15 minutes, 1 hour, 24 hours, 7 days and custom ranges. Allow zoom, keyboard movement by bucket, jump to peak and return to live. Synchronize cursor, charts and contributor table. |
| UI-05 | Incidents | Newest first, filter by resource and time. Show start, duration, state, peak, configured threshold and evidence. Selecting an incident opens its history if retained. |
| UI-06 | Settings | Group collection, history, privacy, notifications, startup and storage. Validate changes before applying. Show current usage, actual oldest data and the effect of shortening retention. |
| UI-07 | Tray | Open, pause/resume and quit. When recording is active, explain minimize-to-tray on first window close. In live-only mode closing quits. Paused mode follows the underlying recording preference. Explicit Quit ends the recorder. |
| UI-08 | Export | Offer range, estimated size and a redaction preview. Default to no names on every export. Make unavailable fields and partial coverage visible before saving. |
| UI-09 | Empty states | Distinguish no recording yet, no matching incidents, history expired, unsupported counter, permission denied and storage failure. Each state explains the next available action. |
| UI-10 | Accessibility | All actions work from a keyboard, with visible focus, accessible labels, text equivalents for charts and non-color status cues. Support reduced motion, high contrast and scaling up to 200%. |

**Layout.** Design for a 1280 × 720 logical-pixel window with a compact layout down to 800 × 600. At smaller effective sizes allow scrolling, collapse the sidebar and retain the current time and mode indicator. The timeline table must expose the same peak, units, time and missing-data indications as the chart.

**Settings defaults and allowed values**

| Setting | Default | Valid values and behavior |
| --- | --- | --- |
| Sampling interval | 1 second | 1, 2 or 5 seconds. Changing starts a new baseline and interrupts active timers. |
| History | Off | Off or on. Turning off stops future persistence. Clearing existing data is separate. |
| Store process names | Off | Available only for recording. Turning off prevents future writes and offers removal of old names. |
| Retention | 7 days | 1, 3 or 7 days. Require confirmation before applying a reduction that discards data. |
| History budget | 512 MiB | 128, 256 or 512 MiB. Preview expected eviction before lowering. |
| CPU and memory rules | Enabled | Each can be independently disabled or configured within section 7 bounds. |
| Windows notifications | Off | Require opt-in. Suppressing a notification never hides the incident. |
| Launch at sign-in | Off | Per-user, opt-in, reversible. Never change recording consent. |

Invalid values must preserve the last valid settings. Save changes atomically. If a settings file is unreadable, start live only with no startup or notification changes and show a recovery action.

## 5. Measurement contract

### Time, identity and quality

- **MET-01.** Timestamp observations in UTC. Measure elapsed durations using a monotonic clock within a collection session. Display local time and UTC offset. Keep a session ID plus increasing sequence number for ordering during wall-clock changes.
- **MET-02.** Each reading carries a unit, source, observation time and quality. Valid quality codes are `ok`, `warming_up`, `unsupported`, `denied`, `stale` and `error`. A non-OK numeric value is JSON `null`. A last known value may appear separately with its age.
- **MET-03.** Treat a reading older than twice its scheduled interval as stale. A missed observation breaks a sustained condition. Sleep, pause, counter reset, backward clock change or an elapsed interval above twice the sampling cadence starts a new baseline for affected rates.
- **MET-04.** Identify a process by boot context, PID and creation time. Assign a random recording-local alias for persistence. If creation time is inaccessible, show a restricted live row and exclude it from cross-sample attribution.
- **MET-05.** Use bytes and seconds internally. Display powers of 1024 as KiB, MiB and GiB. Preserve precision for comparisons and round only in the UI. Use inclusive start and exclusive end for all queries.

| ID | Metric | Definition | Validation |
| --- | --- | --- | --- |
| M01 | Total CPU | 100 × change in busy processor time divided by change in total processor time across logical processors | A fully occupied single logical processor on an otherwise idle 8-thread fixture is 12.5% of total. |
| M02 | Process CPU | 100 × process CPU seconds divided by elapsed seconds and logical processor count, normalized once | Same scale as M01. A process with 4 CPU seconds over 2 seconds on 8 logical processors reports 25%. |
| M03 | Physical memory | Used bytes equal total physical bytes less available physical bytes. Percentage is used divided by total × 100. | 16 GiB total and 4 GiB available produces 75%. Zero total is unavailable. |
| M04 | Process memory | Current resident working-set bytes, including shared pages | Never sum working sets to infer total physical usage. |
| M05 | Volume capacity | Total and free bytes for local fixed volumes, refreshed every 30 seconds and after a device change | Label the volume in the live UI. Do not persist mount paths or volume labels. |
| M06 | Disk activity | Delta of cumulative physical-device read and write bytes divided by actual elapsed seconds | Do not double-count volumes and their backing devices. Use unavailable if reliable device totals cannot be obtained. |
| M07 | Network activity | Received and sent bytes per second across selected active physical adapters, excluding loopback and virtual duplicates | Reset individual baselines on adapter changes. Label partial coverage. Never infer ISP speed or latency. |

Collect M01–M04 and M06–M07 at the configured cadence. Persist system metrics and top contributors. M05 is a live capacity view only. When an aggregate is partial, expose a separate partial flag and source count. Negative deltas, zero elapsed time and impossible values trigger quality flags instead of spikes.

### Sampling example

A network counter advances by 6,291,456 bytes over 1.5 seconds. Report 4 MiB/s. Dividing by a nominal one-second interval would overstate the rate by 50%. If the next counter is lower, show a reset gap, establish a new baseline and wait for a valid delta.

## 6. History and storage

**HIS-01 — Recording contract.** Only persist samples after recording is enabled. Do not backfill live-only observations. Use bounded in-memory buffers and one SQLite writer. Commit at least every five seconds under normal load. A successful explicit Quit must flush pending records or show a failure. A hard crash may lose the last uncommitted batch. Show last committed time separately from last observed time.

**HIS-02 — Resolution.** Use UTC-aligned, half-open buckets. Build older summaries before removing finer rows. Make replacement atomic and retry-safe. Never return both raw and rolled-up contributions for the same time interval.

| Age | Resolution | Retained evidence |
| --- | --- | --- |
| 0–1 hour | Actual 1, 2 or 5 second cadence | Valid system samples, quality, top 5 CPU and top 5 working-set processes per sample |
| 1–24 hours | 10 seconds | Time-weighted mean, minimum, maximum, peak time, valid duration, gap markers and top 3 contributors at each CPU and memory peak |
| 24 hours–7 days | 60 seconds | Same summary fields and top 3 contributors at each CPU and memory peak |
| Beyond retention or budget | Expired | Remove measurements, associated contributor rows and expired incidents |

**HIS-03 — Aggregation rules.** Track weighted sums and valid time separately per metric. Attribute each reading to its measured interval, split duration at bucket boundaries and exclude gaps. Preserve maxima and original timestamps, choosing the earliest peak on ties. Keep CPU and memory contributors from their own peaks. A summary cannot reconstruct arbitrary process histories. Show coverage as valid duration divided by requested duration. An entirely empty bucket has null statistics and 0% coverage.

A range cutting through an old bucket cannot be calculated exactly. For interactive viewing, show the full bucket with its true boundaries and mark it as partial relative to the selection. For export, omit incomplete boundary buckets and report the resulting missing coverage. Never include out-of-range observations without explicit range expansion.

**HIS-04 — Storage policy.** Track the database, indexes, journal and sidecar files together. At 85% of budget, compact eligible data, checkpoint when safe and evict oldest complete buckets toward 75%. Reserve room for the next transaction. If safe progress is impossible, suspend recording, show a persistent warning and keep live monitoring available. Check budget before each batch and after maintenance. Measure physical usage, including transient overhead, in the release test. Never depend on row deletion alone to reduce file size.

At one-second sampling, a full seven-day window contains roughly 3,600 raw rows, 8,280 ten-second buckets and 8,640 minute buckets before contributor rows and events. Use this estimate to size fixtures. Measure actual disk usage before promising retention.

**HIS-05 — Gaps.** Store start, end and reason where known. Reasons include pause, sleep, recorder offline, writer backlog, clock adjustment and storage unavailable. Mark unknown gaps explicitly. Show the actual earliest retained timestamp after eviction. Do not calculate changes across incompatible baselines.

**HIS-06 — Deletion.** Offer separate actions for removing saved names and clearing all history. Confirm scope first. Stop writes, invalidate queued data from the prior generation, clear affected records and cached views, then verify with a fresh query. Clearing history also clears incidents and leaves recording off until enabled again. Preserve unrelated settings and external reports. Never claim secure erasure of backups or disk sectors.

### Logical data model

| Entity | Key and core fields | Constraints |
| --- | --- | --- |
| Session | Session ID, started UTC, cadence, collector version, ended UTC | Open a new session on recorder restart. |
| Observation | Session ID + sequence, UTC time, elapsed duration, metrics, quality mask | Index by UTC time and session. |
| Process instance | Random alias, optional basename, first and last observation | No persistent PID, command line or executable path. Delete orphaned rows. |
| Contributor | Observation or peak ID, metric, rank, alias, value | Unique rank within each metric and observation. |
| Bucket | Start UTC, width, metric, weighted sum, valid duration, min, max, peak time | Unique source interval per metric. |
| Incident | ID, rule revision, start, trigger, end, state, peak, evidence, interruption cause | Evidence must obey name removal and retention. |
| Gap | Session ID, start, end, reason | Permit an open end until the next valid sample. |
| Store metadata | Schema version, generation, last commit, migration state | Reject writes from an incompatible version. |

## 7. Incident detection

**INC-01.** Evaluate valid samples using elapsed time. Persist incidents only in recording mode. Live-only mode keeps incidents in memory until exit. Rules must work offline with no model or account.

| Rule | Trigger | Recovery | Default notification cooldown |
| --- | --- | --- | --- |
| CPU pressure | CPU ≥ 90% continuously for 15 seconds | CPU < 80% continuously for 10 seconds | 5 minutes per rule |
| Memory pressure | Used physical memory ≥ 90% continuously for 30 seconds | Used memory < 85% continuously for 15 seconds | 5 minutes per rule |

Allow thresholds from 1–100%, recovery from 0% to below the trigger, durations from 5–600 seconds and cooldown from 0–60 minutes. Reject contradictory settings. Record the effective rule configuration with the incident. Rules are indicators of sustained load, not hardware safety limits.

```mermaid
stateDiagram-v2
    Idle --> Pending: At or above trigger
    Pending --> Idle: Falls below trigger or missing
    Pending --> Active: Duration met
    Active --> Recovering: Below recovery threshold
    Recovering --> Active: Recovery interrupted by load
    Recovering --> Resolved: Recovery duration met
    Active --> Interrupted: Observation gap
    Recovering --> Interrupted: Observation gap
    Resolved --> Idle
    Interrupted --> Idle
```

**INC-02.** Use the first qualifying observation as the start and the first later observation meeting the duration as the trigger time. Count no time before the first qualifying sample. A one-second trace beginning at t=0 can first trigger CPU pressure at t=15. Preserve peak values from the pending interval. End a resolved incident at the recovery confirmation time. An interrupted incident ends at the last valid observation. Disabling or editing a rule ends any current incident as interrupted and restarts evaluation.

**INC-03.** Notify once on transition to active when enabled and outside cooldown. Cooldown suppresses notifications only. Count it from the last emitted notification. Multiple resources may have simultaneous incidents. Persist neither a notification queue nor sensitive names in Windows notifications. Never replay old notifications on launch.

**INC-04.** A finding must include resource, observed peak and time, threshold, measured duration, available contributors, coverage and a suggested check. Use a preceding 60-second baseline when at least 80% is covered. Otherwise show “Insufficient baseline.” Avoid causal claims. If historical contributors are missing, say so.

**Example finding**

> CPU reached 98% at 14:35:20 and remained above the configured threshold for 26 seconds. At the peak, Process A accounted for 55% of total CPU capacity. The preceding minute averaged 24%. If the slowdown repeats, compare a run with fewer parallel jobs. These readings cannot establish why an application stopped responding.

## 8. CLI and reports

**CLI-01.** Provide `--help` and `--version`. Human-readable output is the default. Support `--json` on data commands. Keep machine output free of progress indicators, color codes and localized numeric strings.

| Command | Input | Result |
| --- | --- | --- |
| `sentinel status` | Optional `--json` | Foreground host snapshot with quality flags and recording status when known |
| `sentinel processes` | `--sort cpu`, `memory`, `name` or `pid` and `--limit 1..1000`, default CPU and 20 | Fresh live rows. Return basenames and PID only in this explicit live view when accessible. |
| `sentinel history` | Range and optional `--json` | Ordered samples or summaries with resolution, coverage and gaps |
| `sentinel incidents` | Range and optional `--json` | Overlapping incidents with state and evidence restricted to the requested range |
| `sentinel report` | Range, required `--output PATH`, optional `--include-names` and `--json` | Redacted JSON file by default. Standard output gives a receipt. |

**CLI-02.** Use either `--last 15m`, `--last 1h`, `--last 7d` style positive whole durations or a pair of `--from` and `--to` RFC 3339 timestamps with offsets. Default to one hour. Reject mixed options, missing endpoints, reversed ranges or spans over seven days. A partial range returns available observations with explicit gaps. An empty incident list in a covered interval is a successful result.

**CLI-03.** Live commands take a short, independent sample under the invoking user without writing history. History queries open the store read-only and report the last commit time. A missing store must not create an empty one. A live CLI request is allowed while the desktop is paused and leaves the recorder paused.

| Exit | Meaning |
| ---: | --- |
| 0 | Completed, including explicitly labeled partial data |
| 1 | Unexpected internal failure |
| 2 | Invalid arguments, configuration or range |
| 3 | Required source unavailable or access denied |
| 4 | No recorded coverage within the requested range |
| 5 | Storage, schema, destination or write failure |

**EXP-01.** All JSON responses include `schema_version` and `kind`. Use integer byte counts, numeric percentages, UTC timestamps, explicit nulls and a stable quality vocabulary. A breaking field change requires a major schema increment. Consumers should ignore unknown optional fields. In JSON mode, errors go to stderr as a structured object with code, message and recovery hint, with no partial success document.

**EXP-02.** Reports include the requested UTC range, creation time, Sentinel version, applied redaction, coverage, quality, bucket widths, recorded metrics, contributors, gaps and incidents. Use new per-report aliases. Exclude persistent process keys, PIDs, hostnames, user names, paths, MAC and IP addresses. Omit names unless the export explicitly requests previously saved basenames. If saved names are unavailable, explain the omission. Clip intervals, recompute visible peaks and suppress evidence drawn from outside the range. Keep the report standalone.

Example of a minimal report with one observed metric for a ten-second interval. Other metrics are omitted here for readability.

```json
{
  "schema_version": "1.0",
  "kind": "report",
  "app_version": "0.1.0",
  "created_at": "2026-12-25T08:36:00Z",
  "range": {
    "from": "2026-12-25T06:35:10Z",
    "to": "2026-12-25T06:35:20Z"
  },
  "redaction": { "process_names": false, "aliases": "report_local" },
  "coverage_fraction": 1.0,
  "buckets": [
    {
      "start": "2026-12-25T06:35:10Z",
      "width_seconds": 10,
      "metric": "cpu_total_pct",
      "quality": "ok",
      "valid_seconds": 10,
      "min": 90,
      "mean": 94,
      "max": 98,
      "peak_at": "2026-12-25T06:35:15Z",
      "contributors_at_peak": [
        { "alias": "A", "cpu_total_pct": 55 }
      ]
    }
  ],
  "gaps": [],
  "incidents": []
}
```

**EXP-03.** Preview in the desktop using the same serializer as the final file. Generate the preview and output from one consistent selection. Never silently expand the range or enable names. Write a private temporary file beside the destination and finalize without overwriting. On cancellation or failure, remove temporary data and preserve the existing destination. Render names as text, never executable markup.

## 9. Architecture and interfaces

The following is a proposed implementation. Keep all P0 behaviors testable independently of Tauri.

| Boundary | Input | Output and responsibility |
| --- | --- | --- |
| Collector | Clock, requested metrics and prior counter baselines | A typed snapshot with capability reasons. Contain Windows-specific code here. |
| Core | Snapshot, rule configuration and prior state | Validated units, stable ordering, incident transitions and explanations |
| Recorder | Consent state, samples and incidents | Bounded queue, single writer, transactional commit, rollup and retention |
| Reader | Range, optional metric and maximum points | Ordered series, peak records, gap list and coverage |
| Desktop host | Typed local requests | Enforce validation, project permitted fields, relay settings and lifecycle events |
| CLI | Validated flags | Independent foreground sample or read-only store query |
| Report builder | Immutable selection and redaction policy | Versioned DTO shared by preview and export |

**ARC-01.** One desktop instance owns collection and writing per Windows user. A second launch focuses the existing window. A separate privileged daemon, HTTP server and public socket are outside P0. Releasing the window must not accidentally kill an enabled tray recorder.

**ARC-02.** Never perform disk I/O on the UI thread. The UI receives the latest immutable snapshot and may skip intermediate redraws. Limit the writer backlog to 30 seconds of samples. On overflow, discard the oldest uncommitted telemetry and record a gap with a dropped count. Do not imply continuous incident evidence across a lost interval. Apply privacy changes before enqueueing and reject stale generations.

**ARC-03.** Limit a desktop query to 2,000 plotted points per series. Choose an appropriate resolution and preserve min/max envelopes, peak references and coverage. Page long incident lists. Cancel stale requests when the user changes the time range. Bulk export streams through a bounded buffer.

**ARC-04.** Suggested desktop commands are `get_snapshot`, `list_processes`, `query_history`, `get_peak`, `list_incidents`, `update_settings`, `pause`, `resume`, `preview_report`, `save_report` and `clear_history`. Validate options and file selection in Rust. Expose no general SQL, filesystem, shell or network command to the webview.

**ARC-05.** Version settings, database migrations and export schema separately. Apply migrations before starting the recorder, under the single-writer lock. Verify a restorable copy and available space before destructive migration. If migration fails, preserve the original, keep live mode available and explain the recovery path. A newer unsupported database must never be silently reset.

## 10. Privacy and reliability

**PRV-01.** Operate under a standard user token. Store settings, history and logs inside `%LOCALAPPDATA%\Sentinel\` with per-user access restrictions. Do not prompt for elevation when a process denies access. Do not install a driver, collect machine-wide credentials or modify other programs.

**PRV-02.** Do not collect command lines, window titles, full executable paths in telemetry, typed input, clipboard data, packet contents, remote endpoints or browser activity. Minimize identifiers at the collection boundary. Discard basenames before persistence by default, including in errors, debugging output, incident text and temporary export files. Use synthetic fixtures for development.

**PRV-03.** No product analytics, automatic crash uploads, remote fonts, CDN scripts, external AI, application update polling or network listener. Bundle UI assets locally. Inspect outbound traffic attributable to the app during offline testing. A user-selected export path may itself be synchronized by Windows or another application. Explain this before sharing.

**PRV-04.** Local history is sensitive even with names removed. The first release relies on Windows account boundaries. It does not defend against someone controlling the same account or an administrator. Database encryption, secure deletion and backup removal are outside this guarantee. Never describe pseudonymous reports as anonymous.

**PRV-05.** Rotate operational logs at 2 MiB with at most three files total, outside the history budget. Log operation codes, failure categories and counts only. Disable verbose tracing by default. Never expose raw OS error text containing user paths in a public report.

| Failure | Required result | Recovery |
| --- | --- | --- |
| One collector fails | Other cards keep updating. Affected value shows a reason. | Retry with bounded backoff up to 60 seconds or on device change. |
| Disk full or quota pressure | Warn persistently, pause persistence and continue live readings. | Offer Retry and Clear history. Start a new segment with a gap on success. |
| Store locked or corrupt | Do not overwrite or automatically discard data. | Offer read-only diagnostics, retry and explicit reset with confirmation. |
| App killed mid-batch | Prior commits remain queryable. | Mark interrupted session and resume with a clean baseline on next authorized launch. |
| Clock change or sleep | No extreme rate spike or false sustained alert. | Start a new segment and annotate the discontinuity. |
| Failed settings write | Preserve last valid settings. Privacy-reducing failures must keep persistence off. | Display the error and allow retry. |
| Notifications blocked | Incident remains visible in the app. | Offer a link or instructions to check local notification preferences. |
| History cleared during export | Invalidate unfinished selection and remove temporary output. | Require a new preview. Already finalized exports remain external. |

## 11. Performance budgets

Targets apply to optimized builds. Record exact Windows build, CPU, logical processor count, RAM, storage, power mode, WebView runtime, revision and enabled features. Start with an 8-logical-processor, 16 GiB, SSD reference PC and a second 8 GiB laptop. Record any substitutions and justify changes to budgets in writing.

| ID | Target | Protocol |
| --- | --- | --- |
| PERF-01 | Mean background CPU below 1% of total machine capacity | Recording on, 1-second cadence, tray only, after 5-minute warmup, 30-minute steady run |
| PERF-02 | Background private working set below 50 MiB at p95 | Same run, sum the complete Sentinel process tree, including any retained WebView children |
| PERF-03 | Visible desktop private working set below 200 MiB at p95 | Overview open for 10 minutes with live charts, then 10 minutes navigating history |
| PERF-04 | First usable live display within 3 seconds at p95 | 20 warm launches. Allow rate counters to show warming up. Report cold launch separately. |
| PERF-05 | History query through first chart paint below 500 ms at p95 | 50 queries across 1-hour, 24-hour and 7-day ranges on a seeded full store. Report by range. |
| PERF-06 | At least 99% of scheduled samples committed during normal recording | 8-hour awake run, no intentional pauses. Compare committed counts before compaction with expected counts. |
| PERF-07 | Storage stays within selected budget | Accelerate a 10-day trace at each budget. Inspect database and sidecars during writes, compaction and eviction. |
| PERF-08 | No sustained growth after warmup | Compare final and initial 30-minute median private working sets after warmup during an 8-hour repeating workload. Investigate increases above 10 MiB. |

Take independent measurements at one-second intervals. Repeat steady-state tests three times, publish all results with medians, and record failures. Monitor process-tree memory even when the window is hidden. If the WebView prevents meeting the background target, release it on tray entry and remeasure reopening latency. Measure on battery as a follow-up before making battery-life claims.

### Accuracy checks

- Use synthetic counter traces for exact arithmetic. Allow at most 0.01 percentage point rounding error for fixture percentages.
- Compare matched definitions over aligned 60-second windows against Windows performance counters or a controlled workload. Target CPU mean within 5 percentage points, available memory within 2% of physical capacity, and disk/network byte totals within 10% on a single known device under steady transfer.
- Investigate differences in averaging, counter definitions, caching and device selection before changing tolerances. Do not use an unrelated instantaneous screenshot as ground truth.
- Report failures per hardware configuration. A supported counter that returns misleading data fails the gate even if the chart renders correctly.

## 12. Verification matrix

Use a deterministic clock and fake counter providers. Replay the same fixtures through live normalization, recording, retrieval and export. Windows integration checks supplement the fixture suite.

| Test | References | Scenario | Expected result |
| --- | --- | --- | --- |
| T01 | UI-01, PRV-02 | Clean install, dismiss setup, run 10 minutes and quit | No persistent telemetry or identifiers. Reopen in live-only mode. |
| T02 | MET-02, M01–M07 | Start from cold counters, restrict one process, remove an adapter | Warming-up and denied states differ from zero. Other rows refresh. |
| T03 | MET-04, UI-03 | Two processes reuse PID 812 with different creation times | Old selection stays exited. Historical and live identities never merge. |
| T04 | INC-01–03 | CPU ≥ 90% from t=0 to t=15 inclusive, then 79% from t=16 to t=26 | One trigger at 15 and resolution at 26. A second qualifying event in cooldown is recorded without a second notification. |
| T05 | INC-02 | CPU high for 14 seconds, missing observation, high for another 14 | No incident. No timer crosses the gap. |
| T06 | INC-01 | Memory at 90% through t=30, then 85% for 20 seconds, then 84% for 15 elapsed seconds | Trigger at 30. Equality at recovery threshold does not resolve. Resolve after 15 continuous seconds below it. |
| T07 | HIS-02–03, UI-04 | A one-second spike lands inside an old bucket. Contributor exits. | Original maximum, timestamp, metric-specific contributor and coverage survive both rollups. |
| T08 | HIS-03, EXP-02 | Select only part of an old bucket | Chart labels the partial bucket. Report excludes outside samples and declares lost coverage. |
| T09 | HIS-04, PERF-07 | Simulate 10 days at 128, 256 and 512 MiB | Oldest eligible records expire first. No orphans, duplicate intervals or silent budget overflow. |
| T10 | HIS-05, MET-03 | Pause, sleep, resume, then move system clock backward | New baselines, visible gaps, ordered segments and no false rate spike. |
| T11 | PRV-02, EXP-01–03 | Plant a unique executable name, path, address and secret in test inputs | Default report and logs contain none. Opted-in report includes only authorized basenames. |
| T12 | HIS-06, ARC-02 | Clear while the queue is full and an export preview is open | No discarded rows return. Preview invalidates. Recording remains off after restart. |
| T13 | CLI-01–03 | Run examples from README, invalid ranges, missing history and an existing destination | Help matches commands, JSON parses, exit codes match and existing content is preserved. |
| T14 | ARC-01, UI-07 | Launch twice, close to tray, reopen, quit, then sign in again | One writer. Explicit quit releases it. Sign-in launch occurs only when enabled. |
| T15 | ARC-05, PRV-01 | Interrupt migration and reopen under a standard account | Previous store recoverable, no elevation and no automatic reset. |
| T16 | UI-09–10 | Navigate all actions with keyboard, high contrast and 200% scaling | No hidden actions, trapped focus or chart-only information. |
| T17 | ARC-02, HIS-01 | Block writer for 45 seconds and separately kill during commit | Bounded memory, explicit dropped coverage and intact prior commits. |
| T18 | PRV-03, UI-08 | Disconnect network and complete J1–J3 | All core journeys work. No background app requests or listener. |
| T19 | INC-04, UI-05 | Replay parallel CPU and memory peaks with different leaders and an incomplete baseline | Independent incidents, correct peak attribution, insufficient baseline message. |
| T20 | UI-06, PRV-05 | Save invalid settings, force a write failure and rotate logs | Last valid values retained, privacy remains restrictive, logs within limit. |
| T21 | HIS-06, PRV-02 | Enable names, record, disable and select removal | Saved names disappear from history, caches and future reports. Previously exported files are untouched. |
| T22 | O1–O5, PERF-01–08 | Execute usability sessions, accuracy protocol and performance suite | Attach results to release candidate. Explain and resolve failed gates. |

### Required test assets

1. A small human-readable trace with exact expected states at each second, including the equality boundaries in T04 and T06.
2. A seeded generator for seven- and ten-day histories, process churn, dropped intervals and simultaneous resource peaks.
3. Golden JSON documents for a full report, a partial range, a redacted report, a failed command and a schema migration.
4. A Windows validation sheet recording counter source, hardware, privilege level, test steps, expected value, observed value and discrepancy.
5. A packaging test on a clean standard-user account, covering installation, upgrade, failed upgrade, uninstall and retained data.

## 13. Release checklist

### Engineering

- [ ] Build the CLI and desktop on clean Windows CI from committed lockfiles. Run formatting, linting, unit, integration and frontend checks.
- [ ] Pass T01–T22 and record O1–O5 evidence. Resolve data loss, privacy leaks, incorrect attribution and unexpected privilege requirements before shipping.
- [ ] Validate every README command against the packaged binary and replace planning language only for shipped features.
- [ ] Document supported Windows builds, known unavailable sensors, performance results and any approved scope changes.
- [ ] Confirm clean installation and upgrade without administrator privileges on the supported configuration. Explain any missing desktop runtime dependency before installation.
- [ ] Verify that uninstall removes startup registration and binaries. Offer a separate, explicit choice to remove local data and preserve exported files.

### Distribution and support

- [ ] Decide project name, license, redistribution rights, dependency notices and private vulnerability reporting route.
- [ ] Produce an x64 per-user installer and standalone CLI archive. Publish version, checksums, build revision and signing status. Clearly identify unsigned previews.
- [ ] Test rollback with a prior compatible database copy. Never open a newer store for writing from an older executable.
- [ ] Publish release notes, known issues, recovery steps, data locations and a redacted issue template.
- [ ] Confirm the build contains no sample personal history, secrets, debug dumps or automatic outbound reporting.

A failed gate requires a fix or a documented, reviewed revision to the proposed scope before release. Never mark a failed measurement as passed.

## 14. Delivery plan and future work

### Implementation milestones

| Milestone | Deliverable | Exit evidence |
| --- | --- | --- |
| A · Live desktop and collector | Cargo workspace, fixture clock, live Overview with normalized CPU and memory, `status --json` | Controlled workload and fixture arithmetic agree with section 5 |
| B · Process attribution | Stable identity, process sorting, disk/network capabilities | PID reuse, permission and counter-reset tests pass |
| C · Time Machine | SQLite recording, read-only queries, compaction and gaps | Replay a completed spike after restart and both retention transitions |
| D · Incident engine | Sustained rules, explanations and redacted CLI export | Deterministic boundary tests and redaction fixtures pass |
| E · Desktop | Setup, tray, charts, timeline, alerts and settings | Complete J1–J4 with a standard account and no network |
| F · Release candidate | Installer, usability sessions, benchmark report and documentation | Section 13 completed |

### Suggested first pull requests

1. **Workspace and CI.** Establish package names, a Windows build and the README verification commands.
2. **Snapshot contract.** Add unit types, quality codes, clock abstraction, JSON fixtures and schema tests.
3. **CPU and memory collector.** Implement the first two reads, warmup behavior and reference comparisons.
4. **CLI snapshot.** Ship `status` and `status --json` in a development build with deterministic error codes.
5. **Live Overview.** Show measurements, gaps and pause behavior in Tauri.
6. **Process identity.** Add a PID-reuse fixture and working-set sorting before retaining any process information.
7. **Recorder prototype.** Demonstrate the smallest complete investigation using a recorded spike and a read-only history query.

### Expansion backlog

| Priority | Candidate | Value and prerequisite |
| --- | --- | --- |
| P1 | GPU load, VRAM, thermal and battery providers | Publish a hardware support matrix. Verify readings on real supported and unsupported devices. |
| P1 | Event correlation and incident bookmarks | Link local crash events to selected windows. Define a separate bounded retention policy for saved incidents. |
| P1 | Before/after performance comparisons | Compare equivalent workloads with matched time windows, settings and coverage. |
| P1 | Terminal dashboard and longer history | Reuse read APIs, then measure the cost of 30-day summaries. |
| P1 | Storage diagnostics and battery trends | Require validated device mappings and careful uncertainty wording. |
| P2 | Automation and process controls | Separate read access from actions. Define previews, permissions, confirmations, rollback and audit history first. |
| P2 | MemoryCore integration | Offer opt-in storage of reviewed incident summaries and user-confirmed fixes. Require deletion propagation and independent offline operation. |
| P2 | Authorized remote agents | Separate product review covering enrollment, authentication, transport, consent and revocation before exposing any listener. |
| P2 | Plugins, overlays and other operating systems | Define isolation, capability restrictions, compatibility tests and per-platform metric semantics before promising parity. |

### Risks and decisions to revisit

| Risk or decision | Working position | Decision point |
| --- | --- | --- |
| Counter definitions differ between providers | Validate one source per metric and expose unavailable readings | Before B closes |
| Historical identifiers expose application use | Default names off. Test if aliases provide enough value. | During J2 usability testing |
| Recording creates high disk churn | Batch writes and benchmark real index and journal sizes | Before C closes |
| Desktop runtime dominates memory | Measure the entire process tree and release hidden UI resources | Before E closes |
| Name conflicts or unclear licensing | Keep Sentinel provisional and avoid publishing unlicensed builds | Before public distribution |
| Scope grows faster than the recorder | Gate all additional providers and integrations on reliable replay | After F |

The first meaningful demo is a short workload that has already finished. Close the workload, reopen Sentinel, select the spike and identify the recorded contributor. If the evidence is incomplete, the interface must say exactly what is missing.
