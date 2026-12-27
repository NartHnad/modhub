# Target devices and support status

**Status:** Research only. No device is currently supported by an implemented ModHub build. Product names identify targets, not verified compatibility.

| Target | Planned milestone | Initial capability | Current evidence boundary |
| --- | --- | --- | --- |
| AULA F87 Pro | v0.3.0 | Wired identification and reversible static RGB | USB collection and physical restore pending; wireless, remapping and macros deferred |
| CUKTECH 10 Ultra | v0.4.0 | Authorized read-only power for one port | Exact model pending; AD1204U is a candidate; Direct and Bridge need separate runs |
| VGN Dragonfly F2 Master | v1.1.0 | Mouse integration | Planned; capabilities and exact hardware need study |
| Soundcore R50i NC | v1.2.0 | Audio device integration | Planned; no access/capability result |
| Moondrop Pill | v1.3.0 | Audio device integration | Planned; product details and transport need confirmation |

Use the [capability matrix](../02-requirements/capability-matrix.md) as the authoritative per-capability status. A future support entry must link a sanitized run with model, firmware, transport, OS and build. Neither pairing, upstream support nor a successful UI preview verifies hardware control.

Read the [integration guide](device-integration-guide.md), [feasibility study](../03-research/technical-feasibility.md) and [test plan](../08-testing/test-plan.md) before proposing a claim. Device-specific folders will be added when actual records exist.
