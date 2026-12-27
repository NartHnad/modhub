# Quality targets

All thresholds below are proposed engineering targets. No benchmark result is claimed. Validate with a release build and keep the actual measurements with the [test record](../08-testing/hardware-run-template.md).

|   ID   |   Attribute   | Proposed acceptance criterion                                                                                                                                           | Test |
| :----: | :------------: | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :--: |
| NFR-01 |    Startup    | Median time from process launch to usable dashboard ≤ 3 s across 10 warm starts. Hardware discovery continues asynchronously.                                          |  Q1  |
| NFR-02 |   Idle cost   | After 2 minutes of warm-up, average CPU ≤ 2% of total host capacity and mean private working set ≤ 150 MiB over 5 minutes. <br />Include app-owned WebView processes. |  Q1  |
| NFR-03 | Local response | At least 95 of 100 local tab switches render within 200 ms. Measure device latency separately.                                                                          |  Q1  |
| NFR-04 |   Freshness   | Mark data stale after max(5 s, 3 × expected sample interval). Use 5 s until the interval is measured. Disconnect revokes live status immediately.                      |  D1  |
| NFR-05 |    Recovery    | Across three unplug and reconnect cycles, correctly rediscover the device or report an actionable error. Never duplicate a session or replay a write.                   |  R1  |
| NFR-06 |   Isolation   | Preserve the other device session during disconnects. Complete an eight-hour combined soak without a crash or unhandled error.                                          |  B1  |
| NFR-07 |    Privacy    | No raw input, pairing data, serial numbers, full device paths or unique radio addresses in exported diagnostics.                                                        |  S1  |
| NFR-08 | Extensibility | Add a mock third device through registration and an adapter without modifying AULA or CUKTECH logic.                                                                    |  X1  |
| NFR-09 |    Offline    | Dashboard and saved settings open without network access. Report separately which hardware sessions reconnect offline.                                                  |  O1  |
| NFR-10 | USB discovery | Discover the reviewed USB target within 5 s of OS availability in all three K1 cycles on the reference PC. | K1 |
| NFR-11 | Reconnect timing | Within 10 s of OS availability in each R1 cycle, restore an authorized session or show an actionable error. Record enrollment delays separately. | R1 |
| NFR-12 | Core coverage | At least 80% line coverage of core policy/session logic; exclude generated bindings and record exclusions. Coverage does not replace S1/R1 assertions. | Q2 |
| NFR-13 | Persistence | After completed save and normal restart, profile name/values match exactly; failed saves preserve the previous committed version. | P1 |

Use the recorded Windows 11 x64 reference PC, power mode and release build for comparisons. Record CPU, RAM, OS build and tools with Q1; these are test conditions, not results.

If a resource target is missed, attach the measured values and explain whether to optimize or revise the target. Do not mark a missing measurement as passed.
