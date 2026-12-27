# Architecture documentation

**Status:** Proposed. No application modules, schema or transport code exist. Read the [system architecture](system-architecture.md) first.

| Document | Responsibility |
| --- | --- |
| [System architecture](system-architecture.md) | Boundaries, responsibilities and cross-cutting policy |
| [Repository structure](repository-structure.md) | Current documentation layout and future source organization |
| [C4 model](c4-model.md) | System context and desktop container views |
| [Component design](component-design.md) | Core collaboration, connection sequence and lifecycle |
| [Plugin architecture](plugin-architecture.md) | Statically registered device adapters and extension gates |
| [Data flow](data-flow.md) | Command, telemetry and persistence paths |
| [Database design](database-design.md) | Draft storage model, retention and unresolved choices |
| [Decision records](../adr/README.md) | Proposals, alternatives and acceptance criteria |

Diagrams describe intended design rather than deployed components. Delay deployment details and a plugin SDK until implementation evidence exists.
