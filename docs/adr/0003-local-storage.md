# ADR-0003: Local storage

## Status

Proposed — 28 December 2026. No database or migration implementation exists.

## Context

Profiles must survive restart and open offline. Live telemetry does not require permanent storage, and credentials must not be stored in presets.

## Decision Drivers

Transactional persistence, local-first access, versioned data, bounded retention and NFR-09/NFR-13.

## Considered Options

| Option | Tradeoff |
| --- | --- |
| SQLite | Transactions and future structured queries; requires binding/migration choices |
| Versioned JSON files | Simple initial persistence; atomic updates and schema evolution need explicit design |
| No persistence | Small prototype scope; fails the planned profile requirements |

## Decision

Propose SQLite for application profiles and preferences with one storage owner. Keep live telemetry in memory by default. Historical storage is opt-in future work. Store secrets through approved OS-backed credential storage if authorized integration later requires them; the exact API remains unresolved.

## Consequences

Migrations and failed-save recovery require tests. Generated local databases remain outside Git; intentional fixtures remain reviewable. Local storage is not an encryption-at-rest guarantee.

## Alternatives

Versioned JSON remains viable if prototype needs are limited to simple settings. Revisit before introducing a binding if the SQLite maintenance cost exceeds the confirmed requirements.

## Review Criteria

Review P1/O1 evidence, migration rollback/failure fixtures, dependency choice and retention/deletion behavior before acceptance. Record how an unsupported schema is handled without losing data.

## References

- [Conceptual storage design](../04-architecture/database-design.md)
- [SQLite primary documentation](https://www.sqlite.org/whentouse.html)
- [Privacy and permissions](../10-security/privacy-and-permissions.md)
