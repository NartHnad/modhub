# Device integration research guide

**Status:** Proposed contributor workflow, not a plugin SDK or working integration guide.

1. Confirm the owned unit's exact model, revision, visible firmware, region and connection mode. Assign a local alias; retain private identifiers only in local diagnostics.
2. Review vendor documentation and upstream reports; record source revision and license before dependency adoption. Use owner-authorized supported access. Unavailable authorization is a blocker to record.
3. Separate discovery, communication and successful capability control. Define a test and recovery path for each proposed operation before a physical experiment.
4. For AULA, prioritize wired K1/K2 and a known restore baseline. For CUKTECH, prioritize model confirmation and read-only C1/C2; keep Direct and Bridge separate. Charger settings and firmware remain excluded.
5. Add mock fixtures at the [adapter boundary](../04-architecture/plugin-architecture.md) before implementation. Do not infer physical support from fixture results.
6. Record actual runs using the [template](../08-testing/hardware-run-template.md). Sanitize records, review outcomes, then update the [matrix](../02-requirements/capability-matrix.md) only for matching combinations.

Open questions include a matching AULA configuration collection, a reviewed reversible operation and the charger's authorized data path. No transport messages, hardware identifiers or firmware versions are assumed here.
