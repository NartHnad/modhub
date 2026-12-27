# Initial desktop screen specifications

**Status:** Proposed interaction draft for the v0.2.0 mock foundation and later hardware previews. No screens are implemented. Visual tokens and detailed layouts remain deferred.

| Screen | Required content and actions | Empty/error states | Verification |
| --- | --- | --- | --- |
| Dashboard | Device cards with model, transport, source, session state and capability availability; explicit demo choice | No devices invites discovery or labeled demo; each unavailable action explains why | FR-01/FR-02/FR-08; D1, X1 |
| Keyboard | Draft static color, explicit Apply, baseline/Restore status and pending outcome | No baseline disables writes; disconnect mid-command shows unknown outcome and requires inspection | FR-03/FR-06; K2, R1 |
| Charger | Port, watts, Direct/Bridge/Simulated badge and last valid sample time | Zero is valid; missing shows no measurement; stale keeps timestamp; disconnect revokes Live | FR-04/FR-05; C2, D1 |
| Profiles | Named presets, save/rename/open and target compatibility before explicit apply | Incompatible target cannot apply; failed save preserves the last committed profile | FR-07; P1, O1 |
| Settings/diagnostics | App/build identity, configured source, local preferences and reviewed export | Show actionable access errors; export preview excludes private fields | FR-09/NFR-07; S1, I1 |

Use keyboard-accessible controls, visible focus and text labels for status rather than color alone. Confirmation applies to actual hardware writes; editing a local draft does not write. Preserve independent session state so one disconnect cannot disable the other card. Detailed accessibility targets and design tokens need review before implementation.

Open questions: window minimum size, navigation layout, sampling/chart interval and bridge setup UX. Use the [functional requirements](../02-requirements/functional-requirements.md) and [data flow](../04-architecture/data-flow.md) as behavior owners.
