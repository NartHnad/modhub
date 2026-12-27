# Functional requirements

**Status:** Proposed; no behavior is implemented. P0 blocks the relevant device claim or shared core release. P1 follows initial device previews. IDs remain stable. The [roadmap](../01-overview/roadmap.md) defines delivery order.

| ID | Name | Description | Priority | Acceptance criteria | Tests |
| --- | --- | --- | --- | --- | --- |
| FR-01 | Device inventory | List targets with model, transport, state and operations. | P0 | Each target appears once; ambiguous identity is explicit; discovery is separate from successful access. | K1, C1 |
| FR-02 | Capability gating | Explain unavailable operations. | P0 | Ambiguous identity, denied access and missing capability disable controls; backend rejection causes zero transport writes. | S1 |
| FR-03 | Reversible lighting | Explicitly apply one static color and restore the recorded baseline. | P0 | Three physical change/restore cycles pass with functional typing; interrupted actions show unknown outcome. | K2, R1 |
| FR-04 | Port telemetry | Display read-only charger power. | P0 | Show port, watts, Direct/Bridge/Simulated source and last valid observation time; comparisons pass C2. | C1, C2 |
| FR-05 | Measurement state | Distinguish zero, missing, stale and simulated readings. | P0 | Missing never becomes zero or live interpolation; data ages under NFR-04; source remains visible. | D1 |
| FR-06 | Session recovery | Isolate disconnects and reconnect without write replay. | P0 | Clear pending writes; reject old-session responses; preserve the other session over three reconnects and the soak. | R1, B1 |
| FR-07 | Local profiles | Save, rename and reopen a preset. | P1 | Name/values survive restart and offline opening; incompatible targets reject apply; writes require explicit action. | P1, O1 |
| FR-08 | Demonstration mode | Offer demo without hardware. | P0 | Demo works without attached devices, stays visibly Simulated and stores its state separately. | D1, X1 |
| FR-09 | Backend policy | Reject charger control, firmware operations, unknown actions and stale sessions. | P0 | Each denied request causes zero transport writes; UI cannot submit arbitrary HID/BLE messages. | S1 |

## Acceptance scenarios

**Keyboard:** Given a verified USB session and baseline, applying a color shows pending until the adapter returns. Physical inspection establishes the LED result. Disconnecting midway shows unknown outcome and requires inspection before explicit retry.

**Charger:** An old reading becomes stale under NFR-04, retaining its timestamp. A valid new sample may restore Live. Switching to demo always changes the source badge.

[Quality targets](non-functional-requirements.md) · [Capability matrix](capability-matrix.md) · [Acceptance tests](../08-testing/test-plan.md)
