# Feature catalog

Stable IDs are permanent. Group descriptions supply the purpose, input, expected output and acceptance test for each member. Test each item against its named quantity or action. Phase numbers link to [tasks, dependencies and test cases](ROADMAP.md). Rows start planned. Partial builds and completed subsets are tracked by ID in the roadmap.

## Shared constraints

- Phases 2–6 target v0.1 P0. Require Windows 11 x64 and a standard account. Work locally, keep live data volatile and require separate consent for recording, names and export. Use PRD M01–M07 and T01–T22.
- Phases 7–9 are P1 candidates after v0.1. Validate provider availability and accuracy per [hardware matrix](docs/RESEARCH.md). These are conditional on hardware, permissions and driver support. For every unavailable quantity show a reason and null. Test supported, absent and access-denied inputs separately.
- Phases 10–13 are P2 proposals requiring new [security boundaries](docs/EXTENSIONS.md). Default to no authority, persistence or egress. Test denial, cancellation and revocation. Phase 14 is P3 feasibility work with no release promise.
- Stage dependencies apply to each row. Historical readings additionally require phase 4, findings require phase 5, and hardware-dependent analysis requires the corresponding provider. Later work cannot relax the original privacy defaults.

## System Time Machine

Investigate a completed slowdown. Query retained samples by UTC interval and show coverage and peak contributor. A one-second peak survives both rollups.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| TM-01 | Historical CPU utilization | 4 | SQLite history |
| TM-02 | Historical GPU utilization | 7 | sensor providers |
| TM-03 | Historical RAM usage | 4 | SQLite history |
| TM-04 | Historical disk activity | 4 | SQLite history |
| TM-05 | Historical network activity | 4 | SQLite history |
| TM-06 | Historical temperature readings | 7 | sensor providers |
| TM-07 | Historical power consumption where supported | 7 | sensor providers |
| TM-08 | Historical process resource consumption | 4 | SQLite history |
| TM-09 | Historical system events | 9 | comparison engine |
| TM-10 | Process start and termination observations | 9 | comparison engine |
| TM-11 | Timeline navigation | 4 | SQLite history |
| TM-12 | Interactive timeline scrubbing | 4 | SQLite history |
| TM-13 | Zoomable charts | 4 | SQLite history |
| TM-14 | Synchronized chart cursors | 4 | SQLite history |
| TM-15 | Jump to performance spikes | 4 | SQLite history |
| TM-16 | Incident bookmarks | 9 | comparison engine |
| TM-17 | Custom date and time ranges | 4 | SQLite history |
| TM-18 | Historical process attribution | 4 | SQLite history |
| TM-19 | Before-and-after comparisons | 9 | comparison engine |
| TM-20 | Historical system snapshots | 9 | comparison engine |
| TM-21 | Data gap visualization | 4 | SQLite history |
| TM-22 | Recording quality indicators | 4 | SQLite history |
| TM-23 | Historical diagnostic reports | 5 | rules and reports |
| TM-24 | Timeline export | 5 | rules and reports |
| TM-25 | Automatic data downsampling | 4 | SQLite history |
| TM-26 | Configurable retention policies | 4 | SQLite history |
| TM-27 | Storage usage limits | 4 | SQLite history |
| TM-28 | Optional incident preservation | 9 | comparison engine |

## Intelligent Diagnostics Engine

Explain pressure. Feed valid timed observations into independent rules. A gap resets pending timers and every finding links to measured evidence.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| DX-01 | High CPU utilization detection | 5 | rules and reports |
| DX-02 | High RAM utilization detection | 5 | rules and reports |
| DX-03 | Possible memory leak detection | 9 | comparison engine |
| DX-04 | Resource contention detection | 9 | comparison engine |
| DX-05 | Thermal throttling detection | 9 | comparison engine |
| DX-06 | Overheating warnings | 9 | comparison engine |
| DX-07 | Excessive disk utilization | 9 | comparison engine |
| DX-08 | Low storage warnings | 9 | comparison engine |
| DX-09 | Abnormal background activity | 9 | comparison engine |
| DX-10 | Network utilization anomalies | 9 | comparison engine |
| DX-11 | Application responsiveness issues | 9 | comparison engine |
| DX-12 | Startup performance issues | 9 | comparison engine |
| DX-13 | Repeated application crashes | 9 | comparison engine |
| DX-14 | Driver-related event correlation | 9 | comparison engine |
| DX-15 | Hardware health warnings | 9 | comparison engine |
| DX-16 | Possible performance bottlenecks | 9 | comparison engine |
| DX-17 | Battery degradation detection | 9 | comparison engine |
| DX-18 | Excessive power consumption | 9 | comparison engine |
| DX-19 | Performance regression detection | 9 | comparison engine |
| DX-20 | Abnormal resource growth | 9 | comparison engine |

## System Fingerprint

Compare configurations from explicitly selected inventories. A changed field appears once in a local diff and excluded software names never appear.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| FP-01 | Operating system version | 9 | comparison engine |
| FP-02 | Installed hardware | 9 | comparison engine |
| FP-03 | CPU and GPU configuration | 9 | comparison engine |
| FP-04 | RAM configuration | 9 | comparison engine |
| FP-05 | Storage configuration | 9 | comparison engine |
| FP-06 | Driver versions | 9 | comparison engine |
| FP-07 | Installed applications | 9 | comparison engine |
| FP-08 | Startup applications | 9 | comparison engine |
| FP-09 | Running services | 9 | comparison engine |
| FP-10 | Power plans | 9 | comparison engine |
| FP-11 | Relevant system settings | 9 | comparison engine |
| FP-12 | Available hardware sensors | 9 | comparison engine |
| FP-13 | Performance baselines | 9 | comparison engine |

## Performance Regression Detection

Assess a change using matched workloads. Display the median difference or reject incomparable settings.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| RG-01 | Windows updates | 9 | comparison engine |
| RG-02 | Driver updates | 9 | comparison engine |
| RG-03 | Software installations | 9 | comparison engine |
| RG-04 | Hardware upgrades | 9 | comparison engine |
| RG-05 | Configuration changes | 9 | comparison engine |
| RG-06 | Development environment changes | 9 | comparison engine |
| RG-07 | Application updates | 9 | comparison engine |

## Predictive Health Monitoring

Describe trends across covered days. Sparse histories return insufficient evidence and never predict a failure date.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| PH-01 | Long-term temperature increases | 14 | research lab |
| PH-02 | Battery capacity degradation | 14 | research lab |
| PH-03 | Storage health deterioration | 14 | research lab |
| PH-04 | Increasing memory consumption | 14 | research lab |
| PH-05 | Persistent abnormal resource usage | 14 | research lab |
| PH-06 | Declining application performance | 14 | research lab |
| PH-07 | Developing hardware problems | 14 | research lab |

## Automation Engine

Preview a rule against a fixture. A dry run lists matches and effects without writing to the system. Reject missing grants.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| AU-01 | Condition-based rules | 10 | action broker |
| AU-02 | Threshold-based rules | 10 | action broker |
| AU-03 | Time-based rules | 10 | action broker |
| AU-04 | Multi-condition rules | 10 | action broker |
| AU-05 | Rule cooldowns | 10 | action broker |
| AU-06 | Rule execution history | 10 | action broker |
| AU-07 | Notifications | 10 | action broker |
| AU-08 | Diagnostic snapshot creation | 10 | action broker |
| AU-09 | Automatic report generation | 10 | action broker |
| AU-10 | Monitoring profile switching | 10 | action broker |
| AU-11 | Approved application management actions | 10 | action broker |
| AU-12 | Visual rule builder | 10 | action broker |
| AU-13 | TOML or another appropriate configuration format | 10 | action broker |
| AU-14 | Rule import and export | 10 | action broker |
| AU-15 | Rule validation | 10 | action broker |
| AU-16 | Dry-run mode | 10 | action broker |
| AU-17 | Permission management | 10 | action broker |
| AU-18 | Audit logs | 10 | action broker |
| AU-19 | Rollback where feasible | 10 | action broker |

## Sentinel Mesh

Review enrolled hosts through authorized summaries. A revoked device loses access and offline devices show the last observation.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| MS-01 | Device enrollment | 13 | enrolled devices |
| MS-02 | Secure device authentication | 13 | enrolled devices |
| MS-03 | Device groups | 13 | enrolled devices |
| MS-04 | Centralized dashboard | 13 | enrolled devices |
| MS-05 | Remote telemetry | 13 | enrolled devices |
| MS-06 | Device health summaries | 13 | enrolled devices |
| MS-07 | Alert aggregation | 13 | enrolled devices |
| MS-08 | Device availability monitoring | 13 | enrolled devices |
| MS-09 | Permission management | 13 | enrolled devices |
| MS-10 | Device revocation | 13 | enrolled devices |

## System Overview

Locate load at a glance from current snapshots. Match units against the CLI and label the time of the last valid reading.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| OV-01 | Real-time system dashboard | 2 | live sampler |
| OV-02 | System health summary | 7 | sensor providers |
| OV-03 | CPU utilization | 2 | live sampler |
| OV-04 | GPU utilization | 7 | sensor providers |
| OV-05 | RAM utilization | 2 | live sampler |
| OV-06 | Storage utilization | 3 | process and device providers |
| OV-07 | Network activity | 3 | process and device providers |
| OV-08 | Temperature overview | 7 | sensor providers |
| OV-09 | Battery status | 7 | sensor providers |
| OV-10 | Power consumption | 7 | sensor providers |
| OV-11 | System uptime | 3 | process and device providers |
| OV-12 | Active processes | 3 | process and device providers |
| OV-13 | Top resource-consuming applications | 3 | process and device providers |
| OV-14 | Recent incidents | 5 | rules and reports |
| OV-15 | Active warnings | 5 | rules and reports |
| OV-16 | Historical trends | 4 | SQLite history |
| OV-17 | Customizable widgets | 8 | local tools |
| OV-18 | Configurable dashboard layouts | 8 | local tools |
| OV-19 | Quick actions | 8 | local tools |
| OV-20 | Hardware availability indicators | 2 | live sampler |

## CPU Monitoring

Distinguish total and local processor activity. Match the relevant clock or topology source. A busy logical core on eight gives 12.5% total.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| CPU-01 | Total CPU utilization | 2 | live sampler |
| CPU-02 | Per-core utilization | 7 | sensor providers |
| CPU-03 | Per-thread utilization | 7 | sensor providers |
| CPU-04 | Clock speeds | 7 | sensor providers |
| CPU-05 | Base frequency | 7 | sensor providers |
| CPU-06 | Boost frequency | 7 | sensor providers |
| CPU-07 | CPU temperatures | 7 | sensor providers |
| CPU-08 | CPU power consumption | 7 | sensor providers |
| CPU-09 | Cache information | 7 | sensor providers |
| CPU-10 | Physical and logical core information | 7 | sensor providers |
| CPU-11 | CPU architecture | 7 | sensor providers |
| CPU-12 | Instruction set capabilities | 7 | sensor providers |
| CPU-13 | Thermal throttling indicators | 7 | sensor providers |
| CPU-14 | CPU load history | 4 | SQLite history |
| CPU-15 | Process-level CPU consumption | 3 | process and device providers |

## GPU Monitoring

Attribute graphics load per adapter using driver domains. Match the vendor reading on the same device and omit unsupported domains.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| GPU-01 | GPU utilization | 7 | sensor providers |
| GPU-02 | GPU engine utilization | 7 | sensor providers |
| GPU-03 | Dedicated VRAM | 7 | sensor providers |
| GPU-04 | Shared GPU memory | 7 | sensor providers |
| GPU-05 | GPU temperature | 7 | sensor providers |
| GPU-06 | Hotspot temperature | 7 | sensor providers |
| GPU-07 | GPU clock speed | 7 | sensor providers |
| GPU-08 | Memory clock speed | 7 | sensor providers |
| GPU-09 | Fan speed | 7 | sensor providers |
| GPU-10 | GPU power consumption | 7 | sensor providers |
| GPU-11 | Power limits | 7 | sensor providers |
| GPU-12 | GPU driver information | 7 | sensor providers |
| GPU-13 | Multiple GPU support | 7 | sensor providers |
| GPU-14 | Integrated GPU support | 7 | sensor providers |
| GPU-15 | Dedicated GPU support | 7 | sensor providers |
| GPU-16 | GPU process attribution | 7 | sensor providers |
| GPU-17 | Historical GPU performance | 7 | sensor providers |

## Memory Monitoring

Separate physical pressure from process residency. Check byte counts against the matching source. Shared pages never inflate system totals.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| RAM-01 | Total physical memory | 2 | live sampler |
| RAM-02 | Available memory | 2 | live sampler |
| RAM-03 | Used memory | 2 | live sampler |
| RAM-04 | Cached memory | 7 | sensor providers |
| RAM-05 | Committed memory | 7 | sensor providers |
| RAM-06 | Virtual memory | 7 | sensor providers |
| RAM-07 | Page file usage | 7 | sensor providers |
| RAM-08 | Memory pressure | 5 | rules and reports |
| RAM-09 | Memory speed | 7 | sensor providers |
| RAM-10 | Memory configuration | 7 | sensor providers |
| RAM-11 | Individual memory modules | 7 | sensor providers |
| RAM-12 | Process working sets | 3 | process and device providers |
| RAM-13 | Private memory usage | 7 | sensor providers |
| RAM-14 | Historical memory consumption | 4 | SQLite history |
| RAM-15 | Possible memory leak detection | 9 | comparison engine |

## Storage Monitoring

Inspect capacity or I/O using stable volume and device mappings. Removal produces a gap. File scans require an explicit folder and skip inaccessible paths.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| DSK-01 | Drive capacity | 3 | process and device providers |
| DSK-02 | Used and available storage | 3 | process and device providers |
| DSK-03 | Read and write speeds | 3 | process and device providers |
| DSK-04 | Disk active time | 7 | sensor providers |
| DSK-05 | Disk queue information | 7 | sensor providers |
| DSK-06 | Drive temperature | 7 | sensor providers |
| DSK-07 | SMART information | 7 | sensor providers |
| DSK-08 | SSD health | 7 | sensor providers |
| DSK-09 | Drive model and firmware | 7 | sensor providers |
| DSK-10 | Storage lifespan indicators | 7 | sensor providers |
| DSK-11 | Partition information | 7 | sensor providers |
| DSK-12 | File system information | 7 | sensor providers |
| DSK-13 | Storage usage visualization | 7 | sensor providers |
| DSK-14 | Large file discovery | 8 | local tools |
| DSK-15 | Duplicate file detection | 8 | local tools |
| DSK-16 | Storage growth analysis | 9 | comparison engine |
| DSK-17 | Historical disk activity | 4 | SQLite history |

## Network Monitoring

Explain traffic from interface counter deltas. Exclude loopback and reset on replacement. Probes require an explicit destination and consent.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| NET-01 | Upload and download speeds | 3 | process and device providers |
| NET-02 | Network adapter information | 8 | local tools |
| NET-03 | Interface statistics | 3 | process and device providers |
| NET-04 | Connection status | 8 | local tools |
| NET-05 | Local connection information | 8 | local tools |
| NET-06 | Per-application bandwidth where feasible | 8 | local tools |
| NET-07 | Local port inspection | 8 | local tools |
| NET-08 | Historical bandwidth consumption | 4 | SQLite history |
| NET-09 | Daily, weekly and monthly usage | 8 | local tools |
| NET-10 | Latency monitoring through opt-in probes | 8 | local tools |
| NET-11 | Jitter measurement | 8 | local tools |
| NET-12 | Packet loss measurement | 8 | local tools |
| NET-13 | Connection stability | 8 | local tools |
| NET-14 | Network outage history | 8 | local tools |
| NET-15 | Data usage limits | 8 | local tools |
| NET-16 | Configurable network alerts | 8 | local tools |

## Battery and Power Monitoring

Plan mobile use from power status and reported capacity. Show unknown estimates on mains-only hosts or invalid denominators.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| BAT-01 | Battery percentage | 7 | sensor providers |
| BAT-02 | Charging status | 7 | sensor providers |
| BAT-03 | Charging rate | 7 | sensor providers |
| BAT-04 | Discharging rate | 7 | sensor providers |
| BAT-05 | Battery health | 7 | sensor providers |
| BAT-06 | Design capacity | 7 | sensor providers |
| BAT-07 | Full charge capacity | 7 | sensor providers |
| BAT-08 | Cycle count where supported | 7 | sensor providers |
| BAT-09 | Estimated runtime | 7 | sensor providers |
| BAT-10 | Battery wear | 7 | sensor providers |
| BAT-11 | Battery temperature where supported | 7 | sensor providers |
| BAT-12 | Battery degradation history | 7 | sensor providers |
| BAT-13 | Power plan information | 7 | sensor providers |
| BAT-14 | Available power consumption measurements | 7 | sensor providers |
| BAT-15 | Energy usage trends | 7 | sensor providers |

## Thermal and Hardware Monitoring

Inspect a named sensor or device. Compare units with its provider. Disconnecting removes the value and stops its alerts.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| HW-01 | CPU temperature | 7 | sensor providers |
| HW-02 | GPU temperature | 7 | sensor providers |
| HW-03 | Motherboard temperature | 7 | sensor providers |
| HW-04 | Storage temperature | 7 | sensor providers |
| HW-05 | Supported sensor readings | 7 | sensor providers |
| HW-06 | Fan speeds | 7 | sensor providers |
| HW-07 | Supported voltage readings | 7 | sensor providers |
| HW-08 | Thermal history | 7 | sensor providers |
| HW-09 | Thermal throttling indicators | 7 | sensor providers |
| HW-10 | Overheating alerts | 7 | sensor providers |
| HW-11 | Custom thermal thresholds | 7 | sensor providers |
| HW-12 | Hardware specifications | 7 | sensor providers |
| HW-13 | Connected device information | 7 | sensor providers |
| HW-14 | BIOS and firmware information | 7 | sensor providers |

## Process Management

Identify resource owners from process samples. PID reuse creates a new instance. Any action rechecks creation time and authorization.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| PS-01 | Process list | 3 | process and device providers |
| PS-02 | Process search | 3 | process and device providers |
| PS-03 | Process filtering | 3 | process and device providers |
| PS-04 | Process sorting | 3 | process and device providers |
| PS-05 | Parent-child process tree | 8 | local tools |
| PS-06 | Process details | 8 | local tools |
| PS-07 | Resource usage history | 4 | SQLite history |
| PS-08 | Process uptime | 8 | local tools |
| PS-09 | Process state | 8 | local tools |
| PS-10 | Process resource consumption | 3 | process and device providers |
| PS-11 | Executable metadata | 8 | local tools |
| PS-12 | Process comparison | 8 | local tools |
| PS-13 | Process termination with confirmation | 10 | action broker |
| PS-14 | Process priority management | 10 | action broker |
| PS-15 | CPU affinity management where supported | 10 | action broker |
| PS-16 | Process watchlists | 8 | local tools |
| PS-17 | Application resource limits where feasible | 10 | action broker |

## System Management

Inspect OS inventory or events on demand. Restricted items stay marked. A denied management request leaves state unchanged.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| SYS-01 | Startup application management | 10 | action broker |
| SYS-02 | Windows service inspection | 8 | local tools |
| SYS-03 | Authorized service management | 10 | action broker |
| SYS-04 | Installed application inventory | 8 | local tools |
| SYS-05 | Driver information | 8 | local tools |
| SYS-06 | Windows event viewer | 8 | local tools |
| SYS-07 | System information | 8 | local tools |
| SYS-08 | Boot performance analysis | 9 | comparison engine |
| SYS-09 | Shutdown history | 9 | comparison engine |
| SYS-10 | System crash history | 9 | comparison engine |
| SYS-11 | Application crash history | 9 | comparison engine |
| SYS-12 | System configuration snapshots | 9 | comparison engine |
| SYS-13 | Power profile management | 10 | action broker |

## Developer Tools

Relate a developer-selected service or build to measured usage. Compare start and stop with a known workload. Exclude arguments and environment secrets.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| DEV-01 | Local port inspector | 8 | local tools |
| DEV-02 | Applications occupying ports | 8 | local tools |
| DEV-03 | Development server monitoring | 8 | local tools |
| DEV-04 | Background service monitoring | 8 | local tools |
| DEV-05 | Process profiling | 8 | local tools |
| DEV-06 | Application resource tracking | 8 | local tools |
| DEV-07 | Compilation performance monitoring | 8 | local tools |
| DEV-08 | Build duration tracking | 8 | local tools |
| DEV-09 | Rust Cargo build monitoring | 8 | local tools |
| DEV-10 | Development workload comparison | 8 | local tools |
| DEV-11 | Log viewer | 8 | local tools |
| DEV-12 | Log filtering | 8 | local tools |
| DEV-13 | Application performance history | 8 | local tools |
| DEV-14 | Benchmarking tools | 8 | local tools |
| DEV-15 | Docker monitoring | 8 | local tools |
| DEV-16 | WSL monitoring | 8 | local tools |
| DEV-17 | Development environment snapshots | 8 | local tools |
| DEV-18 | Local telemetry API | 8 | local tools |
| DEV-19 | CLI utilities | 2 | live sampler |
| DEV-20 | Machine-readable JSON output | 2 | live sampler |
| DEV-21 | Plugin development SDK | 11 | plugin host |

## Benchmarking

Compare repeatable trials with identical parameters. Report duration and variation. Cancellation stops workers and removes temporary files.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| BM-01 | CPU benchmark | 9 | comparison engine |
| BM-02 | Memory benchmark | 9 | comparison engine |
| BM-03 | Storage benchmark | 9 | comparison engine |
| BM-04 | GPU benchmark where feasible | 9 | comparison engine |
| BM-05 | Controlled workload testing | 9 | comparison engine |
| BM-06 | Configurable benchmark duration | 9 | comparison engine |
| BM-07 | Benchmark history | 9 | comparison engine |
| BM-08 | Before-and-after comparisons | 9 | comparison engine |
| BM-09 | Hardware-specific benchmark profiles | 9 | comparison engine |
| BM-10 | Performance regression detection | 9 | comparison engine |
| BM-11 | Exportable benchmark results | 9 | comparison engine |

## Reports and Exports

Share selected evidence. Serialize only the previewed interval. Scan default output for planted names and reject existing files.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| REP-01 | JSON reports | 5 | rules and reports |
| REP-02 | CSV exports | 9 | comparison engine |
| REP-03 | HTML diagnostic reports | 9 | comparison engine |
| REP-04 | PDF reports | 9 | comparison engine |
| REP-05 | System information reports | 9 | comparison engine |
| REP-06 | Hardware inventory reports | 9 | comparison engine |
| REP-07 | Incident reports | 5 | rules and reports |
| REP-08 | Comparative performance reports | 9 | comparison engine |
| REP-09 | Historical telemetry exports | 5 | rules and reports |
| REP-10 | Scheduled report generation | 9 | comparison engine |
| REP-11 | Custom reporting periods | 5 | rules and reports |
| REP-12 | Privacy redaction | 5 | rules and reports |
| REP-13 | Report preview | 5 | rules and reports |
| REP-14 | Shareable diagnostic packages | 9 | comparison engine |

## Notifications

Notify on a confirmed transition. Replay two triggers within cooldown and observe two incidents with at most one notification.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| NT-01 | Native Windows notifications | 6 | Windows integration |
| NT-02 | In-application notification center | 8 | local tools |
| NT-03 | Configurable severity levels | 8 | local tools |
| NT-04 | Custom thresholds | 5 | rules and reports |
| NT-05 | Notification cooldowns | 5 | rules and reports |
| NT-06 | Notification history | 8 | local tools |
| NT-07 | Quiet hours | 8 | local tools |
| NT-08 | Do Not Disturb mode | 8 | local tools |
| NT-09 | Per-module notification settings | 8 | local tools |
| NT-10 | Notification grouping | 8 | local tools |
| NT-11 | Incident acknowledgment | 8 | local tools |
| NT-12 | Notification actions | 8 | local tools |

## Personalization

Adapt the local workspace to display preferences. Verify keyboard reachability, 200% scaling, contrast and valid defaults after bad input.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| UI-01 | Dark theme | 2 | live sampler |
| UI-02 | Light theme | 2 | live sampler |
| UI-03 | System theme | 2 | live sampler |
| UI-04 | Custom themes | 8 | local tools |
| UI-05 | Custom accent colors | 8 | local tools |
| UI-06 | Hardware-specific chart colors | 2 | live sampler |
| UI-07 | Customizable dashboard | 8 | local tools |
| UI-08 | Drag-and-drop widgets | 8 | local tools |
| UI-09 | Resizable panels | 8 | local tools |
| UI-10 | Multiple dashboard layouts | 8 | local tools |
| UI-11 | Workspace profiles | 8 | local tools |
| UI-12 | Compact mode | 2 | live sampler |
| UI-13 | Comfortable mode | 8 | local tools |
| UI-14 | Dense mode | 8 | local tools |
| UI-15 | Always-on-top mode | 8 | local tools |
| UI-16 | Mini floating monitor | 8 | local tools |
| UI-17 | Desktop widgets | 8 | local tools |
| UI-18 | System tray integration | 6 | Windows integration |
| UI-19 | Custom refresh intervals | 6 | Windows integration |
| UI-20 | Custom keyboard shortcuts | 8 | local tools |
| UI-21 | Global command palette | 8 | local tools |
| UI-22 | Configurable sidebar | 8 | local tools |
| UI-23 | Import and export settings | 8 | local tools |
| UI-24 | Reduced motion support | 2 | live sampler |
| UI-25 | Accessibility preferences | 2 | live sampler |
| UI-26 | Internationalization-ready architecture | 2 | live sampler |

## Gaming Features

Review an allowed session trace. Align frames with utilization and report missing capture. Unsupported titles disable capture.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| GM-01 | Optional gaming overlay | 14 | research lab |
| GM-02 | FPS monitoring where supported | 14 | research lab |
| GM-03 | Frame-time monitoring | 14 | research lab |
| GM-04 | GPU and CPU monitoring | 14 | research lab |
| GM-05 | VRAM and RAM usage | 14 | research lab |
| GM-06 | Session performance reports | 14 | research lab |
| GM-07 | Historical game performance | 14 | research lab |
| GM-08 | Gaming profiles | 14 | research lab |
| GM-09 | Performance comparison | 14 | research lab |
| GM-10 | Bottleneck investigation | 14 | research lab |

## Plugin system

Extend a versioned host contract. Run a fixture under a small resource grant. Reject incompatible manifests and stop over-budget guests.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| EXT-01 | Custom hardware collectors | 11 | plugin host |
| EXT-02 | Custom dashboard widgets | 11 | plugin host |
| EXT-03 | Custom diagnostics | 11 | plugin host |
| EXT-04 | Custom charts | 11 | plugin host |
| EXT-05 | Custom report formats | 11 | plugin host |
| EXT-06 | Third-party integrations | 11 | plugin host |
| EXT-07 | Custom themes | 11 | plugin host |
| EXT-08 | Automation extensions | 11 | plugin host |

## Optional intelligence

Explain reviewed summaries with explicit consent. Offline refusal leaves deterministic findings usable. Forgetting invalidates recall.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| AI-01 | Gemini summary | 12 | provider adapter |
| AI-02 | Ollama explanation | 12 | provider adapter |
| AI-03 | MemoryCore incident recall | 12 | provider adapter |
| AI-04 | Correction and forgetting | 12 | provider adapter |

## Product foundations

Run local monitoring under a standard account. Verify against the corresponding PRD journey and release tests in the roadmap.

| ID | Capability | Phase | Requires |
|---|---|---|---|
| APP-01 | CPU and RAM snapshot | 2 | live sampler |
| APP-02 | Offline desktop shell | 2 | live sampler |
| APP-03 | Collection and consent settings | 6 | Windows integration |
| APP-04 | Bounded recorder | 4 | SQLite history |
| APP-05 | Local history deletion | 4 | SQLite history |
| APP-06 | CLI status | 2 | live sampler |
| APP-07 | Per-user packaging | 6 | Windows integration |
| APP-08 | Keyboard chart inspection | 2 | live sampler |
| APP-09 | Pause and resume | 2 | live sampler |
| APP-10 | Single recorder lifecycle | 6 | Windows integration |
