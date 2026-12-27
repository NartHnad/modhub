# Static device adapter architecture

**Status:** Proposed; see [ADR-0002](../adr/0002-adapter-boundaries.md).

A ModHub static plugin is a device adapter compiled into the application. It is distinct from a Tauri plugin, which extends desktop framework functions, and from a driver installed in the OS. Adding an adapter requires a reviewed build. Dynamic loading and a third-party plugin SDK are deferred.

## Adapter contract

| Responsibility | Proposed contract |
| --- | --- |
| Match | Narrow rules for observed model, transport and reviewed evidence; no arbitrary fallback on VID/PID alone. |
| Open | Establish a bounded session with a fresh generation; report authorization/access prerequisites. |
| Capabilities | Advertise only transport-specific operations; core intersects them with evidence, readiness and product policy. |
| Operate | Translate validated typed operations; never expose raw packets to presentation code. |
| Observe | Emit typed observations with device alias, session, source, field/unit, port and time. |
| Close | Cancel reads, discard queued work, close handles and prevent late replies from becoming current state. |

Start with AULA, CUKTECH and mock modules inside one Rust package. A Direct BLE adapter and a Bridge adapter have distinct identities and evidence. The registry must report ambiguous matches instead of selecting one silently. Physical-unit deduplication across transports requires reviewed identity evidence; if identity cannot be resolved, block competing control sessions and show ambiguity.

## Extension review

Implement a mock and a narrowly matched adapter, add capability-specific UI only when semantics differ, then run X1, S1, R1 and model-specific tests. Record exact upstream versions and notices before introducing dependencies. Neither upstream availability nor a passing mock promotes a physical capability to Verified.

Unresolved choices include exact trait signatures, cancellation primitives and bridge message framing. Decide during the foundation prototype after the hardware feasibility review.
