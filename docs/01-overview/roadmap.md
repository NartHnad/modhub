# Development roadmap

**Current milestone:** v0.1.0 — Discovery & Technical Research, in progress. All later milestones are planned. No versions or hardware results have been released. Versions express intended scope, not delivery dates.

| Version | Milestone | Exit criteria |
| --- | --- | --- |
| v0.1.0 | Discovery & Technical Research | Review requirements, research and proposed ADRs; record K1/C1 outcomes, attempt K2/C2 when possible, or document each blocker and next action. Documentation alone does not complete this milestone. |
| v0.2.0 | Application Foundation | Windows mock dashboard launches; D1, S1 and X1 pass with fixtures; initial CI checks run. |
| v0.3.0 | AULA Keyboard Integration | K1/K2 pass on the recorded USB configuration; three reconnects and three physical color change/restore cycles succeed. |
| v0.4.0 | CUKTECH Charger Monitoring | Exact model and authorized path recorded; C1 passes and C2 meets the 9/10 tolerance rule. State Direct or Bridge. |
| v0.5.0 | Combined Device Preview & Profiles | P1, D1, R1, O1 and B1 pass; profiles survive restart; both devices complete an eight-hour isolated-session soak. |
| v1.0.0-rc.1 | Release Candidate | Test the packaged Windows artifact, installer, checksums, Q1, Q2, S1, X1, I1 and hardware regression; record dispositions for failures. |
| v1.0.0 | First Stable Release | Hardware and combined gates pass; Q1, Q2, S1, X1 and I1 pass on the final artifact; reviewed support list and limitations match evidence. |
| v1.1.0 | VGN Mouse Integration | Confirm model and capabilities, define restore tests and pass a dedicated device study. |
| v1.2.0 | Soundcore Integration | Confirm model and authorized access, define field-specific tests and verify chosen capabilities. |
| v1.3.0 | Moondrop Integration | Confirm product and transport, define capabilities and validate them with sanitized evidence. |

Cross-device automation remains future work without a reserved version. Major version changes require a compatibility or release decision. Further release candidates may follow; never move a published tag.

## Review gates

- Use the [test plan](../08-testing/test-plan.md) for named tests; all are pending.
- Independent work can continue when one device is blocked; its support claim stays deferred. Revise this roadmap before changing milestone order or scope.
- Accept ADRs only after review criteria are met. An upstream report is not a ModHub result.
- Keep the [commit plan](../07-development/commit-plan.md) aligned. The current documentation branch originates from `main`; `develop` may be introduced after manual review and merge of this baseline.
