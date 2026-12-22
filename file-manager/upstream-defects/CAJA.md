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
