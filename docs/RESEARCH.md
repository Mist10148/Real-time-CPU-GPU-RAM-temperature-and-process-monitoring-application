# Research and decisions · 2026-12-25

## Product comparisons

| Workflow | Useful precedent | Sentinel decision |
|---|---|---|
| [Process Explorer](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) | Drill into handles and DLLs | Retain sampled contributors at peak time. Omit paths and open objects. |
| [HWiNFO](https://www.hwinfo.com/) | Broad inventory and sensor coverage | Show the source and availability of each measurement. |
| Task Manager and Resource Monitor | Live sorting and resource views | Test whether users can also explain a completed build without help. |
| [Performance counters](https://learn.microsoft.com/en-us/windows/win32/perfctrs/about-performance-counters) | Provider-specific measurements | Validate a small stable set before adding configurable charts. |

These are workflow comparisons. No comparative benchmarks or market share study have been run. Evaluate PRD O1–O5 with users.

## Hardware provider matrix

Probe under the signed-in account. Access failure means denied, an absent device means unsupported and a transient failure means error. Keep other sources working. Recheck identities after hotplug and wake.

| Query | Source and access | Limits and required evidence |
|---|---|---|
| CPU time and RAM | Win32 [GetSystemTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes) and [GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex), standard user | Kernel includes idle. Reject incomplete processor group totals above 64 logical processors. Available RAM differs from commit. |
| Process CPU and working set | [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) and process memory counters, query access | Test protected and disappearing tasks. Require creation time before attribution. |
| Disk, network, GPU engines | PDH physical disk and GPU Engine counters, IP Helper interface octets and volume APIs | Counter privileges vary. Avoid summing overlapping engines. Test virtualization and removal. |
| CPU topology, firmware, modules, batteries | [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/wmi-start-page) inventory and battery reports under provider ACLs | Separate slow queries. Missing design capacity prevents wear estimates. |
| NVIDIA | [NVML](https://docs.nvidia.com/deploy/nvml-api/index.html) through installed driver | Probe utilization, memory, power and temperature separately. Test hybrid switching and restricted calls. |
| AMD and Intel | [ADLX](https://gpuopen.com/adlx/) and [Level Zero Sysman](https://github.com/oneapi-src/level-zero) candidates | Optional native runtimes, driver-specific domains. Verify each adapter and SDK redistribution terms. |
| Board, fan, voltage, CPU thermals | [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) isolated optional helper | Managed runtime, sometimes elevated or driver access. Require MPL and third-party review. No automatic drivers. |
| Drive diagnostics | [smartmontools](https://github.com/smartmontools/smartmontools) external helper | Pass-through may need elevation or fail behind bridges. Review GPL obligations. Never start a device test during sampling. |
| Events and frames | Windows Event Log, ETW or [PresentMon](https://github.com/GameTechDev/PresentMon) in opt-in sessions | Log and tracing privileges vary. Drop message payloads. Check game policy per title, disable unsupported capture and avoid injection. |

Base/boost speed, power limits, hotspot, fan and throttling require device-specific counters. Test absent, denied, stale, multi-GPU and sensor removal cases before claiming support.

### Windows preview bindings

- Read disk totals from the PhysicalDisk aggregate with [English PDH counter paths](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw). Check [raw counter status](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhgetrawcountervalue) before differencing byte counts. Device changes that increase an aggregate can escape reset detection. Test hotplug separately.
- Enumerate [IP Helper rows](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getiftable2) and limit rates to [active hardware interfaces](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/ns-netioapi-mib_if_row2). A changed adapter set restarts the aggregate. No endpoint or address is serialized.
- Query lettered fixed volumes using [GetDiskFreeSpaceExW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdiskfreespaceexw). Values reflect caller quotas. Folder-only mounts are outside this preview.
- Use [ToolHelp process entries](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/ns-tlhelp32-processentry32w) and [working set queries](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo) under limited query access. Treat a replacement PID as a new instance.

## Stack decisions

1. Use narrow Windows bindings for auditable numerators and access flags. Compare sysinfo only where refresh semantics fit. Each port must pass measurement fixtures.
2. Tauri 2 reuses WebView2. React and TypeScript support an accessible view model. Use npm and Vite. CSS variables and SVG cover two short traces. Evaluate ECharts for zoom and envelopes. Defer Tailwind, shadcn, Radix, Zustand, Motion and TanStack until complexity or profiling warrants them. Avoid competing lockfiles.
3. One sampler and bounded snapshots keep arithmetic synchronous. Consider Tokio for concurrent I/O, Rayon for measured CPU bottlenecks and crossbeam or parking_lot for contention. Prefer typed errors, Serde JSON, Clap and UTC time. Defer Ratatui, extra error and tracing layers, directories, TOML, Zstd, Criterion and proptest until needed.
4. Prefer rusqlite transactions over append-only JSON for atomic retention. [SQLite WAL](https://sqlite.org/wal.html) allows concurrent readers but long reads can delay checkpoints. Require patched SQLite and budget sidecars.
5. Recommend [Apache-2.0](https://choosealicense.com/licenses/apache-2.0/) for explicit patent terms. [MIT](https://choosealicense.com/licenses/mit/) has a shorter notice. Owner must choose, clear the name and review bundled software, SDKs and installer notices before distribution.

[Registry snapshot](DEPENDENCIES.md) records candidates. Recheck upstream activity, advisories, minimum compiler versions, features and transitive notices on lockfile changes. Publication alone cannot establish compatibility or maintenance.
