# ADR-0001: Desktop framework

## Status

Proposed — 28 December 2026. No prototype or maintainer acceptance record exists.

## Context

ModHub proposes a Windows-first UI with hardware access isolated in a native core. The repository is documentation-only. Hardware feasibility and packaging remain unverified.

## Decision Drivers

Typed UI/core boundaries, maintainable React UI, narrow native permissions, Windows packaging and the proposed NFR-01–NFR-03 resource targets.

## Considered Options

| Option | Fit | Cost or uncertainty |
| --- | --- | --- |
| Tauri 2 with React/TypeScript and Rust | Keeps the proposed UI and native core boundary | Rust tooling, WebView2 packaging and runtime cost need measurement |
| Electron with React | Retains web UI and Node tooling | Native hardware dependency packaging and resource cost need measurement |
| WPF with .NET | Direct Windows UI/platform approach | Replaces the proposed frontend and reduces cross-platform reuse |
| Defer framework choice | Allows hardware probes first | Delays an integrated desktop demonstration |

## Decision

Propose Tauri 2 with React/TypeScript and Rust for the foundation prototype. Do not infer compatibility from framework choice. Keep hardware probes independent and revisit after K1/C1 outcomes.

## Consequences

The core can own typed policy and adapter sessions. The team must validate toolchain setup, child-process resource use and installer behavior; no memory advantage is assumed. No dependency installation is required for this documentation baseline.

## Alternatives

Reconsider WPF or Electron only when a specific platform, packaging or maintenance constraint is demonstrated and the alternative is evaluated against it. Unknown device semantics alone do not justify changing UI frameworks.

## Review Criteria

Maintainer review requires K1/C1 findings or blockers, a Windows mock build, Tauri permission review and packaging observations. Record Q1 measurements when a release build exists. Missing resource measurements remain open; they must not be described as passed.

## References

- [Technology evaluation and primary framework links](../03-research/technology-evaluation.md)
- [Quality targets](../02-requirements/non-functional-requirements.md)
- [Test plan](../08-testing/test-plan.md)
