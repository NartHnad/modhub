# Vision and scope

**Status:** Proposed. The first usable build spans planned v0.2.0–v0.5.0 previews; these features are not completed v0.1.0 deliverables. See the [roadmap](roadmap.md).

| Workstream | First usable build                                                         | Deferred                                                                   |
| ---------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Platform   | Windows 11 x64 reference computer, local account                           | Windows 10 compatibility and other OS releases require their own test runs |
| Keyboard   | USB detection, one reversible lighting change                              | Receiver, Bluetooth, remapping and macros                                  |
| Charger    | Identity, authorized read-only monitoring of one port, time of last sample | Additional ports, temperature and history                                  |
| Dashboard  | Connection state, source labels and independent error handling             | Cross-device rules, tray automation                                        |
| Settings   | One named local preset, explicit apply and restore                         | Cloud synchronization and sharing                                          |
| Delivery   | One installer and a tested setup guide                                     | Marketplace and dynamic third-party plugins                                |

## Boundaries

- Exclude firmware flashing, charger mode changes, protocol switches and output limits.
- Do not log keystrokes or expose arbitrary HID/BLE writes from the WebView.
- Restrict demonstration data to a named simulated device. Never replace missing live data silently.
- Local settings must work offline. Report online enrollment requirements separately from runtime access.
- A one-device preview is useful if the other adapter is blocked. Reserve the two-device claim for a successful combined test.

[Priority matrix](../02-requirements/capability-matrix.md)
