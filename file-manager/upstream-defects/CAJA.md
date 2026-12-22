# MATE Caja defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/mate-desktop/caja
- Local partial clone: `raw/caja`, no checkout.
- Retrieved HEAD: `205c9c78e8b5451c58e644399748b1ef06f343e6`, 7 December 2026.
- 1,843 commits reachable from HEAD. Two bounded subject searches (up to 40 results each), four relevant patches inspected. No upstream build or tests. Caja shares significant ancestry and behavior with Nautilus. Deduplicate by mechanism.

## Findings

### UP-CAJA001 — Trash restore uses internal name instead of original name

Source: [a61bfefe4917665546c2957fd1d6adc1b610fa3e](https://github.com/mate-desktop/caja/commit/a61bfefe4917665546c2957fd1d6adc1b610fa3e), 27 May 2026; linked [issue 1854](https://github.com/mate-desktop/caja/issues/1854).

Restore destination construction used the internal Trash item name and could lose the original basename from .trashinfo. The fix reads the original path attribute and builds the destination using its basename. This overlaps GVfs volume-relative metadata and long-name findings, and adds a Caja case for restore name reconstruction.

Applicability: D, G7, related D11–12, N50–52, UP-GVFS003, UP-GIO006.

Proposed fixture: restore names with spaces, percent signs, Unicode and non-UTF-8 bytes on a supported destination. Validate metadata decoding exactly once, retain the original path and restore collision policy. Include missing, malformed and malicious escaping original paths, and same basename from two volumes. Unknown metadata must never authorize removal or overwrite. Pending.

### UP-CAJA002 — special characters crash Trash restore lookup

Source: [b2737bb68c81e4095aa14c94fc93eb2acdd00ce0](https://github.com/mate-desktop/caja/commit/b2737bb68c81e4095aa14c94fc93eb2acdd00ce0), 7 February 2016.

An original Trash path was URL-decoded as text before being passed to filesystem path handling. A filename such as literal `%s` could therefore be misinterpreted or crash the lookup. The fix passes the stored path according to the metadata API's documented representation instead of applying an extra decode. The exact encoding rules still need checking against the relevant Trash specification and GVfs behavior.

Applicability: D/E, G7 raw-name handling and metadata parsing, related S07, N11–14 and UP-CAJA001.

Proposed fixture: literal percent sequences, percent-encoded separators, invalid escape sequences, plus sign, newline, Unicode normalization variants and raw non-UTF-8 filename bytes. Test valid metadata decode once, reject invalid or escaping metadata safely, and check exact restored raw name or explicit Unsupported. Preserve payload and occupied destination on any ambiguity. Pending.

### UP-CAJA003 — safe-to-remove notification after failed eject

Source: [f84970875ea6ac80f47e8fea1eeada7550f7a706](https://github.com/mate-desktop/caja/commit/f84970875ea6ac80f47e8fea1eeada7550f7a706), 31 December 2017.

Caja could display an eject success notification while the asynchronous unmount/eject returned an error. The patch conditions notification on success. This corroborates UP-GVFS004 and UP-NEMO002.

Applicability: D/F, G9/G10. Reuse one shared eject regression family with independent implementations as evidence rather than duplicating equivalent fixtures.

Proposed case: failed unmount, failed eject, cancellation, busy filesystem and stale completion callback all suppress success state. A delayed successful flush/eject keeps the device visibly busy until completion. Verify actual mount state, device generation and notifications in every window. Pending.

### UP-CAJA004 — undo bypassed delete confirmation

Source: [4e07c3562c4c094e9b943c75524a94150859c9b4](https://github.com/mate-desktop/caja/commit/4e07c3562c4c094e9b943c75524a94150859c9b4), 21 February 2020.

An undo path directly called GFile deletion and bypassed the usual confirmation preference. The fix routes deletion through the normal file-operation layer. Generic undo is outside the proposed initial product scope, so record this as deferred. It reinforces that an undo action can itself be destructive and must carry operation identity, target checks and explicit authorization.

Applicability: D, proposed later undo gate, related H05, M06, V01. Do not count it as G7 Trash restore coverage.

## Resume

Review the source code and issue histories for Trash name encoding, mount notifications, copy/move operations and conflict handling. Candidates include special-character restore fixups, move fallback, false-local filesystem detection and eject callback behavior. Compare all Caja patches with Nautilus and GVfs findings, preserve upstream references, and add only variants that expose a different triggering condition or expected inventory.

```sh
git -C file-manager/upstream-defects/raw/caja log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail\|trash' -n 40 -- src/file-manager libcaja-private
git -C file-manager/upstream-defects/raw/caja log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='cancel\|symlink\|mount\|conflict\|trash' -n 40 -- src/file-manager
```

Four patches reviewed, three proposed Trash/device fixture refinements and one deferred undo finding. No local qualification results.

## Checkpoint 2 · Shared ancestry, operation errors and mount reconciliation

Ten additional patches inspected as ancestors of pinned HEAD `205c9c78e8b5451c58e644399748b1ef06f343e6` (1,843 reachable commits). Fourteen distinct selected patches across two checkpoints. The previously documented Trash name and eject patches remain linked to the same shared families. No tests executed.

### UP-CAJA005 — unsuccessful creation must release owned resources once

Sources: [82430dbf305de108d11f704565e9d1b425ae456b](https://github.com/mate-desktop/caja/commit/82430dbf305de108d11f704565e9d1b425ae456b), 26 November 2026, and [a27a915a138df43f4cde6a964f7ef9991996be6f](https://github.com/mate-desktop/caja/commit/a27a915a138df43f4cde6a964f7ef9991996be6f), 5 April 2019. The creation failure path prematurely released its destination reference when filename adaptation failed, then fell through to another release; the patch fixes ownership and generic error reporting. Earlier static-analysis corrections guard missing error details for unmount and link creation. These corroborate GIO descriptor ownership and Nautilus missing-error concerns.

G0/G1/G2/G3/G9, A/F/D, F07/F18–20, P12, N13–14, UP-GIO008/010/028, UP-NAU015. Test invalid/unrepresentable name, unchanged or failed adaptation, occupied name, missing error object and repeated failed creation. Require exactly one result, preserve all existing objects and release owned resources once. Pending.

### UP-CAJA006 — removed mount must reconcile independent of directory-object lifetime

Sources: [32bc1b60f1a82d53b049f4da588a0dd9fc5be7e3](https://github.com/mate-desktop/caja/commit/32bc1b60f1a82d53b049f4da588a0dd9fc5be7e3), 31 August 2026, issue 1903; [8fff655552209fd181f9608d02d0f72660b10768](https://github.com/mate-desktop/caja/commit/8fff655552209fd181f9608d02d0f72660b10768), 20 October 2018; [0bffad73380b318d9775e12ea7153ae14488349c](https://github.com/mate-desktop/caja/commit/0bffad73380b318d9775e12ea7153ae14488349c), 2 November 2018. The first changes tree-root removal from object-pointer equality to URI match after the original cached object disappeared. The historical monitor fallback subscribed to volume removal for non-native mounts without file monitoring; a later patch disabled the special branch after a reported crash. This patch pair reinforces the need to qualify monitor lifecycle and event loss rather than assume high-level monitoring works for all providers. URI equality also cannot establish persistent volume identity.

G9/G10, D/F/A, U08–11/U15–18, R07–09, UP-GVFS001/011, UP-GIO020/022. Test mount removed before cached node update, duplicate/stale view objects, no file watcher, volume event before/after tree event, same-path different-volume reconnect and delayed callback. Reconcile observable identities and unavailable state, release subscriptions and avoid accidental fallback path mutation. Pending.

### UP-CAJA007 — shared chosen-name move fallback mechanism

Source: [98f11f4e55be9d3a628afb0f98b7f2a45d5635df](https://github.com/mate-desktop/caja/commit/98f11f4e55be9d3a628afb0f98b7f2a45d5635df), 20 May 2026. Retains the precomputed destination in per-file fallback state, matching the Nautilus and Nemo change family. Preserve the same accepted output intent and independently validate publication, rather than treating the retained path as authority to replace a new occupant.

G2/G6, D/F, P02/P08, M03, IC08, UP-NAU005/017, UP-NEMO006, UP-THU003. Reuse the exact late-conflict, fallback decision and idempotent replay fixtures. Corroborating source, pending.

### UP-CAJA008 — queued time and zero throughput are distinct from active transfer

Sources: [bfa6b650c732ff9edddd1537b14bdab39819fc45](https://github.com/mate-desktop/caja/commit/bfa6b650c732ff9edddd1537b14bdab39819fc45), 13 December 2024, issue 1759; [ed41589e35a534cb47ea7b6dcc685fef2e7ca578](https://github.com/mate-desktop/caja/commit/ed41589e35a534cb47ea7b6dcc685fef2e7ca578), 12 December 2024, issues 1420/1623. Guard estimated remaining time when rate is zero or the sample is unreliable. Restart move timing after preparation and exclude wait intervals from active transfer speed. These UI estimates must never drive commit status.

G0/G1/G10, F/A, H01/H04/H08, UP-NEMO003, UP-LFM004, UP-KIO006. Separate queued, scanning, active transfer, verification, sync and recovery time/rate; use checked arithmetic for zero/unknown data and report actual completion independently. Measure time under delay, cancellation and no progress. Pending.

### UP-CAJA009 — current-directory move requires a distinct decision

Source: [127feaea2d4ffd62666673f99e73153857a7e63e](https://github.com/mate-desktop/caja/commit/127feaea2d4ffd62666673f99e73153857a7e63e), 28 November 2020. Suppresses dispatch when the destination matches the selected source parent. This is a corroborating guard for UP-NAU001. A parent of the first item is insufficient to classify all items in a mixed selection.

G2/G3/G6, D/F, M01–03, S01/S13, UP-NAU001. Test identical source/destination, mixed parents, aliases, invalid descendant target and source replacement after selection. No mutation or duplicate transfer when the requested move is already satisfied or invalid; keep per-item result explicit. Pending.

### UP-CAJA010 — restore requires original path evidence

Source: [f8ed2af9510cb20f2ad8101aeaab5c6458ade0d7](https://github.com/mate-desktop/caja/commit/f8ed2af9510cb20f2ad8101aeaab5c6458ade0d7), 17 September 2015, issue 361. The historical undo lookup skips Trash information lacking the original-path attribute. This is consistent with the existing restoration contract and reinforces evidence requirements where metadata is missing.

G7/G10 conditional undo, D/F, D11–12, N52, UP-CAJA001/002, UP-GVFS003. Verify explicit unavailable restore outcome and retention of payload/metadata when original location is missing or invalid; no inference from internal name. Generic undo remains deferred. Pending.

### Resume

Ten finding IDs recorded across 14 patches. Current application-side overlaps with Nautilus/Nemo/Thunar and GVfs are mapped; broader history, linked issue and runtime qualification remain open. Continue libfm next.
