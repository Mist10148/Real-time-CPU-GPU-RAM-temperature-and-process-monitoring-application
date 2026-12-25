# Expansion boundaries

These proposals have no runtime authority in v0.1. Each needs an independent security and resource review.

## Workloads and diagnostics

- Capture a user-marked build interval and a versioned fingerprint of selected OS, hardware, driver, software, startup, services and power fields. Diff only comparable fields. A configuration change near a slowdown is evidence to investigate.
- Benchmark in a bounded worker with an explicit duration, resource cap, thermal stop policy and cancellation. Use disposable storage inside a selected test directory. Record workload checksum, versions, power state, warmup, medians, dispersion and coverage. Refuse conclusions from unmatched trials.
- Test long-term trends against known workload shifts. A rising working set alone cannot diagnose a leak. Battery wear needs valid design and full capacities. Require explicit retention for bookmarks, monthly aggregates and 30-day history.
- Keep optional port inspection local. Never store remote endpoints. Require separate authorization for probes, container access, event payloads and user-selected logs. Restrict a future local API to authenticated, versioned read requests over user-scoped IPC.

## Actions and plugins

Validate a declarative rule with condition, window, cooldown, action and grant reference. Import disabled. Simulate against fixtures before activation. Recheck identity and grants at execution. Require confirmation for disruptive actions, record a redacted audit entry and offer rollback only when tested. Keep elevation outside the sampler.

Evaluate [Wasmtime](https://docs.wasmtime.dev/security.html) in a separate low-privilege process. Require reviewed package provenance, signed manifests, versioned imports and explicit grants per source. No ambient files, networking or processes. Start with read-only summaries. Enforce memory, fuel, wall time and output limits. Reject incompatible hosts and quarantine repeated faults. Uninstall revokes grants and clears guest state.

## Optional intelligence

Deterministic evidence remains authoritative. Show the exact redacted summary, recipient and purpose before enabling a provider. Keep local Ollama and cloud Gemini adapters behind the same bounded request contract. Treat model output and process names as untrusted text. Label generated hypotheses, reference observation IDs and forbid tool actions. On failure show the original evidence.

MemoryCore stays a separate project. Exchange only approved incident summaries, corrections and confirmed outcomes in a per-user namespace. Track source, time, consent, expiry and revision. Limit retrieval by scope and token budget. Surface conflicting fixes with provenance. Revoke access immediately on withdrawal, invalidate cached context, propagate deletion and show pending acknowledgements. Never assume an external provider can retract previous disclosures.

## Mesh

Enroll each authorized host through an explicit pairing flow with device identity, mutual authentication, scoped group roles and rotation. Require a separate service review before opening any listener. Aggregate minimal metrics over encrypted transport, bound offline queues and reject replayed or expired messages. Keep last-seen time distinct from live state. Revocation terminates access and invalidates cached grants. Test reconnect, group isolation and lost devices before rollout.
