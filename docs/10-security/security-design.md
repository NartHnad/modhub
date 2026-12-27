# Security design

**Status:** Proposed. Controls are requirements, not implemented protections.

## Trust boundaries and controls

| Boundary or threat | Proposed control | Verification |
| --- | --- | --- |
| Untrusted WebView input requests raw device access | Narrow typed IPC; validate arguments, target, current generation, permitted operation and evidence in Rust; no arbitrary packet API | S1: rejected calls cause zero writes |
| Wrong/ambiguous device receives a write | Match reviewed identity/transport; block ambiguity and competing writers; explicit apply with baseline | K1, K2, S1 |
| Old responses or reconnect repeat an operation | Fresh generation per session, canceled pending work and no write replay | R1 |
| Charger control or firmware change | Exclude operations from adapter/core policy regardless of upstream features | S1 with test doubles |
| Slow or failed device blocks other sessions | Bounded queues/waits, independently cancelable workers and explicit shutdown | R1, B1 |
| Diagnostic export exposes credentials or identifiers | Allowlisted structured fields and reviewed export/redaction | S1 export fixtures |
| Optional bridge sends misleading/malformed observations | Explicit configuration, source label, schema/range/session validation and bounded intake; review endpoint authentication before adoption | S1/D1 fixtures; C1/C2 for physical evidence |

Tauri capabilities constrain WebView permissions and do not replace application checks. Review the generated permissions and custom-command policy during the prototype; no capability configuration currently exists. Static adapters are reviewed shipped code, not arbitrary downloaded extensions.

## Scope and open decisions

Normal user permissions are the target; do not replace the keyboard OS driver or request elevation by default. Charger integration uses owner-authorized supported access; unavailable authorization stays a blocker. Credentials must use approved local secret storage, with the concrete Windows API and lifecycle chosen before integration.

Dependency pins, bridge authentication, content security policy, update signing and installer integrity need implementation review. Release checks cannot be marked complete before artifacts exist. Local-first storage alone does not provide encryption at rest. See [privacy](privacy-and-permissions.md) and [verification](../08-testing/test-plan.md).
