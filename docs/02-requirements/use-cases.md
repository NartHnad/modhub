# Use cases

**Status:** Proposed. Preconditions describe future sessions, not existing support.

| ID | Name and actor | Preconditions | Main flow and outcome | Alternate flow | Requirements |
| --- | --- | --- | --- | --- | --- |
| UC-01 | Inspect devices; desktop user | App or mock preview running | Open dashboard; inspect model, transport, state and actions. | Ambiguous or denied access shows a reason. | FR-01, FR-02 |
| UC-02 | Change/restore lighting; keyboard owner | Verified USB capability and baseline | Choose color, apply, inspect physical result, restore. | Disconnect produces unknown outcome; no automatic retry. | FR-03, FR-06 |
| UC-03 | Read power; charger owner | Confirmed model and authorized source | Select port; inspect watts, source and timestamp. | Missing/stale remains explicit; user may choose demo. | FR-04, FR-05, FR-08 |
| UC-04 | Reuse preset; desktop user | Saved profile | Open offline, review compatibility, apply when ready. | Incompatible targets reject apply. | FR-07, FR-09 |

Verify through the [requirements](functional-requirements.md) and [test cases](../08-testing/test-plan.md).
