# File manager maintenance and dependency qualification

22 December 2026. Maintenance plan for the standalone file manager, beginning during backend development and continuing after release. Preserve the integrity guarantees and evidence in the [master validation plan](MASTER-VALIDATION.md).

## Review cadence

These are proposed maintenance intervals. Adjust them to release activity, available time and the importance of the findings.

| When | Work |
|---|---|
| Weekly | Review new upstream releases, security advisories and relevant fixes. Update the upstream review checkpoint and triage applicable findings |
| As soon as a serious issue is identified | Investigate potential data loss, false success, unauthorized mutation or security exposure. Disable an affected operation if necessary until a qualified correction is available |
| Monthly or when a material fix is available | Review pending dependency candidates and choose a controlled update batch |
| Before each release or relevant environment change | Run the affected deterministic regressions, compatibility checks and bounded endurance workload |
| Periodically after release | Repeat randomized workloads with fresh seeds, review diagnostics and compare performance baselines |

Maintenance reviews are development activities. Runtime service discovery and updates continue to follow the event-driven architecture.

## What to track

Maintain version, provenance, qualified capabilities and compatibility information for the actual runtime and build environment on each PC. The authoritative Rust dependency versions live in Cargo.lock and the pinned toolchain. Record the executable digest and signed package provenance for rsync. Record OS-managed library and service versions as part of qualification, including changes caused by ordinary system updates.

| Component | Review focus |
|---|---|
| rsync | Data integrity, source changes, I/O errors, partial transfers, temporary files, metadata, cancellation and security |
| Rust toolchain, libc, serde, serde_json and future crates | Security, API and ABI behavior, journal serialization, platform changes and transitive dependencies |
| GNU coreutils and hashing helpers | Exit semantics, byte verification, file read failures and executable behavior |
| Python and C test tools | Independent oracle correctness, injection behavior and test evidence |
| Linux kernel, filesystem implementations and storage stack | Rename and sync behavior, mount identity, permissions, I/O errors and filesystem-specific regressions |
| GIO/GLib/GVfs, UDisks2 and libarchive as enabled | File associations, Trash, event subscriptions, device actions, safe extraction and security |
| Wayland and portal integrations as enabled | Selection, clipboard, application lifecycle, file picker and authorization behavior |

Use official upstream release notes, Git history, public issue trackers and security advisories. Distinguish actual dependencies from reference projects such as Dolphin and Nautilus. Their fixes are additional sources of regression ideas. Resume from the [upstream defect checkpoints](upstream-defects/README.md) and record each applicable finding with its source, version, affected capability, severity and local fixture.

## Controlled update procedure

1. Identify the exact current qualified version, proposed version and reason for change. Inspect upstream changes and distribution patches between them. Preserve the known-good source, locks, executable identities and evidence.
2. Assess the affected operations, storage profiles, journal compatibility, security and runtime dependencies. Record the planned regression set. Convert applicable defects into permanent fixtures, including negative controls where necessary.
3. Prepare a candidate in repository-local isolated storage using verified sources, existing tools and an explicit candidate pin. Keep the existing qualified executable available. Follow AGENTS.md, including no installation and repository-only writes unless the user has explicitly authorized the dedicated test storage.
4. Build with locked dependencies. Establish the baseline against the previous qualified build and run the checker qualification, relevant copy-v1/AR cases and all affected later-gate cases against the candidate. Use the independent oracle and require actual fault confirmation. Compare expected inventories, historical receipts, live object identities and repeated recovery.
5. Run relevant seeded stress workloads and compare performance, resource trends, transfer counts and retained readback. Confirm affected filesystem profiles on both machines where applicable. For a dependency or protocol change affecting persistence, include existing unfinished and finalized journal fixtures and interrupted recovery. Track unavailable tests as open evidence.
6. Review the results, including unresolved failures and compatibility limits. Promote the candidate only when the affected qualification criteria pass. Update pins, hashes, dependencies documentation, verification ledger and changelog together. Record the previous qualified build and the recovery/rollback compatibility decision.

Small bug fixes can use targeted tests plus the affected invariant regressions. Changes to transfer, publication, cleanup, source removal or journal semantics may require broader requalification and additional home-drive testing. Select endurance duration according to the actual change and the [existing schedule](BACKEND-VALIDATION.md#extended-qualification-schedule).

## Release compatibility and rollback

- Preserve durable job and item identities, original manifests and unresolved recovery data across releases. State which journal versions each release can read and reconcile. Preserve original journal records during any qualified migration, and test interruption, low space and repeated recovery of the migration itself.
- Quiesce active mutations before switching backend versions. Coordinate worker ownership and recovery locks so two versions cannot concurrently reconcile the same job. Record the previous and new backend identities and compatible transfer executable.
- Keep a known-good build and its corresponding dependency pins available for rollback. Before reverting, confirm that the older build understands the current journal and recovery state. If compatibility is uncertain, preserve the evidence and stop affected mutations until a compatible recovery path is available.
- Rollback changes software versions. It must never automatically revert completed user file operations or delete unfamiliar recovery objects.
- Record startup, recovery and smoke-test results after activation. Review any unexpected change in qualified filesystem capabilities following OS updates. Treat storage or dependency combinations outside tested coverage according to the operation's capability contract.

## Operational diagnostics and ongoing verification

Use bounded, local diagnostic records for unexpected filesystem errors, nonzero worker exits, independent verification failures, unresolved recovery, slow operations and resource exhaustion. Capture software and mount capability information, job identifiers, relevant error codes and sufficient context for a synthetic reproducer. Keep user file contents, credentials and unnecessary personal paths out of general diagnostics. Retain unresolved recovery evidence as required by the operation contract. No external telemetry is needed for this plan.

Record baselines for small-file throughput, large-file throughput, comparison and hashing time, directory enumeration, peak and settled memory use, descriptors, child processes, journal size and cancellation latency. Compare like-for-like workloads, hardware, filesystem and integrity settings.

Investigate a new defect using disposable fixtures. Confirm the failure, add the regression, fix the relevant mechanism and rerun related cases. Reopen any gate whose evidence is invalidated. Review upstream defect collections as features expand and after release. Retain historical evidence under its original build/version identity.

Each file manager candidate must satisfy the [integration and release readiness rule](MASTER-VALIDATION.md#integration-and-release-readiness), including renewed Codex technical sign-off for affected gates and user release approval before promotion.

## Shell and desktop maintenance

The shell should also receive security fixes, compatibility checks following compositor, graphics or library updates, and corrections for actual functional or performance problems. A cosmetic dependency release or optional enhancement alone need not trigger an upgrade.

For shell changes, follow repository startup rules, locked builds, ordinary regression checks and relevant isolated protocol tests. Verify affected resident processes and native surfaces after restart where applicable. Preserve the signed-off Rev 0.1 baseline and historical evidence. The file manager shares this disciplined approach, with additional data-preservation, commit, fault, recovery and storage compatibility qualification for mutations.

## Maintenance review record

For each maintenance batch record:

- Date, previous build/runtime versions and candidate versions.
- Upstream references, affected capabilities, applicability and severity decisions.
- Added or updated regression fixture IDs.
- Actual commands, hardware, storage profiles, verified fault and inventory results, and unavailable cases.
- Performance and resource differences where relevant.
- Journal/read compatibility and rollback assessment.
- Promotion decision, new pins and outstanding follow-up.

Use the repository's existing FEATURES.md and CHANGELOG.md for concise evidence and significant changes. Store detailed research references with the relevant upstream checkpoint. This document establishes planned maintenance practices. It records no completed update or new qualification result.
