# Technology evaluation

**Status:** Proposed. No framework, hardware library or benchmark is implemented. The UI stack reflects the product proposal.

**Recommendation** — Prototype Tauri 2 with a small Rust core and two independent hardware probes. TypeScript and React retain the proposed web UI approach. Measure the cost of Rust and Windows packaging before committing to the full stack.

| Candidate              | Benefits for this project                                                                                                                                                                                                  | What to validate                                                                                              |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| Tauri 2 + React + Rust | Typed commands, scoped WebView access and an ordered stream from Rust [T1](https://v2.tauri.app/security/capabilities/) [T2](https://v2.tauri.app/develop/calling-frontend/) [T3](https://v2.tauri.app/develop/calling-rust/) | Windows tooling, WebView2, hot-plug behavior and shutdown [T4](https://v2.tauri.app/start/prerequisites/)      |
| WPF + .NET             | Direct Windows desktop development with XAML [D4](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/overview/)                                                                                                           | Cost of replacing React components. Prefer this if Windows-only delivery and C# experience outweigh UI reuse. |
| Electron + React       | Familiar web UI and Node-based main process [D3](https://www.electronjs.org/docs/latest/tutorial/process-model)                                                                                                             | Native module packaging and process footprint with the same two workloads                                     |

Do not rank memory use from framework marketing. Compare release builds on the same laptop with identical sample rates, window size and idle time. Include child processes. A framework change does not resolve an unknown protocol.

## Components to introduce only as needed

| Component                                                                                                                            | Role                                                              | Decision point                                                              |
| ------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------- | --------------------------------------------------------------------------- |
| hidapi [R1](https://docs.rs/hidapi/latest/hidapi/struct.HidApi.html) [R2](https://docs.rs/hidapi/latest/hidapi/struct.DeviceInfo.html) | Enumerate HID metadata and open the chosen configuration endpoint | K1 must distinguish that endpoint                                           |
| btleplug [R3](https://github.com/deviceplug/btleplug)                                                                                 | Explore authorized BLE access                                     | C1 must identify a usable data source                                       |
| Windows GATT APIs [W2](https://learn.microsoft.com/en-us/windows/apps/develop/devices-sensors/gatt-client)                                     | Alternative native adapter                                        | Only when a specific missing BLE operation is demonstrated                  |
| Tokio [R4](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html)                                                            | Async sessions and UI isolation                                   | Use bounded queues and a dedicated thread for long-lived blocking HID reads |
| SQLite [D2](https://www.sqlite.org/whentouse.html)                                                                                    | Profiles and opt-in session history                               | Start with one writer and bounded retention                                 |
| Cargo workspace [D1](https://doc.rust-lang.org/cargo/reference/workspaces.html)                                                       | Build adapters and host together                                  | Extract packages when isolation improves testing                            |
| Zustand and charting                                                                                                                 | Shared UI state and trends                                        | Add after two screens need the same state or samples                        |

## Decision to revisit

Review the [framework ADR](../adr/0001-desktop-framework.md) after K1 and C1. A blocked hardware protocol triggers a feasibility review first. A framework change needs evidence that an alternative solves the specific platform limitation.
