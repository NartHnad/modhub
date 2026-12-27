# Verification plan

**Run status** - All tests are pending.

A simulated pass covers application behavior only. Link each result to a copy of the [run template](hardware-run-template.md). The [hardware study](../03-research/technical-feasibility.md) defines K1, K2, C1 and C2 in detail.

| Test | Setup and action                                                                                                       | Pass condition                                                                                                                             |
| :--: | ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
|  K1  | Attach and remove the USB keyboard three times. Compare metadata using a normal account.                               | Exactly one intended device and a reviewed configuration endpoint can be selected each time. Record discovery separately if opening fails. |
|  K2  | Establish a saved baseline. Apply a single supported color, observe it and restore the baseline three times.           | Physical effect changes and returns each time. Normal typing remains functional. A UI preview alone fails this hardware test.              |
|  C1  | Confirm the model and open an authorized read session. Record setup requirements, data path and firmware.              | A matching source delivers a value tied to an identified port. Discovery or pairing alone is insufficient.                                 |
|  C2  | Compare 10 valid pairs against one displayed port. Observe the same port within 1 s; use two stable loads if possible.                | At least 9/10 absolute differences are ≤ max(1 W, 0.10 × reference W). No port swaps. Keep native and bridge results separate.                                     |
|  D1  | Replay missing, 0 W, 18 W, stale, disconnect and recovery. Switch to demo.                                             | Missing is distinct from zero. The last valid sample ages out under NFR-04. Demo data remains labeled.                                     |
|  P1  | Save and rename a preset. Restart and attach an incompatible target.                                                   | The saved name and values persist. The wrong target cannot receive them.                                                                   |
|  R1  | Disconnect mid-command and reconnect three times. Inject a late response from the old session.                         | No duplicate sessions, silent writes or accepted stale response. A blocked reconnect states why.                                           |
|  B1  | Run both physical devices for eight hours. Disconnect each separately and continue using the other.                    | No crash, UI freeze or disruption to the healthy device. Preserve only sanitized observations.                                             |
|  O1  | After setup, disable Internet access but leave local radios active. Relaunch and restore a preset in the UI.           | Settings remain available. Record hardware reconnect success per adapter. Do not claim offline enrollment.                                 |
|  S1  | Use test doubles for disabled operations, mismatched devices, stale sessions and sample diagnostic exports.            | Denied calls cause zero transport writes. Exports contain no private fields. Do not send trial control commands to the charger.            |
|  X1  | Add a third simulated device with a new status field.                                                                  | It can be registered and displayed without changes to either real adapter.                                                                 |
|  Q1  | Measure release startup, idle resource use and local interactions on the reference PC.                                 | Record raw results, setup and comparison against NFR-01 to NFR-03.                                                                         |
|  I1  | Install a release on a clean Windows account. Start without hardware, exercise mock mode, close, reopen and uninstall. | Setup guide works, app identifies its version and display source, no orphan process remains.                                               |

## Measurement and fixture details

- K1 records OS availability and discovery time over three cycles for NFR-10; R1 records ready or actionable-error time over three cycles for NFR-11.
- P1 includes failed-save injection: the previous committed name/values survive; a normal successful save and restart round-trips exactly (NFR-13).
- Q1 records reference CPU/RAM, Windows build, power mode, release commit, tooling and raw samples. Separate warm startup, idle and local UI interaction workloads as specified by NFR-01–NFR-03.
- Q2 is the planned automated core-coverage check: report line coverage ≥ 80%, exclusions and tool version for NFR-12; keep denied-write and session assertions independently required. It is pending like every other test.
- S1 also exercises malformed bridge samples and dropped/overloaded streams with test doubles; D1 checks provenance/freshness presentation without physical control commands.

## Planned CI checks

No CI configuration or application test suite exists yet. Once application code exists, run Rust formatting, linting and unit tests, TypeScript type checks and UI fixture tests on pull requests. Use a Windows job for packaging and a launch smoke test. Attach the release version and installer checksum. Check WebView2 packaging explicitly [T4](https://v2.tauri.app/start/prerequisites/) [T5](https://v2.tauri.app/distribute/windows-installer/). Record manual hardware tests separately. CI launch success cannot promote hardware support.
