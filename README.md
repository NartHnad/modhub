# ModHub

> One Hub. All Your Devices.

ModHub is a proposed modular, local-first desktop application for managing, monitoring and customizing hardware from multiple manufacturers through one interface.

## Project status

**v0.1.0 — Discovery & Technical Research, in progress.** This repository currently contains documentation only. There is no application, installer or verified hardware integration. Windows 11 x64 is the proposed reference environment; other platforms require separate validation.

## Planned features

- Unified dashboard with discovery, capability checks and independent connection states.
- Wired AULA F87 Pro identification and one reversible RGB change.
- Authorized, read-only CUKTECH telemetry with port, source and sample time.
- Explicitly labeled mock devices and locally saved profiles.
- Later research: remapping, macros, history and cross-device automation.

## Device roadmap

| Device | Initial scope | Status |
| --- | --- | --- |
| AULA F87 Pro | Wired USB discovery and reversible RGB | Research; unverified |
| CUKTECH 10 Ultra | Model confirmation and read-only telemetry | Research; AD1204U is a candidate |
| VGN Dragonfly F2 Master | Mouse integration | Planned, v1.1.0 |
| Soundcore R50i NC | Earbud integration | Planned, v1.2.0 |
| Moondrop Pill | Audio device integration | Planned, v1.3.0 |

Wireless keyboard support and native Windows charger BLE remain unverified. A bridge result qualifies only that bridge path.

## Proposed technology stack

| Area | Candidates | Role |
| --- | --- | --- |
| Desktop and UI | Tauri 2, React, TypeScript | Shell and typed interface |
| Styling | Tailwind CSS, shadcn/ui | Design tokens and UI components |
| State and charts | Zustand, Recharts | Shared UI state and telemetry charts |
| Core and concurrency | Rust, Tokio | Application policy and device sessions |
| Hardware | hidapi, btleplug, windows-rs | HID, BLE and Windows integration |
| Persistence and serialization | SQLite, Serde | Local profiles and typed data |
| Diagnostics | tracing | Structured, sanitized logging |
| Verification and CI | Vitest, Rust tests, GitHub Actions | Planned automated checks |

These choices are proposals, not installed dependencies. See the [technology evaluation](docs/03-research/technology-evaluation.md) and [proposed ADRs](docs/adr/README.md).

## Architecture and principles

The proposed modular monolith uses hexagonal boundaries, statically registered device adapters and capability-based access. The Rust core owns device policy; adapters remain distinct from OS drivers. Priorities are local-first behavior, privacy, maintainability, extensibility, performance and clear user feedback.

## Development roadmap

Research v0.1.0 → foundation v0.2.0 → AULA v0.3.0 → CUKTECH v0.4.0 → combined preview and profiles v0.5.0 → release candidate v1.0.0-rc.1 → stable v1.0.0. Future milestones are subject to [release criteria](docs/01-overview/roadmap.md).

## Documentation

Start with the [documentation index](docs/README.md), [overview](docs/01-overview/project-overview.md), [capability matrix](docs/02-requirements/capability-matrix.md), [feasibility study](docs/03-research/technical-feasibility.md) and [architecture](docs/04-architecture/system-architecture.md). Follow the [Git workflow](docs/07-development/git-workflow.md) for contributions.

## Disclaimer

ModHub is an independent open-source project and is not affiliated with or endorsed by any hardware manufacturer. Planned capabilities are not compatibility guarantees. Firmware flashing and charger control are outside the initial scope.

## Author

Trần Cao Danh

## License

[MIT License](LICENSE).
