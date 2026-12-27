# ModHub Git commit plan

**Current milestone:** v0.1.0 — Discovery & Technical Research, in progress. This plan records intended changes, not completed hardware work. The documentation baseline is prepared on `docs/initialize-project-documentation`, created from `main`. No `develop` branch exists yet.

## How to use this plan

1. Complete this documentation baseline on `docs/initialize-project-documentation` and prepare a manual PR into `main`. Do not create another branch or a release tag during this task. After that PR is reviewed and merged, the maintainer may introduce `develop` for integrated work and topic PRs; the later sections describe that future workflow.
2. Use `type(scope): imperative summary` in English. Keep a behavior and its regression test together when practical. Use a separate test commit for broader scenarios. Only commit actions actually performed. Use the body for the reason and a real issue reference when available.
3. In the future release workflow, for each version prepare the listed release commit once after the feature PRs. For v0.1.0 this can be a changelog-only commit. From v0.2.0 onward synchronize app version metadata and tracked lockfiles where applicable. Use a short release branch if needed. For the last two sections the listed branch already serves that role.
4. In that future workflow, open one release PR from `develop` to `main` using **Create a merge commit**. Keep the history of long-lived branches connected. Record the exact reviewed release SHA. Tag only that merged commit after the appropriate checks. Merge `main` back into `develop` before the next cycle.
5. Do not publish raw device paths, credentials, serials, full Bluetooth addresses, pairing logs or keypresses. Redact evidence before staging. Keep all tags immutable once shared.

## Release map

| Version | Milestone | Evidence |
| --- | --- | --- |
| v0.1.0 | Discovery & Technical Research | Reviewed docs plus dated device findings or explicit blockers |
| v0.2.0 | Application Foundation | D1, S1, X1 with fixtures and Windows launch |
| v0.3.0 | AULA Keyboard Integration | K1, K2 |
| v0.4.0 | CUKTECH Charger Monitoring | C1, C2 on stated Direct or Bridge path |
| v0.5.0 | Combined Device Preview & Profiles | P1, D1, R1, O1, B1 |
| v1.0.0-rc.1 | Release Candidate | Packaged artifact, Q1, Q2, S1, X1, I1 and regression dispositions |
| v1.0.0 | First Stable Release | Hardware/combined checks plus passing Q1, Q2, S1, X1, I1 |
| v1.1.0 | VGN Mouse Integration | Dedicated model/capability study and tests, planned |
| v1.2.0 | Soundcore Integration | Dedicated model/capability study and tests, planned |
| v1.3.0 | Moondrop Integration | Dedicated product/transport study and tests, planned |

The [roadmap](../01-overview/roadmap.md) owns milestone scope and exit criteria. All future milestones are planned. Cross-device automation has no reserved version. If one device is blocked, continue independent work while deferring its support claim; update the roadmap before changing version order.

## Commit checklist

### v0.1.0 — Discovery & Technical Research: documentation baseline

- Current branch `docs/initialize-project-documentation` → `main` (manual PR)
- PR **Define the ModHub scope and verification criteria**

- [x] 01 · `chore(repo): configure ignore rules and exclude temporary artifacts`
- [x] 02 · `docs(product): define the MVP scope and release roadmap`
- [x] 03 · `docs(requirements): specify device capabilities and quality targets`
- [x] 04 · `docs(research): compare Windows integration options and cite evidence`
- [x] 05 · `docs(architecture): propose adapter boundaries and desktop framework`
- [x] 06 · `docs(testing): define acceptance cases and hardware run records`
- [x] 07 · `docs(repo): index the documentation and add the Git commit plan`

Use the audited documentation baseline. Stage the root files first if needed, then group files under `docs/01-overview`, `02-requirements`, `03-research`, `04-architecture` + `adr`, `08-testing` and finally `docs/README.md` + `docs/07-development/commit-plan.md`. Skip files already tracked without changes. Do not duplicate existing commits; group only actual changes.

The checked items describe prepared documentation content; suggested commit subjects are examples and Git history records the actual atomic groups. Hardware studies remain pending.

**PR scope** — Research snapshot. No installer or hardware support claim. Continue with the hardware studies before tagging.

### v0.1.0 — Discovery & Technical Research: hardware studies

- Branch `research/windows-hardware` → `develop`
- PR **Record Windows feasibility for AULA and CUKTECH**

- [ ] 08 · `chore(research): add a minimal Windows HID inventory probe`
- [ ] 09 · `docs(aula): record F87 Pro USB discovery and RGB feasibility`
- [ ] 10 · `chore(research): add a read-only BLE discovery probe`
- [ ] 11 · `docs(cuktech): record charger identity and telemetry access limits`
- [ ] 12 · `docs(research): update the capability matrix from hardware runs`

Keep optional probes under `tools/` and sanitized reports under `docs/08-testing/runs/`. Split the two devices into separate PRs if one is waiting for hardware. Discovery alone cannot verify RGB or live power. Do not claim K2/C2 passed before a physical run.

**Exit criteria** — K1 and C1 have a recorded outcome. Attempt K2 and C2 where possible. Each device needs a dated observation or an explicit blocker with a next step.

Release commit after review — `chore(release): prepare v0.1.0`.

### v0.2.0 — Application Foundation

- Branch `feature/desktop-foundation` → `develop`
- PR **Build the Windows dashboard with simulated adapters**

- [ ] 13 · `build(desktop): scaffold Tauri 2 with React and TypeScript`
- [ ] 14 · `feat(core): introduce device sessions and the adapter registry`
- [ ] 15 · `feat(mock): simulate keyboard and charger state changes`
- [ ] 16 · `feat(ui): display device status and telemetry source labels`
- [ ] 17 · `test(core): cover stale data, denied actions and a third mock device`
- [ ] 18 · `ci: check Rust, TypeScript and Windows launch on pull requests`

Keep UI code in `src/`, the Tauri host in `src-tauri/` and adapters in Rust modules. Introduce a Cargo workspace only when separate packages improve testing. Verify missing power, 0 W and stale power separately.

**Exit criteria** — D1, S1 and X1 pass with simulated devices. The Windows build launches and clearly labels the demo.

Release commit after review — `chore(release): prepare v0.2.0`.

### v0.3.0 — AULA Keyboard Integration

- Branch `feature/aula-usb-rgb` → `develop`
- PR **Support reversible USB lighting on AULA F87 Pro**

- [ ] 19 · `feat(hid): match the reviewed F87 Pro configuration interface`
- [ ] 20 · `feat(aula): apply and restore a static lighting preset`
- [ ] 21 · `feat(ui): add explicit color apply and restore controls`
- [ ] 22 · `test(aula): reject ambiguous endpoints and stale device sessions`
- [ ] 23 · `docs(aula): record USB compatibility and K1 and K2 results`

Use the actual board revision and wired mode. A working UI preview does not qualify. If a restore path is unavailable, merge discovery work only and hold the hardware tag. Do not add receiver or Bluetooth claims.

**Exit criteria** — K1 and K2 pass on the stated Windows build. Reconnect correctly three times. Change and restore one physical color three times and confirm normal typing.

Release commit after review — `chore(release): prepare v0.3.0`.

### v0.4.0 — CUKTECH Charger Monitoring

- Branch `feature/cuktech-power` → `develop`
- PR **Display read-only CUKTECH power with a verified source**

- [ ] 24 · `feat(charger): model port power, source and sample timestamps`
- [ ] 25 · `feat(cuktech): connect the verified read-only telemetry adapter`
- [ ] 26 · `feat(ui): show live, stale and unavailable charger readings`
- [ ] 27 · `test(charger): distinguish missing readings from zero watts`
- [ ] 28 · `docs(cuktech): publish the tested connection path and C1 and C2 results`

Confirm the label before using AD1204U in a claim. Identify the working path as Direct or Bridge. Simulated data stays labeled. If only a bridge works, name its dependency in the release. Never mark native BLE as verified from bridge results.

**Exit criteria** — C1 confirms an authorized reading on the exact charger. C2 passes on at least 9 of 10 aligned pairs from the same port under the tolerance in the test plan.

Release commit after review — `chore(release): prepare v0.4.0`.

### v0.5.0 — Combined Device Preview & Profiles

- Branch `feature/combined-preview` → `develop`
- PR **Persist profiles and isolate reconnects across devices**

- [ ] 29 · `feat(storage): add schema migrations for local profiles`
- [ ] 30 · `feat(profiles): save and restore named presets for compatible devices`
- [ ] 31 · `fix(core): discard stale replies and prevent write replay on reconnect`
- [ ] 32 · `test(profiles): cover offline startup and incompatible targets`
- [ ] 33 · `test(integration): exercise independent device disconnects`
- [ ] 34 · `docs(testing): record combined soak and offline results`

Use `fix(core)` only when correcting existing behavior. Otherwise use `feat(core)`. Record setup connectivity separately from steady-state use. Preserve the time of the last valid sample.

**Exit criteria** — P1, D1, R1, O1 and B1 pass. A named preset survives restart. Offline behavior is documented. Both devices work together for eight hours with independent disconnects.

Release commit after review — `chore(release): prepare v0.5.0`.

### v1.0.0-rc.1 — Release Candidate

- Branch `release/1.0.0-rc.1` → `develop`
- PR **Package the first Windows release candidate**

- [ ] 35 · `ci(release): package Windows builds and generate checksums`
- [ ] 36 · `docs(release): document installation and supported configurations`
- [ ] 37 · `chore(deps): review dependency notices for distribution`
- [ ] 38 · `docs(testing): record candidate benchmarks and installer checks`

Test the exact candidate artifact. If the candidate fails, fix it on a topic branch and prepare `v1.0.0-rc.2`. Publish each candidate under a fresh tag. Record post-build observations on the release or in the next documentation PR.

**Exit criteria** — A Windows installer is built for the candidate commit. Q1, Q2, S1, X1 and I1 are recorded alongside the two-device regression results. Every failure has an explicit disposition before stable release.

Release commit after review — `chore(release): prepare v1.0.0-rc.1`.

### v1.0.0 — First Stable Release

- Branch `release/1.0.0` → `develop`
- PR **Publish the first verified two-device release**

- [ ] 39 · `docs(release): finalize hardware support and known limitations`
- [ ] 40 · `chore(release): prepare v1.0.0`

Keep version updates and the changelog in the final commit. Test the final build after any metadata or code change. If a required check fails, hold publication and return to a candidate. Never move an existing public tag.

**Exit criteria** — Both device previews and the combined preview pass. Q1, Q2, S1, X1 and I1 pass for the release build. Recheck the final installer, checksums, release notes and tested hardware list.

## Later device milestones

For v1.1.0, v1.2.0 and v1.3.0, first document identity, transport, permitted capabilities, privacy and recovery tests. Add an adapter and UI only after feasibility review. Concrete implementation commits are deferred until those studies exist.

## Current branch commands

Run from the repository root. Confirm the expected branch and review existing staged changes first. Stage only the specific logical paths; the example applies when those paths have actual changes.

```bash
git status --short --branch
git branch --show-current
git diff -- README.md
git add -- README.md
git diff --cached --stat
git diff --cached
git diff --cached --check
git commit -m "docs(readme): introduce ModHub vision, features and technology stack"
git push -u origin docs/initialize-project-documentation
```

Skip unchanged/already committed files. Preserve unrelated staged entries. Use English Conventional Commits and keep tests with their behavior when appropriate. No empty commits, history rewriting or force pushes. A push is not a release or a merged PR.

## Future branch and release workflow

After manual merge of this baseline, the maintainer may introduce `develop` from reviewed `main` and branch future research/features from it. Do not bootstrap it as part of documentation initialization. See [Git workflow](git-workflow.md).

Future release PRs go from integrated work into `main` with review and suitable checks. Only a separate authorized release action may tag the reviewed merge SHA or publish artifacts. Never move existing public tags. Additional candidate versions require fresh tags after their own checks. A v0.1.0 documentation merge is not evidence that hardware research is complete.

For a future patch, start from the appropriate reviewed release, keep a defect and regression check together, and synchronize the fix into ongoing development through review. Do not include unrelated unreleased device work. Branching and tagging procedures should be made concrete when release automation exists.

## Pull request body

```markdown
## Goal
Describe the user-visible change and link the actual issue.

## Scope
- Changed modules
- Deferred work or known limitations

## Verification
- [ ] Automated checks, or an explanation of why they do not apply
- [ ] Test IDs with results and a sanitized evidence link
- [ ] Build, OS, model, firmware and transport for hardware changes
- [ ] Source labeled Direct, Bridge or Simulated where applicable

## Recovery
Describe how to revert the software change and restore any affected setting.
```
