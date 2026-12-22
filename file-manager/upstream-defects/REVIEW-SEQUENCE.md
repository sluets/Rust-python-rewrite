# Rsync review sequence · 22 December 2026

Work through one topic at a time, as requested by the user. Review published changes and existing local contracts with a focus on defensive maintenance and data preservation. The earlier automated safety interruption left the detailed review of these topics unfinished. Keep the existing [rsync checkpoints](RSYNC.md) and [master validation plan](../MASTER-VALIDATION.md) as the source for findings and requirements. This tracker records progress through the topics, while broader history and issue review continue separately.

| Order | Topic | Status |
|---:|---|---|
| 1 | Directory descriptor handling and lifetime | Initial review recorded, UP-RS017 |
| 2 | Source path validation during transfers | Initial review recorded, UP-RS018 |
| 3 | Destination path containment | Initial review recorded, UP-RS019–20 |
| 4 | Symlink handling and recursive traversal | Initial review recorded, UP-RS021–23 |
| 5 | Temporary-file ownership and cleanup | Initial review recorded, UP-RS024–26 |
| 6 | Permission and metadata updates | Initial review recorded, UP-RS027–30 |
| 7 | Directory rename and removal during active jobs | Initial review recorded, UP-RS031–32 |
| 8 | Filesystem and mount identity changes | Initial review recorded, UP-RS033–34 |
| 9 | Existing upstream regression tests | Initial review recorded, UP-RS035 |
| 10 | Map findings to backend validation gates | Initial consolidation recorded, all 35 findings mapped |

## Item 1 · Descriptor lifecycle

Two historical rsync descriptor leaks were reviewed, including an empty-file branch and a failed temporary-file creation branch. Both fixes are included in the pinned history. The Rust coordinator owns its directory descriptors through File and uses close-on-exec. Its source and staging directory handles remain live during the worker call. The main outstanding requirements are bounded descriptor use, releasing handles on every failure/cancellation path, and preserving enough descriptor capacity to journal and recover after resource exhaustion. See UP-RS017 for the proposed regression family.

No local tests were run for item 1.

## Item 2 · Source validation

Reviewed three historical changes relating to a shrinking source and source-removal refusals. The accepted manifest must describe the selected file, and later move operations must revalidate source identity and content before removal. Current copy-v1 has independent size/hash and operation-start stamp checks. Selection-time file identity remains a future integration requirement. UP-RS018 maps these requirements to G1 and G6 and consolidates the earlier source-change fixtures. No local tests ran.

## Item 3 · Destination containment

Reviewed two historical destination handling patches, both included in the pinned history. A successful payload transfer must still fail if final placement fails. An unreadable occupied destination remains protected by the conflict contract. Current publication uses directory handles and atomic no-replace; durability and live destination binding remain qualification requirements. UP-RS019–20 extend existing G1 and later gate fixtures. No local tests ran.

## Item 4 · Symlinks and recursive traversal

Reviewed three pinned-history fixes for invalid link target values, stalls in directory-only hierarchies and separate link/directory timestamp policy. UP-RS021–23 map these to G3/G4 and preserve the explicit link-object and traversal contracts. No local tests ran.

## Item 5 · Temporary-file ownership and cleanup

Reviewed three historical fixes for partial-file timestamp handling, retaining the original failure through secondary cleanup errors and failed partial-storage creation. UP-RS024–26 add retry completeness, failure provenance and storage failure coverage. Existing worker and coordinator cleanup requirements remain open. No local tests ran.

## Item 6 · Permission and metadata updates

Reviewed four historical patches for timestamp precision, metadata ordering, hardlink attribute handling and incomplete attribute enumeration. Current verifier group comparison also needs a qualified inheritance profile before generalizing beyond private fixtures. UP-RS027–30 record proposed cases. No local tests ran.

## Item 7 · Directory lifecycle

Reviewed three historical/post-pin patches (selected portions of the backup change). UP-RS031–32 cover delayed deletion queue failures, accurate deletion statistics, directory backup inventory and incomplete backup results. Current copy-v1 retains directory identity checks; directory mutation and later destructive batches await their gates. No local tests ran.

## Item 8 · Filesystem and mount identity

Reviewed three historical filesystem boundary changes plus pinned rsync behavior and the coordinator/harness identity representation. Current rsync one-filesystem handling considers same-device bind mounts part of the same filesystem, so it cannot by itself satisfy our nested-mount policy. UP-RS033–34 distinguish traversal boundaries, active mount identity, persistent volume evidence and remount readback. No local tests ran.

## Item 9 · Existing upstream regression tests

Enumerated 376 pinned test script paths and read six additional regression sources. UP-RS035 maps source mutation, read-only metadata, sparse allocation, group inheritance, hardlink failure and long-name tests to our stricter local oracle. No tests executed.


## Item 10 · Gate consolidation

All 35 finding IDs mapped in [RSYNC-COVERAGE.md](RSYNC-COVERAGE.md), with eight current qualification mechanism families, related existing registered cases and remaining fixture requirements. All ten initial topic reviews are checkpointed. Broader rsync and upstream history review and local qualification remain open.
