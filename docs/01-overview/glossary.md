# ModHub glossary

## Product and settings

| Term                                   | Meaning in ModHub                                                                                                                                                                    |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **MVP** (Minimum Viable Product) | The first usable scope. Its hardware goals are one reversible keyboard lighting change and a timestamped power reading from one charger port.                                        |
| **Windows-first**                | Windows 11 x64 is the reference environment for the first build. Each additional operating system needs a separate verification run.                                                 |
| **Local-first**                  | The app keeps settings on the computer and can open them offline. Initial device enrollment and reconnecting without Internet access are separate test cases.                        |
| **Device capability**            | One operation a specific device can perform under a given configuration, such as applying a static color over USB. Firmware and connection mode can change the available operations. |
| **Profile**                      | A named group of settings for a device or use case. The first version only needs a single-device profile.                                                                            |
| **Preset**                       | A saved set of values a user can apply, such as a blue lighting preset. Saving a preset locally leaves the hardware unchanged until the user applies it.                             |
| **Baseline**                     | The device setting observed before a change. Record it before testing whether the original setting can be restored.                                                                  |
| **RGB** (Red, Green, Blue)       | The three color components used to specify keyboard lighting. A preview shows the intended color. A physical check confirms the keyboard changed.                                    |
| **Keymap / remapping**           | A keymap assigns actions to keys. Remapping changes those assignments. Record whether the mapping lives in Windows or in the keyboard's memory.                                      |
| **Macro**                        | A sequence of actions assigned to a trigger. Macro support requires its own verification, separate from lighting and key remapping.                                                  |

### Terms for future devices

| Term                                      | Meaning in ModHub                                                                                                                              |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| **DPI** (Dots Per Inch)             | A common label for mouse sensitivity. For a mouse adapter, record how many movement counts the sensor reports per inch at each setting.        |
| **EQ** (Equalizer)                  | A set of adjustments to audio frequency bands. A local EQ profile and an earbud's onboard setting can have different effects.                  |
| **ANC** (Active Noise Cancellation) | A headphone or earbud function that uses microphones and signal processing to reduce ambient noise. Track control availability for each model. |

## Hardware and connections

| Term                                                             | Meaning in ModHub                                                                                                                                                                                     |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Model / hardware revision**                              | The product identifier and physical design revision. Record the label on the actual unit. The charger model code `AD1204U` is a research candidate until confirmed.                                 |
| **Firmware**                                               | Software that runs on the device. A firmware change can affect compatibility, so record the version when visible and rerun affected tests after an update.                                            |
| **Transport**                                              | The communication path between the app and a device. Wired USB, a USB radio receiver and Bluetooth are separate paths for compatibility testing.                                                      |
| **Device protocol**                                        | The rules that give device messages meaning. A working transport alone cannot tell ModHub which value represents a port's power.                                                                      |
| **USB HID** (Universal Serial Bus, Human Interface Device) | A USB device class that exchanges structured reports. A keyboard can expose separate functions for typing and configuration.                                                                          |
| **HID report**                                             | A structured HID message. Input reports carry data to the host, output reports carry data to the device, and feature reports can expose settings.                                                     |
| **VID / PID** (Vendor ID / Product ID)                     | A pair of identifiers used to narrow down candidate USB devices. Two units of the same product can share this pair.                                                                                   |
| **Usage page / usage**                                     | HID identifiers for a category and a function within that category. They help distinguish functions exposed by the same device.                                                                       |
| **Top-level collection**                                   | A group of related HID controls that Windows can expose separately. Windows reserves standard keyboard input collections for system use.                                                              |
| **Configuration endpoint**                                 | ModHub's term for the reviewed interface or collection used to access a setting. In this document it describes a logical access point, distinct from a numbered USB endpoint.                         |
| **Device path**                                            | An OS-provided address used to open a particular interface. Resolve it again after reconnecting and omit it from shared logs.                                                                         |
| **2.4 GHz receiver**                                       | A USB dongle that communicates wirelessly with the peripheral. The app may see a USB HID interface while the peripheral uses a radio link. Test this mode separately from Bluetooth.                  |
| **BLE** (Bluetooth Low Energy)                             | A Bluetooth technology under evaluation for reading charger data. Discovery, authorization and access to a measurement are separate steps.                                                            |
| **GATT** (Generic Attribute Profile)                       | The Bluetooth profile that organizes data into services and characteristics. A service groups related functions. A characteristic exposes a value and its permitted operations.                       |
| **Enrollment / pairing**                                   | Enrollment is the initial setup needed to use a device with an app or account. Bluetooth pairing establishes a relationship between peers. A device may also require application-level authorization. |
| **Read-only monitoring**                                   | ModHub observes measurements without changing charging modes, output limits or firmware. This describes the application's allowed operations.                                                         |

## Desktop architecture

| Term                                        | Meaning in ModHub                                                                                                                                                                        |
| ------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Tauri**                             | The proposed desktop framework that hosts the web-based interface and connects it to Rust code. The user opens a desktop application.                                                    |
| **WebView / WebView2**                | An embedded browser component that renders the React interface inside the application window. WebView2 is the Windows component used by the proposed Tauri build.                        |
| **IPC** (Inter-Process Communication) | The messaging boundary between the WebView and the Rust host. The UI requests an operation by name. Rust validates the arguments before the adapter can act.                             |
| **Command**                           | A named operation the frontend asks Rust to perform, such as `list_devices` or `apply_color`. These names illustrate the proposed API.                                               |
| **Event / channel**                   | An event announces an occasional change, such as a disconnect. A channel carries an ordered stream, such as successive power samples.                                                    |
| **Tauri capability**                  | A permission scope for windows or WebViews. The Rust core separately checks the target device, session, allowed operation and hardware evidence.                                         |
| **Rust core**                         | The application logic that owns device sessions, checks policy and routes requests to adapters.                                                                                          |
| **Device manager**                    | The part of the core that tracks connected devices, coordinates sessions and prevents two active writers from controlling the same device.                                               |
| **Adapter**                           | A module that translates a ModHub operation into behavior for a device model or data source. Use this term for ModHub integration code and reserve *driver* for OS or vendor software. |
| **Static plugin**                     | An adapter compiled and shipped with ModHub. Adding one requires a new build.                                                                                                            |
| **Adapter registry**                  | The list of available adapters and their matching rules. Ambiguous matches keep device controls unavailable.                                                                             |
| **Mock device**                       | A software stand-in that produces repeatable observations and errors. It can test the interface without physical hardware.                                                               |
| **Modular monolith**                  | A single application distribution whose modules have separate responsibilities. Device adapters, session management and storage can evolve independently.                                |
| **Hexagonal architecture**            | A design that puts interfaces around the core so hardware and storage implementations can be replaced with test doubles.                                                                 |
| **hidapi / btleplug**                 | Proposed Rust libraries for HID access and BLE communication respectively. Each model still needs an adapter that understands its protocol.                                              |
| **Tokio**                             | A Rust runtime proposed for asynchronous tasks such as BLE sessions. Long-lived blocking HID reads use a separate worker in the proposed design.                                         |
| **SQLite**                            | An embedded database proposed for local profiles and schema versions. Live readings stay in memory unless the user enables history.                                                      |

## Device sessions

| Term                      | Meaning in ModHub                                                                                                              |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| **Discovery**       | Finding a candidate device. USB enumeration and a BLE scan are two ways to discover candidates.                                |
| **Session**         | One period of communication between an adapter and a particular device. Reconnecting creates a new session ID.                 |
| **Connected**       | A communication path is open. Some operations may still require authorization or a successful capability check.                |
| **Ready**           | The current session can perform the requested operation. Readiness is specific to that operation.                              |
| **Disconnected**    | The communication path has closed. Clear pending writes and remove the live indicator immediately.                             |
| **Stale response**  | A reply from an earlier session. The core discards it even if it arrives just after a successful reconnect.                    |
| **Unknown outcome** | A command was sent, but the connection closed before its result could be confirmed. Check the physical device before retrying. |

## Charger telemetry

**Telemetry** is the stream of time-stamped observations reported by a device or data source. Describe each observation along three independent dimensions.

| Dimension           | Labels                                     | Interpretation                                                                                                              |
| ------------------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------- |
| **Source**    | `Direct`, `Bridge`, `Simulated`      | ModHub received the value from the device, through a configured intermediary, or from a software fixture.                   |
| **Freshness** | `Live`, `Stale`                        | A live reading is recent enough for an active session. A stale reading is retained for context with its original timestamp. |
| **Value**     | `0 W`, a nonzero measurement, or missing | Zero is a valid measurement. A missing value means no usable measurement was supplied.                                      |

| Term                                | Meaning in ModHub                                                                                                                                           |
| ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Port**                      | A physical charger output, such as USB-C1. A per-port reading and total charger output measure different things.                                            |
| **Sample**                    | One observation carrying a device ID, session ID, port, source, timestamp and optional measurement.                                                         |
| **Power / voltage / current** | Electrical power is measured in watts (W), voltage in volts (V) and current in amperes (A). Keep the quantity and unit together in the UI and test records. |
| **Sample interval**           | The expected time between readings from the same source. It can differ from the UI refresh interval.                                                        |
| **Freshness limit**           | The proposed NFR-04 threshold is the greater of five seconds and three expected sample intervals. Use five seconds until the interval is known.             |
| **Aligned pair**              | An app reading and a reference display reading from the same port, observed within one second of each other for test C2.                                    |
| **Tolerance**                 | The maximum accepted absolute difference for an aligned pair. C2 proposes the greater of 1 W and 10% of the displayed power.                                |

## Verification and release

The following labels describe a capability on one tested configuration. They do not describe whether the device is currently connected.

| Matrix result  | When to use it                                                                                                                      |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `Unverified` | No matching ModHub run establishes the result. A vendor feature or community demonstration can motivate a test.                     |
| `Blocked`    | A specific prerequisite prevents a meaningful test. Record the blocker and next step.                                               |
| `Failed`     | The test ran and missed its acceptance criterion. Keep the observed result and configuration.                                       |
| `Verified`   | A matching run passed and has a link to sanitized evidence. Record the model, firmware, connection, Windows build and ModHub build. |
| `Disabled`   | Product policy excludes the operation. Charger setting changes are an example.                                                      |

| Term                                         | Meaning in ModHub                                                                                                                             |
| -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| **Acceptance criterion**               | An observable condition for passing a test. K2 requires the physical keyboard to change color and return to its baseline across three cycles. |
| **Sanitized evidence**                 | A test record stripped of credentials, serial numbers, full device paths, Bluetooth addresses and other private identifiers.                  |
| **Smoke test**                         | A short check that a build installs or opens successfully. Hardware claims require separate device tests.                                     |
| **Soak test**                          | A sustained run that checks stability over time. B1 proposes eight hours with both devices and independent disconnects.                       |
| **CI** (Continuous Integration)        | Automated checks on proposed code changes, including builds and tests. Mark results from simulated fixtures separately from hardware runs.    |
| **Release gate**                       | The evidence required before a version can make its stated claims. A bridge result qualifies only the tested bridge path.                     |
| **RC** (Release Candidate)             | A build proposed for stable release, pending final checks of the packaged application and supporting evidence.                                |
| **ADR** (Architecture Decision Record) | A document that captures a design choice, its alternatives, consequences and review criteria. A proposed ADR is still under evaluation.       |

## Reading project IDs

| Example                                 | Look it up in                                                           | Meaning                                                                                                |
| --------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `FR-03`                               | [Functional requirements](../02-requirements/functional-requirements.md) | A behavior the user should be able to request.                                                         |
| `NFR-04`                              | [Quality targets](../02-requirements/non-functional-requirements.md)     | A measurable quality or operating constraint.                                                          |
| `K-02`, `C-02`                      | [Capability matrix](../02-requirements/capability-matrix.md)             | A keyboard or charger capability with a defined connection and priority.                               |
| `K2`, `C2`, `P1`                  | [Test plan](../08-testing/test-plan.md)                                  | Test cases for RGB restoration, port power comparison and preset persistence.                          |
| `P0`, `P1`, `Later`, `Excluded` | [Product scope](vision-and-scope.md) and the matrix priority column      | Required for the relevant release claim, eligible for a follow-up, deferred or outside scope.          |
| `C2`, `D1`                          | [Evidence register](../03-research/references.md)                        | Reference IDs when used in the evidence column. Qualify them as *source C2* or *test C2* in prose. |
| `ADR-0001`                            | [Decision records](../adr/README.md)                                     | The proposed desktop framework decision.                                                               |

**Traceability example.** Requirement `FR-03` describes the intended color change. Capability `K-02` limits that claim to a wired keyboard. Test `K2` checks the physical result. Link the completed run to the matrix before changing its status to `Verified`.
