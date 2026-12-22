# Yazi defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/sxyazi/yazi
- Pinned HEAD `cc02615c7cfba9371273e16b911bfa0776f55a16`, 1,597 reachable commits. Selected public patches inspected; no upstream software execution.

### UP-YAZ001 — Asynchronous create and rename errors

Source: [67ab249341d511583c8eab8727825f3fb6688c1b](https://github.com/sxyazi/yazi/commit/67ab249341d511583c8eab8727825f3fb6688c1b). Detached create/rename futures now report failures to the notification path.

G7/G10. Separate acceptance from completion, preserve item identity and report actual failure after view closes. Pending.

### UP-YAZ002 — Orphaned Trash entries

Source: [89e32b59aace19f852bf62f2cb047d63945bccf0](https://github.com/sxyazi/yazi/commit/89e32b59aace19f852bf62f2cb047d63945bccf0). Linux Trash enumeration tolerates missing backing data for a parsed info entry instead of failing the entire enumeration.

G7. Exercise missing metadata or missing data with valid neighboring entries, no invented restore path or silent inventory loss. Pending.

### UP-YAZ003 — Ambiguous provider conflict result

Source: [e611de52840e6cc5585439bd9888600431e75b26](https://github.com/sxyazi/yazi/commit/e611de52840e6cc5585439bd9888600431e75b26). SFTP exclusive create and mkdir translate generic provider failure plus a successful metadata check to an existing-target error.

G2/G9. Verify ambiguous failure, changed target between failure and probe, actual conflict and permission failure; retain uncertainty and require explicit authority. Pending.

### UP-YAZ004 — Per-operation error context

Source: [5fe58ba2b1b0999f92ef292991256c151c97b16f](https://github.com/sxyazi/yazi/commit/5fe58ba2b1b0999f92ef292991256c151c97b16f). The scheduler adds context around copy/cut IO failures, moves unique-name selection into the operation and adjusts download completion interpretation.

G0/G1/G2/G6. Verify precise item and stage errors, late destination occupancy and completion polarity with independent negative controls. Pending.

### UP-YAZ005 — Link identity survives metadata following

Source: [c0c0877d42bc4395166de5960fcccce436d75a58](https://github.com/sxyazi/yazi/commit/c0c0877d42bc4395166de5960fcccce436d75a58). Metadata retains whether the original object was a symlink even when following it succeeds; orphan state uses the retained link attribute.

G3/G4. Distinguish links, targets, dangling targets and link-follow policy in inventory, verification and mutation. Pending.

## Resume

5 findings across 5 selected patches. Broader history and linked issue review remain open. Continue Solid.
