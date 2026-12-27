# Hardware run - replace with test ID and date

Copy this file for each run. Use a local alias such as KBD-01. Redact unique identifiers and pairing data before committing.

| Field                                               | Value                       |
| --------------------------------------------------- | --------------------------- |
| Test ID and result                                  | Pending                     |
| Date, time zone and tester                          |                             |
| ModHub version and commit                           |                             |
| Windows edition, build and adapter driver           |                             |
| Model, hardware revision and firmware               |                             |
| Transport, region and enrollment state              |                             |
| Source                                              | Direct / Bridge / Simulated |
| Reference app or display, port and measurement unit |                             |
| Preconditions and original setting                  |                             |
| Expected outcome                                    |                             |
| Observed outcome and recovery                       |                             |
| Evidence link and next action                       |                             |

## K1 and K2 — keyboard

| Cycle | VID/PID and usage pair | Config endpoint opened | Applied color seen | Restored | Typing OK |
| ----- | ---------------------- | ---------------------- | ------------------ | -------- | --------- |
| 1     |                        |                        |                    |          |           |
| 2     |                        |                        |                    |          |           |
| 3     |                        |                        |                    |          |           |

## C1 and C2 — charger

Record the data path, the port and both observation times within one second. Use watts throughout. Difference = abs(app watts − reference watts). Tolerance = max(1 W, 0.10 × reference W). Repeat missing or unaligned observations and keep the reason in the notes. A confirmed 0 W is valid.

| Pair | Reference time | App time | Port | Display W | App W | Difference W | Tolerance W | Result |
| ---- | -------------- | -------- | ---- | --------- | ----- | ------------ | ----------- | ------ |
| 1    |                |          |      |           |       |              |             |        |
| 2    |                |          |      |           |       |              |             |        |
| 3    |                |          |      |           |       |              |             |        |
| 4    |                |          |      |           |       |              |             |        |
| 5    |                |          |      |           |       |              |             |        |
| 6    |                |          |      |           |       |              |             |        |
| 7    |                |          |      |           |       |              |             |        |
| 8    |                |          |      |           |       |              |             |        |
| 9    |                |          |      |           |       |              |             |        |
| 10   |                |          |      |           |       |              |             |        |

**Decision** — Record passing pairs out of 10, observations excluded, final outcome, exact scope of any compatibility claim and who reviewed it. Mark blocked cases separately. Do not publish unredacted screen captures.

## Timing, automation and review

For K1/R1, record OS availability, observation time and elapsed seconds for each cycle; evaluate NFR-10/NFR-11. For Q1/Q2, record CPU/RAM, power mode, build, tool versions, raw metrics and coverage exclusions in the run record. Mark Simulated results separately from physical results.

Record reviewer, evidence redactions, Passed/Failed/Blocked/Pending outcome and the exact tested combination. Template blank cells are intentional input fields, not completed observations. Never replace a missing result with an assumed pass.
