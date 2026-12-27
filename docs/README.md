# ModHub documentation

## Overview and status

This is the documentation baseline for **v0.1.0 — Discovery & Technical Research, in progress**. It defines proposed behavior, research questions and verification gates. There is no implemented application, measured benchmark or verified hardware integration. A completed draft is not a completed hardware milestone.

## Recommended reading order

1. Read the overview, scope and roadmap to understand the intended first demonstrations.
2. Review requirements and the capability matrix for priorities and evidence boundaries.
3. Read feasibility, technology evaluation and references before choosing an integration path.
4. Review architecture and proposed ADRs for ownership and unresolved decisions.
5. Use the test plan and run template to plan future hardware verification; follow the Git workflow for changes.

## Directory map and navigation

| Directory | Existing documents | Documentation status |
| --- | --- | --- |
| `01-overview/` | [Overview](01-overview/project-overview.md), [vision/scope](01-overview/vision-and-scope.md), [roadmap](01-overview/roadmap.md), [glossary](01-overview/glossary.md) | Foundational baseline; roadmap in progress |
| `02-requirements/` | [Functional](02-requirements/functional-requirements.md), [quality targets](02-requirements/non-functional-requirements.md), [capability matrix](02-requirements/capability-matrix.md), [use cases](02-requirements/use-cases.md), [user stories](02-requirements/user-stories.md) | Proposed, traceable to pending tests |
| `03-research/` | [Feasibility](03-research/technical-feasibility.md), [technology evaluation](03-research/technology-evaluation.md), [evidence register](03-research/references.md) | Desk research; physical verification pending |
| `04-architecture/` | [Architecture index](04-architecture/README.md), [system](04-architecture/system-architecture.md), [repository structure](04-architecture/repository-structure.md), [C4](04-architecture/c4-model.md), [components/lifecycle](04-architecture/component-design.md), [static adapters](04-architecture/plugin-architecture.md), [data flow](04-architecture/data-flow.md), [storage](04-architecture/database-design.md) | Proposed; no deployed modules or schema |
| `05-devices/` | [Targets/support status](05-devices/supported-devices.md), [integration research guide](05-devices/device-integration-guide.md) | No verified support; device run folders deferred |
| `06-design/` | [Screen specifications](06-design/screen-specifications.md) | Initial interaction draft |
| `07-development/` | [Git workflow](07-development/git-workflow.md), [version-based commit plan](07-development/commit-plan.md) | Current documentation branch plus clearly labeled future workflow |
| `08-testing/` | [Verification plan](08-testing/test-plan.md), [hardware run template](08-testing/hardware-run-template.md) | Procedures prepared; all results pending |
| `10-security/` | [Security design](10-security/security-design.md), [privacy/permissions](10-security/privacy-and-permissions.md) | Proposed controls and unresolved implementation choices |
| `adr/` | [ADR index](adr/README.md), [template](adr/0000-template.md), [desktop framework](adr/0001-desktop-framework.md), [adapter boundaries](adr/0002-adapter-boundaries.md), [local storage](adr/0003-local-storage.md) | All decisions Proposed |

## Deferred documentation

Detailed getting-started/build/install guides, CI/CD and release procedures, measured benchmarks, completed hardware reports, API reference, design tokens and a plugin SDK depend on actual implementation or experiments. Competitive analysis may be added when a concrete evaluation question exists. No empty files or folders are created to represent these future topics. Asset folders will be added when diagrams/images need standalone files; current diagrams use Mermaid inline.

## Contribution guidance

Keep repository documentation in English, use relative links and stable requirement IDs, and align terminology with the glossary. Preserve the distinction between proposed design, upstream reports and verified ModHub results. Update the roadmap and commit plan together when scope changes. Use the ADR template for consequential decisions and link sanitized test records before promoting hardware capabilities.

Follow the [Git workflow](07-development/git-workflow.md). Validate local links and anchors, Markdown structure, diagram syntax where a renderer is available, whitespace and staged contents. Never commit raw diagnostics, credentials, private device identifiers or temporary diff exports. Keep shared configuration templates and reviewed evidence tracked.

[Project README](../README.md) · [MIT license](../LICENSE)
