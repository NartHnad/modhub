# ModHub

ModHub is a proposed Windows desktop application for configuring a keyboard and monitoring a charger from one local dashboard.

The first target setup is an AULA F87 Pro connected by USB and a CUKTECH 10 Ultra whose exact model is pending confirmation.

**Current milestone:** v0.1.0 — Discovery & Technical Research, in progress. No application or physical test results exist yet. See the [scope](vision-and-scope.md) and [roadmap](roadmap.md).

## Who benefits

A laptop user switches between typing, gaming and charging devices throughout the day. Today they may open a separate keyboard utility and check the charger display or a phone. A useful first screen should answer three questions.

1. Which devices are connected and what can I do with this connection?
2. Can I change the keyboard light and restore my previous setting?
3. Which charger port is reporting power, and how recent is the reading?

## First demonstration

Open the app, identify the keyboard and charger independently, apply one keyboard color, check one live port and restore the original color. Disconnect one device. The remaining control must keep working. If live telemetry is unavailable, the app should explain the cause and offer a labeled demonstration.

## Product evidence

| Outcome                      | Evidence required                                                           |
| ---------------------------- | --------------------------------------------------------------------------- |
| A usable keyboard control    | Three successful physical changes and restorations                          |
| Credible power display       | Time-aligned comparison with the specified port on the charger              |
| Resilient desktop experience | One device can drop out without interrupting the other                      |
| Extendable design            | Register a simulated third device without editing either production adapter |
