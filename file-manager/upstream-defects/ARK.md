# Ark defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/KDE/ark
- Pinned HEAD `619fbbc7f065fa6e8332e9581ec3a9508f582a9c`, 5,891 reachable commits. Selected public patches inspected; no upstream software execution.

### UP-ARK001 — Archive conflict decisions and lifetime

Source: [e401e67288fc4d6873c4eb72534979decd99618a](https://github.com/KDE/ark/commit/e401e67288fc4d6873c4eb72534979decd99618a). The CLI bridge retains batch skip/overwrite choices and responds to subsequent prompts. The inspected patch uses shared flags; our requirement scopes authorization to the actual operation.

G8. Exercise unrelated sequential and simultaneous jobs, conflicting entry types and cancellation; verify no policy leakage. Pending.

### UP-ARK002 — Existing directory and file preservation

Source: [7e3d11a44b4873083ed3093cca164f268f4985cf](https://github.com/KDE/ark/commit/7e3d11a44b4873083ed3093cca164f268f4985cf), [189f1f4e411086d996d4e581c425a380d160b899](https://github.com/KDE/ark/commit/189f1f4e411086d996d4e581c425a380d160b899). Extraction dialog handles an already existing single top-level folder; libarchive integration detects an existing file conflicting with a directory entry and prompts or skips.

G8. Qualify existing tree, file/directory type mismatch, late occupancy and explicitly refused replacement with independent output inventory. Pending.

### UP-ARK003 — Whitespace in entry names

Source: [360f9ae1813bc0aca0e833e589b29b20ca5a5de8](https://github.com/KDE/ark/commit/360f9ae1813bc0aca0e833e589b29b20ca5a5de8). The external 7z listing parser stops trimming leading and trailing whitespace from names.

G8. Use valid names containing spaces and verify exact entry identity through listing, selection and extraction. Pending.

### UP-ARK004 — Archive-specific name representation

Source: [9e2ea2e1634084f87c9fe59de0d6357b247c5858](https://github.com/KDE/ark/commit/9e2ea2e1634084f87c9fe59de0d6357b247c5858). Libzip lookup, rename and copy use the archive's separator representation consistently.

G8. Check distinct native entry identities and explicit mapping into supported filesystem names; reject ambiguous mapping. Pending.

### UP-ARK005 — Progress units reflect available size evidence

Source: [77553f2ec82a13f6bbbe5709f44f65bca83a7fc6](https://github.com/KDE/ark/commit/77553f2ec82a13f6bbbe5709f44f65bca83a7fc6). Extraction distinguishes known uncompressed byte totals, compressed stream position and entry-count progress, with sparse sizes considered.

G8/G10. Verify unknown totals, sparse entries, selected subsets and final error after full reported progress. Completion requires independent result evidence. Pending.

## Resume

5 findings across 6 selected patches. Broader history and linked issue review remain open. Continue cross-component consolidation.
