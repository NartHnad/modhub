# Data flow

**Status:** Proposed. Commands, observations and saved profiles have separate ownership.

```mermaid
flowchart LR
  USER["Explicit user intent"] --> UI["Presentation draft"]
  UI --> IPC["Typed command validation"]
  IPC --> POLICY["Target, generation, capability and policy checks"]
  POLICY --> AD["Selected device adapter"]
  AD --> TP["Reviewed transport operation"]
  TP --> DEV["Physical device"]
  DEV --> OBS["Adapter observations"]
  MOCK["Simulated fixture"] --> OBS
  BR["Configured bridge"] --> OBS
  OBS --> VALID["Session and sample validation"]
  VALID --> BUF["Bounded telemetry buffer"]
  BUF --> VIEW["Source, freshness, value and timestamp"]
  VIEW --> UI
  UI --> PM["Profile validation"]
  PM --> DB[("Local profiles")]
```

## Commands

Draft UI settings do not write hardware. Explicit apply sends a typed request; Rust rechecks the target, current generation, operation, input range and product policy before dispatch. Store a baseline before a reviewed reversible change. Return structured denied, busy, disconnected or unknown-outcome errors. Never persist pending writes for replay.

## Observations

Each sample includes device alias, session generation, port, quantity/unit, optional value, source and observation time. Preserve upstream source time when trustworthy and record receipt time separately. Use monotonic elapsed time for local freshness and UTC for stored comparisons. Discard old-generation replies; coalesce UI updates under backpressure rather than grow queues indefinitely.

Direct, Bridge and Simulated describe provenance. Live/Stale describe freshness. Missing differs from valid zero. Disconnect immediately revokes Live. Enforce NFR-04 at the core/view boundary. Buffer limits and sample interval remain prototype decisions; measure them before claiming performance.

## Persistence and diagnostics

Profiles reach storage through the profile manager's validation path and do not trigger apply. Default telemetry is memory-only; optional history requires an explicit retention choice. Redact diagnostics before export. See [storage design](database-design.md), [privacy](../10-security/privacy-and-permissions.md) and D1/P1/R1 in the [test plan](../08-testing/test-plan.md).
