# Working on Sentinel

Inspect git status, affected code and existing changes. Read README, PRD, ROADMAP and the relevant [design and engineering documents](docs/README.md) before changing behavior. Preserve user edits. Keep each change scoped to a testable task.

- Keep Rust domain logic free of OS and UI handles. Document safety at every FFI call. Use checked counter arithmetic, typed units and explicit gaps. Avoid unbounded queues and panics on external input.
- Keep React state typed and effects cancellable. Treat IPC data as untrusted. Preserve keyboard focus, reduced motion and text equivalents. Never invent fallback samples.
- Keep recording opt-in, omit identifiers by default and never add a network listener, privileged helper or external analytics to P0. Read SECURITY.md before handling data.
- Review maintenance, advisories, features, license and size before adding packages. Commit lockfiles. Benchmark against PERF-01–08 when relevant.
- Follow CONTRIBUTING.md and README commands. Update the feature catalog, task evidence and changelog. Never report unrun checks as passing. Use focused commits with rationale and no co-author trailer. Push only when instructed.
