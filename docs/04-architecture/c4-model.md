# C4 model

**Status:** Proposed. Mermaid flowcharts express C4 scope without depending on C4-specific renderer extensions.

## System context

```mermaid
flowchart LR
  U["Device owner"] -->|"Inspect and explicitly apply settings"| MH["ModHub desktop application"]
  MH -->|"Reviewed wired configuration operations"| K["AULA F87 Pro"]
  C["CUKTECH exact model pending"] -->|"Authorized read-only telemetry"| MH
  B["Optional trusted bridge"] -->|"Configured read-only source"| MH
  C --> B
  V["Vendor enrollment tools, if required"] -.->|"Separate setup prerequisite"| C
```

The owner and devices are external to ModHub. A bridge and vendor enrollment are optional dependencies of a chosen path. No cloud account or server is required for opening local profiles; offline enrollment is unverified.

## Container view

```mermaid
flowchart TB
  subgraph HOST["User's Windows computer"]
    subgraph APP["ModHub desktop distribution"]
      UI["React UI in WebView2"] -->|"Typed Tauri IPC"| CORE["Rust host and application core"]
      CORE -->|"Profiles and schema versions"| DB[("Local SQLite database")]
      CORE -->|"Ordered observations and lifecycle events"| UI
    end
    CORE -->|"Narrow OS APIs"| OS["Windows HID and BLE services"]
  end
  OS <--> K["Keyboard configuration collection"]
  OS --> C["Authorized charger session"]
  BR["Optional configured bridge"] -->|"Read-only observations"| CORE
```

These are logical/runtime boundaries, not independently deployed microservices. The Rust host owns device access. Storage is local; SQLite and the desktop framework remain proposed ADRs. See [components](component-design.md) and [data flow](data-flow.md) for behavior.
