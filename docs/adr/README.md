# Architecture decision records

ADRs capture one decision with its evidence, alternatives and review trigger. All current records are **Proposed**; documentation or a preferred stack alone does not establish acceptance.

| ID | Decision | Status | Review gate |
| --- | --- | --- | --- |
| [0001](0001-desktop-framework.md) | Desktop framework | Proposed | K1/C1 review and foundation packaging evidence |
| [0002](0002-adapter-boundaries.md) | Static adapters and core policy boundaries | Proposed | Mock extension, denied-action and session tests |
| [0003](0003-local-storage.md) | Local SQLite storage | Proposed | Transaction, migration and offline profile evidence |

## Lifecycle

Copy the [template](0000-template.md), choose the next unused number and link sources/requirements. Review through a normal documentation PR. Accept only with an explicit maintainer decision, date and supporting evidence. Use Superseded with a link to its replacement or Deprecated with a reason; preserve old records rather than rewriting history. Accepted decisions can still identify follow-up work. Pending hardware evidence must remain visible.
