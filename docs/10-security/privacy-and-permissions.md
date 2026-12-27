# Privacy and permissions

**Status:** Proposed default behavior. No data collection or permission flow is implemented.

| Data or permission | Proposed handling |
| --- | --- |
| Profiles/preferences | Local computer only; explicit save; no account or cloud sync required to open settings |
| Live telemetry | Bounded memory by default; keep source, unit, port and sample time |
| History | Deferred, opt-in design; define retention and deletion before implementation |
| HID/BLE access | Only reviewed model/transport paths and permitted operations; explain denial without default elevation |
| Bridge connection | Explicitly configured dependency; label Bridge; review network/authentication requirements separately |
| Enrollment credentials | Supported owner-authorized setup; approved OS-backed secret storage; never profile fields or Git content |
| Diagnostics | Local, sanitized structured logs; review before sharing; no automatic upload proposed |

Never collect keystrokes. Shared records exclude pairing credentials, authentication tokens, serials, full device paths, full Bluetooth addresses and private machine paths. Use local aliases. VID/PID and usage pairs may describe a model but are not evidence of a unique physical unit.

Offline access to saved settings is a requirement. Offline device enrollment and reconnection are separate per-path studies; do not imply that local-first guarantees them. A cloud-assisted enrollment prerequisite must be disclosed if observed.

Before history, export or credential features ship, define local deletion, backup/recovery and retention behavior and test them. Ordinary file storage is not a claim of encryption at rest. P1/O1 validate persistence/offline behavior; S1 checks denied operations and sanitized exports. See the [security design](security-design.md) and [hardware record](../08-testing/hardware-run-template.md).
