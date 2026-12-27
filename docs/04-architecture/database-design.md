# Local storage design

**Status:** Proposed conceptual model, not a migration or implemented schema. See [ADR-0003](../adr/0003-local-storage.md).

## Initial model

| Record | Proposed fields | Constraints |
| --- | --- | --- |
| Schema version | Version and applied time | Migrations are ordered and transactional; unsupported versions fail clearly. |
| Profile | Local ID, name, adapter kind, model/transport compatibility, payload version, settings, update time | Validate before save/apply; no credentials, physical serials or raw transport packets. |
| Preferences | Preference key and typed value | Keep UI/demo settings separate from physical-device presets. |

A profile is application data; it is not proof that settings were saved in keyboard memory. Resolve current session compatibility before explicit apply. Use one storage owner, transactional profile writes and a recoverable error path. A failed save must preserve the last committed profile (P1).

## Telemetry and retention

Live samples remain in a bounded in-memory buffer by default. Historical samples, indexes, retention duration and export format are deferred until a history feature is approved. Do not retain unique hardware identifiers merely to implement charting. If enabled later, store units, port, provenance and original timestamps and support local deletion.

## Unresolved decisions

Choose the Rust SQLite binding, migration mechanism, payload validation and recovery/backup strategy during implementation. Verify transactions, upgrade failures and offline reopening with fixtures before accepting the ADR. Keep generated databases under ignored local-data directories; reviewed test fixtures and sanitized records remain tracked. The [privacy design](../10-security/privacy-and-permissions.md) owns retention and credential rules.
