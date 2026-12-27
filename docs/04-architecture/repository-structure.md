# Repository structure

**Status:** Current documentation layout with proposed future code organization.

## Current repository

The root contains `README.md`, `LICENSE`, `.gitignore` and `docs/`. The [documentation index](../README.md) lists the existing numbered sections and ADRs. There are no package manifests, application sources or CI jobs.

## Proposed application layout for v0.2.0

```text
src/                     React and TypeScript
  app/                   Shell and navigation
  components/            Shared presentation
  features/              Dashboard, devices, keyboard, charger, profiles, settings
  services/              Typed IPC boundary
  stores/                Shared view state only when needed
src-tauri/               Tauri host, configuration and permissions
  src/
    commands/            Validated application entry points
    core/                Sessions, policy, profiles and telemetry
    adapters/            AULA, CUKTECH and mock modules
    transports/          HID, BLE and optional bridge implementations
    storage/             Persistence ports and SQLite implementation
```

Start within one Rust package. Introduce `crates/` and a Cargo workspace only when independent packages improve test isolation. Adapters are compiled modules, not downloaded runtime plugins. Automation modules and a plugin marketplace remain deferred.

`tools/` may later hold reviewed research probes, and `docs/08-testing/runs/` may hold sanitized evidence. Neither is created until real content exists. Keep raw diagnostic output in ignored `local-diagnostics/` and local databases in ignored `local-data/`; intentional fixtures remain tracked.
