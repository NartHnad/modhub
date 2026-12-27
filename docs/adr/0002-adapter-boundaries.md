# ADR-0002: Static adapters and core policy boundaries

## Status

Proposed — 28 December 2026. No implementation or acceptance evidence exists.

## Context

AULA configuration, charger observations and mock devices need shared session behavior without sharing device-specific semantics. Protocol and authorization details remain unverified.

## Decision Drivers

Independent device failures, denied-operation enforcement, transport-specific capabilities, bounded work, testability and low extension complexity (FR-02, FR-06, FR-09 and NFR-08).

## Considered Options

| Option | Tradeoff |
| --- | --- |
| Static adapters behind core interfaces | Explicit review/build cycle and simple distribution; adding support needs a new build |
| Device-specific UI and transport code together | Quick initial wiring but weak isolation and repeated policy |
| Dynamic plugins | Independent distribution at the cost of loading, trust and compatibility machinery |
| Separate device services | Process isolation with extra deployment and IPC complexity |

## Decision

Propose a modular monolith with hexagonal interfaces and statically registered adapters. The application core owns policy/session generations; adapters translate reviewed operations; transports own bounded I/O. Recheck identity, readiness, evidence and allowed operation on every command. A Tauri capability does not establish device support.

## Consequences

Mock devices can exercise the same core contracts. A disconnect revokes pending work and cannot replay writes. Blocking HID work needs an independently stoppable worker. Direct and Bridge evidence stay separate. Traits, queue sizes and cancellation APIs remain prototype decisions.

## Alternatives

Defer dynamic loading and separate services until a demonstrated isolation/distribution requirement warrants their complexity. Avoid per-device duplication of security policy in the UI.

## Review Criteria

Before acceptance, review a prototype passing S1, R1 and X1 with denied writes and stale-session assertions. Review K1/C1 transport findings, worker shutdown behavior and ambiguous identity handling. Physical compatibility requires its own tests and cannot follow from ADR acceptance.

## References

- [System responsibilities](../04-architecture/system-architecture.md)
- [Adapter contract](../04-architecture/plugin-architecture.md)
- [Functional requirements](../02-requirements/functional-requirements.md)
- [Verification plan](../08-testing/test-plan.md)
