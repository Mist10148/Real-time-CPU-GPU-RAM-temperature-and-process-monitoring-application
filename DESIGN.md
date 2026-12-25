# Sentinel desktop design

## Live workspace

A developer glances away from an editor during a build. The first glance should answer which resource is busy. A second look should reveal when it changed. Use the alignment of a timetable with one shared time column across all readings. The selected instant moves through both plots. Never smooth through a missing observation.

```text
Sentinel        Overview                      Live only    Pause
                ─────────────────────────────────────────────────
Overview        Resource activity                      Last 60 s
Processes       CPU          0 ────────────┬───────────────── now
                34.2%               ╱╲     │    ╱╲
                Memory                     │
                61.7%         ─────────────┼─────────────
                                           14:35:10
                Sample time                 CPU       Memory used
Settings        14:35:10                   34.2%         9.87 GiB
                ─────────────────────────────────────────────────
                Last sample 14:35:10 UTC+08:00        1 s cadence
```

This wireframe describes the interaction. Display only working destinations. At 1280 × 800 use a 224 px rail, compact header, shared plot area and footer. Keep primary readings visible at 1280 × 720. Collapse to 60 px at smaller widths, then stack labels above plots. At 800 × 600 or high zoom allow vertical scrolling. Retain text names for icon controls.

## Tokens and components

| Role | Dark | Light |
|---|---|---|
| Canvas / rail | #0B0D10 / #101216 | #F7F8FA / #FFFFFF |
| Surface / divider | #15181D / #282D36 | #FFFFFF / #E2E5EA |
| Text / secondary | #F1F3F5 / #9CA3AF | #15171A / #606875 |
| CPU / memory | #60A5FA / #A78BFA | #2563EB / #6D28D9 |
| Healthy / warning / critical | #34D399 / #FBBF24 / #F87171 | #15803D / #92400E / #B91C1C |

Use local Inter or Segoe UI Variable, tabular numbers, Lucide line icons and a 4 px grid. Set body at 13–14 px, sections 16–18, headings 22–24 and readings 28–36. Use 1 px dividers, 6 px buttons and up to 10 px panel corners. Keep accent color for plots, selection and focus. Reserve amber and red for actionable conditions.

Use system theme by default with explicit light and dark choices. Check normal text at 4.5:1, essential graphics and controls at 3:1. Pair state with labels. Provide visible focus, high contrast system colors and text equivalents. Avoid animated chart interpolation. Keep hover transitions under 200 ms and remove with reduced motion.

## Interaction contracts

- **Overview** shares a fixed 0–100% scale across CPU and RAM. Right align current values in time. Give lines exact points, no extrapolation. Show units, timestamp and quality even with only one sample. Arrow keys inspect adjacent samples. Escape returns to live.
- **Processes** starts sorted by usage. Keep the selected process instance across refresh. Distinguish an exited selection from restricted data and a filter with no matches. Offer clear filter.
- **Time Machine** opens at the selected incident. Select 15m, 1h, 24h, 7d or custom. A common cursor moves chart, evidence table and contributor list. Show mean and peak separately with actual coverage. Explain expired history and link to recording settings.
- **Incidents** shows newest first. Filter by time and resource. Show threshold, recovery, evidence and suggested next check. A gap interrupts the finding. Never infer a cause.
- **Settings** separates cadence, history, privacy, storage, startup and alerts. Preview eviction, confirm deletion and keep errors beside their fields. Failed saving leaves the last valid preference.
- **Reports** previews a frozen redacted selection. Cancel returns focus. Success shows destination. On write failure retain selection for retry unless privacy settings changed.
- **Tray** shows state and Open, Pause or Resume, Quit. Closing live only exits. Explain tray behavior before hiding an active recorder.

## Keyboard and state

Target shortcuts are Ctrl+1–4 for Overview through Incidents, Ctrl+F for search, Ctrl+B for rail, Ctrl+, for settings, Ctrl+Shift+E for export, F11 for fullscreen and later Ctrl+K for commands. Never intercept editing keys. Escape closes the innermost transient surface. Restore focus to its trigger. Announce transitions and errors once, never every tick.

```mermaid
flowchart LR
    Setup -->|Default or dismiss| Live
    Setup -->|Explicit consent| Recording
    Recording -->|Storage failure| LiveWithWarning
    Recording --> History --> Incident --> Preview
    Preview -->|Confirm destination| Saved
    History -->|Return to live| Recording
```

Capture actual screenshots from a clean synthetic session for light, dark, compact, gap and report preview before distribution. Omit personal processes and paths. Verify every capture against the build revision.
