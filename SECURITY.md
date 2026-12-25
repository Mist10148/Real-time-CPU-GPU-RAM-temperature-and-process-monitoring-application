# Security and privacy

No supported release or confirmed private reporting address exists yet. Use private vulnerability reporting if the repository offers it. Otherwise request a private channel without publishing exploit details, telemetry or personal data. Include revision, affected component, impact and a synthetic reproduction privately. Verify the fix, coordinate disclosure and publish affected versions before promising support.

| Boundary | Risk | Mitigation and test |
|---|---|---|
| Windows to collector | Access denial and identifying fields | Standard token, limited queries, no arguments or paths. Restrict one task in T02. |
| UI to Rust | Untrusted labels or excessive queries | Render text, bundled assets, scoped commands and bounded ranges. Deny remote origins and unexpected inputs. |
| Memory to disk | Unconsented retention and deletion races | Default off, generation checks, per-user ACL and separate basename consent. Run T01, T12 and T21. |
| Store to report | Reidentification or invalid range | New aliases, explicit preview and no overwrite. Inspect planted markers in T08 and T11. |
| Dependencies to binary | Tampering and unexpected egress | Review locks, audit packages, verify checksums and signatures before updates. No automatic update polling. Run T18. |

The target private directory is `%LOCALAPPDATA%\Sentinel`. Rolling measurements explain slowdowns. Operational logs contain only categories and counts. See [privacy requirements](PRD.md#10-privacy-and-reliability). Clearing history stops recording. Exported files and backups require separate deletion. Local administrators and others controlling the same account remain outside the protection boundary.
