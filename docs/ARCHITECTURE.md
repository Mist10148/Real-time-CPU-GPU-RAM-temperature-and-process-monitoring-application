# Runtime and storage design

The [workspace map](../README.md#proposed-workspace) defines package ownership. These are release contracts. [Progress](../ROADMAP.md) distinguishes prototypes.

## Snapshot path

```mermaid
sequenceDiagram
    participant W as Windows
    participant C as Rust sampler
    participant V as Desktop
    participant S as Recorder
    C->>W: Read counters under user token
    W-->>C: Totals or unavailable reason
    C->>C: Normalize against monotonic baseline
    V->>C: get_snapshot
    C-->>V: Latest immutable measurement
    opt Recording enabled
      C->>S: Filter identifiers and enqueue generation
      S->>S: Commit samples and incidents together
      V->>S: Query selected UTC interval
      S-->>V: Coverage, envelope and leaders
    end
```

The CLI can own a short independent sampler. A desktop sampler owns its baseline and session sequence. Keep the latest result under a short lock. Run native work off the render thread. Skip missed deadlines and reset after pause, clock reversal, counter decrease or excessive delay. Never enqueue duplicate redraws.

## IPC and configuration

Only the bundled main window can request data. Use [Tauri capabilities](https://v2.tauri.app/security/capabilities/) with no remote grants. The Rust side checks every value. Expose narrow commands, never a shell, query string interpreter or arbitrary path reader.

| Request | Input and result | Failure |
|---|---|---|
| get_snapshot | No input. Return latest status with session, sequence, UTC and typed measurements. | Initializing before first observation. Mark stale after two intervals. |
| pause / resume | Idempotent transitions. Stop polling sources and invalidate the previous rate baseline. | Preserve prior mode and explain retry. |
| list_processes | Bounded page, sort enum, optional name or PID | Reject unknown fields and cap results. Show restricted rows. |
| query_history / get_peak | Half-open UTC range up to seven days, metric enum, ≤2,000 points | Reject reversed bounds. Cancel obsolete request and return gaps. |
| preview_report / save_report | Frozen selection, redaction and short-lived token bound to current generation | Invalidate on deletion and refuse overwrite. |
| update_settings / clear_history | Validated values or confirmed scope under a single writer | Retain previous settings on failure. Fall back to live only on unreadable configuration. |

Proposed local settings example, independent of the report schema.

```json
{"version":1,"sampling_seconds":1,"record":false,"save_names":false,"budget_mib":512,"notifications":false,"startup":false,"theme":"system"}
```

Use PRD `4 ranges. Save through an adjacent private temporary file and atomic replacement. Apply privacy restrictions before queueing. Visibility and consent are independent. Retry transient collector errors next tick and avoid retry loops for denied sources.

## Time Machine

```mermaid
erDiagram
    SESSION ||--o{ SAMPLE : orders
    SAMPLE ||--o{ LEADER : ranks
    ALIAS ||--o{ LEADER : identifies
    BUCKET ||--o{ PEAK_LEADER : preserves
    ALIAS ||--o{ PEAK_LEADER : identifies
    SESSION ||--o{ GAP : explains
    SESSION ||--o{ INCIDENT : contains
```

Proposed core table. Use integer UTC milliseconds and retain monotonic durations separately. Keep a unique key for retries even if the wall clock repeats.

```sql
CREATE TABLE sample (
  session TEXT NOT NULL, seq INTEGER NOT NULL,
  utc_ms INTEGER NOT NULL, duration_ms INTEGER NOT NULL CHECK(duration_ms >= 0),
  metric TEXT NOT NULL, value REAL, quality TEXT NOT NULL,
  PRIMARY KEY(session,seq,metric),
  CHECK((quality='ok') = (value IS NOT NULL))
) WITHOUT ROWID;
CREATE INDEX sample_range ON sample(metric,utc_ms);
```

Store leader rank and value by sample key and resource. An alias maps to an optional basename. Keep boot context, PID and creation time in memory. A restarted recorder assigns new aliases. Never resolve history against live PIDs.

1. Verify schema version and recoverable backup before migration. Allow one writer and short readers. A newer or damaged database stays untouched. Explain recovery and keep live mode.
2. Bound uncommitted work to 30 seconds. Commit at least every five seconds. Overflow drops oldest pending rows, marks a gap and interrupts pending evidence. Flush on explicit quit.
3. Intersect each valid observation with UTC bucket boundaries. Accumulate `value × overlap`, valid duration, minimum, earliest maximum and that metric’s leaders. Divide only by valid duration. Exclude uncertain overlap after a clock reset and mark it.
4. Atomically replace complete raw intervals older than one hour with 10-second summaries and day-old summaries with minute buckets. Keep five leaders per resource raw and three per peak thereafter. Never combine old and replacement rows. Partial buckets cannot supply arbitrary clipped peaks.
5. At 1 Hz a full seven days contains 3,600 raw instants, 8,280 ten-second and 8,640 minute intervals. With seven series this is 143,640 metric rows before contributors. At 128 MiB the 75% target allows about 701 bytes per metric row including every index, leader and sidecar. This is a planning bound. Measure physical bytes under churn.
6. Before writes reserve transaction headroom. At 85% checkpoint, reclaim pages and evict oldest complete intervals toward 75%. Stop writes if unsafe. Test long readers, disk full and interrupted compaction. Clear by invalidating generations, draining stale work, deleting rows and verifying through a fresh reader.

## Rules and reports

```mermaid
stateDiagram-v2
    Idle --> Pending: high
    Pending --> Idle: below trigger or gap
    Pending --> Active: duration reached
    Active --> Recovering: below recovery
    Recovering --> Active: rebounds
    Recovering --> Idle: recovery confirmed
    Active --> Interrupted: gap
    Recovering --> Interrupted: gap
    Interrupted --> Idle: fresh baseline
```

Use [PRD thresholds](../PRD.md#7-incident-detection). Run one machine per resource. At t=0 start the pending clock and track leaders. At t=15 of sustained CPU pressure create one finding. Notification cooldown never suppresses evidence. Only compare against a preceding minute with ≥48 valid seconds.

The [CLI contract](../PRD.md#8-cli-and-reports) owns JSON examples, exit codes and ranges. Serialize a single redacted selection to preview and file. Stream large results from the same snapshot. Cancel on generation change, scrub partial output and never replace a destination. A user choosing a sync folder may disclose that file.
