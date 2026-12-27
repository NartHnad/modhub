# Component design

**Status:** Proposed; interfaces below are design contracts, not implemented APIs.

## Component collaboration

```mermaid
flowchart TD
  CMD["Validated command boundary"] --> CORE["Application core policy"]
  CORE --> DM["Device manager"]
  DM --> REG["Adapter registry"]
  REG --> AD["Static device adapters"]
  AD --> TP["Transport ports"]
  TP --> OS["OS HID, BLE or configured bridge"]
  CORE --> PM["Profile manager"]
  PM --> ST["Storage port"]
  AD --> TM["Telemetry manager"]
  TM --> OUT["Bounded frontend updates"]
  DM --> OUT
  DM --> LOG["Sanitized diagnostics"]
```

The [responsibility table](system-architecture.md#component-responsibilities) owns component definitions. Shared interfaces describe identity, capability, session generation and typed errors. Adapters own protocol semantics; transports own handles and bounded I/O. Mock adapters use the same core boundary without physical writes.

## Device connection sequence

```mermaid
sequenceDiagram
  actor User
  participant UI as Presentation
  participant Core as Application core
  participant Manager as Device manager
  participant Registry as Adapter registry
  participant Adapter as Device adapter
  participant OS as Transport and OS
  User->>UI: Open device inventory
  UI->>Core: Request snapshot or discovery
  Core->>Manager: Enumerate candidates
  Manager->>OS: Read discovery metadata
  OS-->>Manager: Candidate metadata
  Manager->>Registry: Match reviewed identity and transport
  Registry-->>Manager: Unique match or unavailable reason
  alt Unique match and permitted access
    Manager->>Adapter: Open new session generation
    Adapter->>OS: Open reviewed configuration path
    OS-->>Adapter: Access result
    Adapter-->>Manager: Operation-specific readiness
    Manager-->>UI: State and permitted capabilities
  else Ambiguous, denied or unsupported
    Manager-->>UI: Unavailable state and reason
  end
```

Access failure must also return an unavailable reason. Discovery never implies control readiness. Each operation is checked again at command time; disconnect cancels pending work and late replies from the old generation are discarded.

## Device lifecycle

```mermaid
stateDiagram-v2
  [*] --> Discovered
  Discovered --> Connecting: Unique match and permitted attempt
  Discovered --> Unavailable: Ambiguous or unsupported
  Connecting --> Ready: Requested capability accessible
  Connecting --> Unavailable: Denied, busy or enrollment needed
  Ready --> Disconnected: Transport lost
  Ready --> Unavailable: Capability revoked or operation error
  Unavailable --> Connecting: Explicit retry after prerequisite resolves
  Connecting --> Disconnected: Removed
  Unavailable --> Disconnected: Removed
  Disconnected --> Discovered: Enumerated again
  Disconnected --> [*]: Session disposed
```

Ready is operation-specific. Telemetry freshness is independent: a Ready session may have stale data. An interrupted write has unknown outcome; reconnection never replays it. Test these boundaries through R1 and S1 in the [test plan](../08-testing/test-plan.md).
