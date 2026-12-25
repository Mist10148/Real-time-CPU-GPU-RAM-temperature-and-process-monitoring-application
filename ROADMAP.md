# Delivery checklist

Work in order within P0. Each box is independently reviewable. A phase closes only after its tests pass and [completion rules](CONTRIBUTING.md) hold. Complexity reflects integration uncertainty. PRD letters remain release gates. [Feature IDs](FEATURES.md) describe the full target, including unfinished capabilities.

## 0 · Product contract · medium

- [x] Adopt supplied specifications and reconcile milestone A.
- [x] Inventory capabilities, risks and provider restrictions.
- [x] Validate the document links, examples and traceability.

## 1 · Windows foundation · medium

Requires phase 0. A clean checkout must reproduce both builds without global JavaScript tooling.

- [x] Create the Cargo workspace and lock resolution.
- [x] Pin UI and Tauri tooling with an npm lockfile.
- [x] Define Windows CI checks and exercise them locally.
- [ ] Verify hosted CI on a clean runner.

## 2 · Live desktop and CLI · A · high

Requires 1. Guard against zero baselines, false spikes and WebView overhead.

- [x] APP-01 Define nullable measurements and fixture arithmetic.
- [x] CPU-01 Read native CPU time with reset and warmup handling.
- [x] RAM-01–03 Report total, available and used physical memory.
- [x] APP-06 Print status in human and JSON modes. Test argument errors.
- [x] APP-02 Expose bounded readings to one local desktop window.
- [x] OV-01 Plot CPU and memory against the same 60 seconds.
- [x] APP-08 Provide keyboard inspection and equivalent text.
- [x] APP-09 Pause sampling and reset on resume.
- [x] UI-01–03 Apply light, dark and system themes.
- [ ] Test stale, denied, compact layout and 200% scaling.
- [ ] Compare reference counters during controlled load per PRD `11.

## 3 · Process and I/O attribution · B · high

Requires A contracts. Inaccessible processes must leave totals usable.

- [x] PS-01 Capture PID, creation time and working set under limited rights.
- [x] CPU-15 Normalize process deltas and test recycled PIDs.
- [x] PS-02–04 Implement search, stable sorting and exited selection.
- [x] Add processes CLI with limit and structured errors.
- [x] DSK-01–02 Refresh fixed volume capacity independently.
- [ ] DSK-03 Test physical disk counters against controlled I/O.
- [x] NET-01 Filter active hardware adapters and test resets and adapter changes.
- [ ] Verify partial coverage and aggregate accuracy during hardware removal.
- [ ] Verify T02–03 and M01–M07 across supported hardware.

## 4 · Time Machine · C · high

Requires 3. Gate persistent writes on consent and ownership.

- [ ] Lock one recorder per user. Test second launch.
- [ ] Implement live-only setup and separate name consent.
- [ ] Version the SQLite schema and test interrupted migration.
- [ ] Assign aliases and retain separate CPU and memory leaders.
- [ ] Batch writes, mark overflow gaps and flush on quit.
- [ ] Roll raw data into 10-second buckets then minute summaries.
- [ ] Account for sidecars and evict oldest complete intervals.
- [ ] Implement generation-safe clear and remove-names operations.
- [ ] Query ranges read-only from CLI and paginate desktop results.
- [ ] TM-13–15 Synchronize cursor, zoom and jump to peak.
- [ ] Replay an exited contributor through restart and both rollups.

## 5 · Evidence and reports · D · high

Requires 4 for replay. Test rules independently before attaching storage.

- [x] DX-01 Model CPU activation, interruption and recovery.
- [x] DX-02 Verify memory thresholds and recovery boundaries.
- [ ] Verify separate notification cooldowns for simultaneous incidents.
- [ ] Explain baseline quality and attribution in the incident list.
- [ ] Add filtered incidents CLI and jump to affected interval.
- [ ] REP-01 Clip report ranges and generate fresh aliases.
- [ ] REP-13 Preview exact output, cancel and save without overwrite.
- [ ] Validate leak fixtures and partial coverage against T08 and T11.

## 6 · Integration and distribution · E/F · high

Requires 2–5. Permissions, recovery and installer behavior block release.

- [ ] APP-03 Validate and atomically persist sampling and privacy settings.
- [ ] APP-10 Add tray lifecycle, startup opt-in and explicit Quit.
- [ ] NT-01 Send opt-in native alerts without names.
- [ ] Run J1–J4 offline, T01–T22 and O1–O5.
- [ ] Benchmark all PERF targets including child processes and battery cost.
- [ ] Resolve license, private contact, name and signing decisions.
- [ ] APP-07 Build per-user installer and CLI archive. Test upgrade, uninstall and rollback.
- [ ] Publish evidence, screenshots, checksums and known limitations after review.

## Requirements traceability

| PRD | Feature | Owner | Phase | Observable result | Tests |
|---|---|---|---|---|---|
| MET-01–05, UI-02 | APP-01, CPU-01, RAM-03 | Windows + core | 2 | Time and null states survive IPC | T02, T10 |
| UI-01,09–10 | APP-02,08,09 | Desktop | 2,6 | Accessible live mode and gap text | T01, T16 |
| M02,04–07, UI-03 | PS-01, DSK-03, NET-01 | Windows | 3 | No reused identity or false delta | T02–03 |
| HIS-01–06, ARC-02–05 | APP-04,05 | Store | 4 | Atomic retention and deletion | T07–10, T12, T15, T17, T21 |
| UI-04, INC-01–04, UI-05 | TM-13, DX-01,02 | Core + desktop | 4,5 | Evidence survives exit and gaps interrupt timers | T04–07, T19 |
| CLI-01–03, EXP-01–03, UI-08 | APP-06, REP-01 | CLI + report | 2,5 | Bounded, redacted output | T08, T11, T13 |
| UI-06–07, ARC-01, PRV-01–05 | APP-03,10 | Desktop | 6 | Consent and single writer survive restart | T01, T11–12, T14–15, T18, T20–21 |
| PERF-01–08, O1–O5 | APP-07 | Release | 6 | Measured budgets and user outcomes | T22 |

## Expansion backlog

Each row is a separate research and implementation track. Split by catalog ID after its entry gate. Close only with evidence from the stated negative test and the catalog acceptance case.

| Phase and complexity | Entry | Ordered work | Failure test and exit |
|---|---|---|---|
| 7 P1 high | F | Probe adapters, map sensors, compare reference and record support | Disconnect hybrid device. No invented zero or merged IDs. |
| 8 P1 medium | F | Add inventory, developer sessions, TUI, personalization and probes separately | Refuse probes. Passive monitoring continues offline. |
| 9 P1 high | C, F | Bookmark incidents, budget longer history, compare workloads and fingerprint changes | Reject unmatched profiles. Separate retention never breaks budget. |
| 10 P2 high | F + review | Validate rules, preview effects, authorize actions and audit | Revoke mid-run. No stale grant executes. |
| 11 P2 high | Stable schemas | Version SDK, isolate guest, limit resources | Host survives timeout and denied I/O. |
| 12 P2 high | D + privacy review | Preview summaries, add optional providers then MemoryCore deletion | Remove consent. No more transfers or recall. |
| 13 P2 high | Identity review | Enroll devices, scope roles, aggregate and revoke | Revoked host cannot publish or read. |
| 14 P3 high | Provider parity | Evaluate trends, game sessions, ARM64, Linux and macOS separately | Publish uncertainty and per-platform fixture results before support. |
