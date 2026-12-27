# Technical feasibility

**Status:** Research draft, reviewed 28 December 2026. No ModHub device runs have been performed. The [evidence register](references.md) records upstream sources; the [capability matrix](../02-requirements/capability-matrix.md) remains Unverified.

## Decision questions

| Area | Evidence and inference | Unknown | Required outcome |
| --- | --- | --- | --- |
| AULA wired USB | Sources A2–A4 describe Linux configuration work; W1 explains why a separate Windows configuration collection matters. A Windows probe is justified, but success is not established. | Exact board/firmware, accessible collection, reversible color operation. | K1 discovery/access record and K2 physical restore evidence, or a documented blocker. |
| AULA wireless | Community reports differ by implementation and transport. | Receiver and Bluetooth behavior on the owned unit. | Defer; separate studies must precede claims. |
| CUKTECH identity | Sources C1–C4 motivate AD1204U as a candidate. | Label, region, revision, firmware and enrollment on the actual charger. | Confirm exact model before selecting a model-specific integration. |
| Charger Direct | R3/W2 provide Windows BLE APIs, not the device's application semantics. | Authorized access, port mapping, sample interval and offline reconnect. | C1 authorized reading then C2 aligned comparisons. |
| Charger Bridge | Source C4 describes Linux/ESP32 intermediaries. | A configured bridge's trust boundary and compatibility with the owned unit. | Qualify the exact bridge path separately; never infer native Windows BLE support. |
| Desktop shell | Tauri commands/channels support the proposed boundary. | Packaging effort and actual resource use. | Proposed ADR-0001 review after probes; mock foundation and Q1 later. |

## AULA study protocol

1. Record the actual label, visible firmware, Windows build and wired mode using a local alias. No identifiers are assumed in this baseline.
2. For K1, inventory metadata in three attach/remove cycles as a normal account. Distinguish discovering the keyboard from opening a reviewed configuration collection. Record OS availability and discovery elapsed time for NFR-10.
3. Stop if identity is ambiguous, the interface is unavailable or another utility owns it. Preserve normal typing; do not replace the OS keyboard driver.
4. Before K2, document the supported color operation and a recoverable baseline. Apply and physically observe one static color, then restore it, three times. Stop on unexpected behavior and record recovery.
5. Leave wireless, remapping and macros unverified. Evidence for lighting does not establish those operations.

## CUKTECH study protocol

1. Confirm the exact product label, region and visible firmware; AD1204U stays a candidate until then. Record prerequisites without committing private device data.
2. Use only owner-authorized access and established supported authorization flows. Keep any credentials in approved local secret storage; record only whether authorization is required. If supported access is unavailable, record a blocker.
3. For C1, identify the selected port and obtain one valid reading. Discovery, pairing and a library's Windows support are insufficient. Label the path Direct or Bridge.
4. For C2, collect ten valid app/reference pairs from the same port within one second, with two stable loads where practical. Use watts; pass if at least nine differences are within `max(1 W, 0.10 × reference W)`. Record exclusions and reasons; confirmed zero is valid. The display comparison is an agreement check, not calibrated accuracy certification.
5. Record enrollment connectivity separately from offline runtime and reconnect. Keep setup and read-only telemetry distinct from charger mode/output control, which remains excluded.

## Evidence and stopping conditions

Copy the [hardware run template](../08-testing/hardware-run-template.md), record exact scope and link sanitized results from the matrix. Distinguish Passed, Failed and Blocked; absent evidence is Pending. Do not infer one firmware/transport's behavior from another.

Stop a physical experiment if identity, authorization, baseline restoration or electrical setup is uncertain. A blocked device does not block mock UI development, but it blocks the relevant support claim. The [test plan](../08-testing/test-plan.md) owns shared acceptance thresholds.

## Remaining decisions

- Confirm access to both actual units and a reference Windows PC.
- Review a reversible AULA operation before any future write.
- Choose Direct or a separately configured Bridge only after authorized evidence exists.
- Review framework and adapter ADRs after K1/C1; benchmark only after a release build exists.
