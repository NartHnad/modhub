# Proposed system architecture

Use a single desktop distribution with a Rust application core and statically registered device adapters. The core owns policy and session state. Each adapter translates supported operations into device-specific behavior. The WebView never chooses raw transport commands.

```mermaid
flowchart TD
  UI["React dashboard"] --> IPC["Tauri commands"]
  IPC --> CORE["Device manager"]
  CORE --> REG["Adapter registry"]
  REG --> A["AULA adapter"]
  REG --> C["CUKTECH adapter"]
  REG --> M["Mock adapter"]
  A --> HID["USB HID"]
  C --> BLE["BLE or trusted bridge"]
  CORE --> DB["Local profiles"]
  CORE --> STREAM["Typed updates"]
  STREAM --> UI
```

## Component responsibilities

| Component | Responsibility |
| --- | --- |
| Desktop Shell | Own the window lifecycle, WebView and narrow Tauri IPC/permission configuration. |
| Presentation Layer | Display state, edit local drafts and request typed actions; never choose raw device messages. |
| Application Core | Validate use cases, product policy, current session generation and allowed capabilities. |
| Device Manager | Track candidates and session owners, deduplicate reviewed identities, coordinate cancellation and reconnect. |
| Adapter Registry | Select a unique statically registered adapter from reviewed matching rules; report ambiguity. |
| Device Adapter | Translate validated operations and observations for a model/source; advertise transport-specific capabilities. |
| Transport Layer | Own OS handles, bounded I/O and connection errors for HID, BLE or configured bridge. |
| Profile Manager | Validate/save named local settings and check target compatibility before explicit apply. |
| Telemetry Manager | Validate session/source/time/unit, track freshness and bound sample/UI buffers. |
| Storage Layer | Persist profiles/preferences transactionally, manage schema versions and report failures. |
| Mock Device | Produce labeled repeatable observations/failures through the same core boundary without hardware writes. |
| Logging and Diagnostics | Emit allowlisted structured events and sanitize exports without raw input or private identifiers. |

These are proposed module responsibilities within one distribution, not separate services. No code or capability configuration exists. See the [architecture index](README.md), [framework ADR](../adr/0001-desktop-framework.md) and [adapter ADR](../adr/0002-adapter-boundaries.md).

## Responsibility and data flow

| Boundary        | Contract                                                                                                                                                                                                                                                                     |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| WebView to Rust | Typed commands such as `list_devices`, `apply_color`, `restore_color` and `save_profile`. Validate target, input, session generation and allowed operation in Rust [T1](https://v2.tauri.app/security/capabilities/) [T3](https://v2.tauri.app/develop/calling-rust/). |
| Rust to WebView | A snapshot on open, lifecycle events on state changes and a channel for ordered telemetry [T2](https://v2.tauri.app/develop/calling-frontend/). Coalesce old UI readings when the consumer lags.                                                                              |
| Core to adapter | A registry matches model, firmware evidence and connection. One owner serializes operations per active device. A second transport must not create a second active writer.                                                                                                    |
| Adapter to OS   | Start with `hidapi` for the keyboard and `btleplug` for charger discovery. Permit a separate trusted read-only bridge adapter only when explicitly configured.                                                                                                           |
| Local storage   | SQLite stores named presets and schema versions. Keep live readings in a bounded memory buffer unless history is explicitly enabled. Store no credentials in presets.                                                                                                        |

### Device capability versus Tauri capability

A device capability means that a specific device configuration can perform an operation. A Tauri capability controls what a WebView may invoke [T1](https://v2.tauri.app/security/capabilities/). Both checks matter. Recheck the allowed subset on every request. An adapter advertises only what its active transport can do. The core intersects that set with matching test evidence, session readiness and product policy.

### State and error handling

- Discovery creates a candidate. Require a unique match before opening a session. A failed match stays visible as unavailable.
- A session moves from connecting to ready only after the requested capability is accessible. Pairing required, busy, unsupported and disconnected are distinct states.
- Generate a fresh session ID after reconnect. Reject delayed responses with a previous ID. Never queue writes for future connections.
- Use a dedicated worker for persistent blocking HID reads [R4](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html). Bound waits and close handles at shutdown. BLE tasks and mock streams have independent cancellation.
- Keep repeated samples bounded. A sample carries device ID, session ID, port, optional watts, source and observation time. Use elapsed time for freshness and UTC for recorded comparisons.
- Start with a source badge of `Direct`, `Bridge` or `Simulated`. Each badge describes the origin, independently of live, stale or disconnected state.

## Adding another device

1. Implement a mock that advertises a new capability and reuse a generic status card.
2. Register a narrowly matched adapter. Add a new transport only when the existing interface cannot express its needs.
3. Add an interface control only for genuinely new semantics such as DPI or EQ. Keep the host registry explicit.
4. Run X1, S1, R1 and the device-specific acceptance test. Update the matrix only for that exact combination.

The adapter modules can start inside one Rust package. Split them into a Cargo workspace when separate test targets become useful [D1](https://doc.rust-lang.org/cargo/reference/workspaces.html). No runtime plugin loader is required.
