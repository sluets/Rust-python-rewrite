# PCManFM / libfm defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/lxde/libfm
- Local partial clone: `raw/libfm`, no checkout.
- Retrieved HEAD: `417cebe64330d5eea0d0e0a6461c26c96573320a`, 21 December 2026.
- 3,273 commits reachable from retrieved HEAD. Two bounded subject searches were run; six relevant patches were inspected. No upstream build or tests were run.
- Scope is libfm's file-operation and drag/drop behavior used by PCManFM. This is a first pass, not a complete review of issue history.

## Findings

### UP-LFM001 — cross-device move could delete skipped source contents

Source: [46bf3f969826103e1438af4eb873baf1466945d3](https://github.com/lxde/libfm/commit/46bf3f969826103e1438af4eb873baf1466945d3), 2016, “Fix possible data loss on cross-partition data movement.”

After a cross-device copy, source cleanup could recursively remove a directory even when some children had been skipped. The fix adds an `only_empty` deletion mode for this path. This is a direct warning that a successful subset of a tree copy must not authorize deletion of the entire source tree.

Applicability: D/F, G6, M02/M08, F21/F22, AR cleanup authority. Proposed fixture: a source directory with multiple children, one deliberately skipped or failed during cross-device transfer. Expected post-state keeps the source directory and every untransferred child; successful destination children may remain according to the job's partial-result contract. A retry must not silently convert the original partial outcome into source deletion. Pending.

### UP-LFM002 — cut/paste failure could remove the source

Source: [d22b41fd2f738164c2cc89f6ae5d08c8bea6c65c](https://github.com/lxde/libfm/commit/d22b41fd2f738164c2cc89f6ae5d08c8bea6c65c), 2011, Lubuntu bug 820865.

Cut/paste of a folder into a destination without write permission could cause data loss. The change tracks whether destination creation succeeded and conditions source removal on the transfer outcome. Proposed fixture: deny destination-parent write permission, attempt a directory cut/paste, and verify the full source remains with no false moved result. Add a partial-child failure case so a directory-level status cannot conceal per-item failure. Pending.

### UP-LFM003 — cancellation during a single large file was under-observed

Source: [a24389f804ae95f737bbb4239be00bc99a62180b](https://github.com/lxde/libfm/commit/a24389f804ae95f737bbb4239be00bc99a62180b), 2016, “Fix incomplete file copy job pausing in some cases.”

The relevant cancellation/progress logic had checked between files, leaving an active large-file transfer as a distinct case. The patch suppresses progress emission after cancellation; the history alone does not establish the complete cancellation contract. Proposed fixture: cancel during active transfer of one large file, then assert the worker stops, the job reaches a truthful terminal state, and cleanup follows the common ownership and byte-inventory rules. Exercise delayed cancellation and worker exit races. Pending.

### UP-LFM004 — progress omitted bytes from the active file

Source: [f9b927ae18e1783493cb13b842aabef3a4146181](https://github.com/lxde/libfm/commit/f9b927ae18e1783493cb13b842aabef3a4146181), 2019, “Fix value for amount of data transferred.”

Progress used completed-job bytes without adding bytes transferred in the current file. Proposed fixture: pause a multi-file transfer during a large current file and check monotonic progress, active-file bytes and completed-file bytes separately. Progress reaching 100% must not produce a successful verdict before verification and durable publication. Pending.

### UP-LFM005 — Trash drag/drop requires move semantics

Source: [6b84c255f2d0711604a8aa70a8fb0568a32821f1](https://github.com/lxde/libfm/commit/6b84c255f2d0711604a8aa70a8fb0568a32821f1), 2013, issue 3615258.

Dragging an item out of Trash should move it, rather than create a second copy while retaining the trashed entry. Applicability is the later Trash/clipboard integration gate; Trash provenance and restore metadata must remain bound to the item identity. Proposed fixture: drag/drop from Trash with copy modifiers and ambiguous destination state; reject unsupported semantics safely, and ensure there is no duplicate or premature Trash metadata removal. Pending.

### UP-LFM006 — uncertain filesystem identity must not imply move

Source: [16a4b878a3ab07d3f4dbe9f22ab2d44481bc368c](https://github.com/lxde/libfm/commit/16a4b878a3ab07d3f4dbe9f22ab2d44481bc368c), 2012, “Defaulting to copy if glib failed to determine drag target filesystem.”

When GLib could not determine the target filesystem, libfm defaulted to copy. This is a useful safe fallback: uncertainty about same-filesystem identity cannot authorize source deletion. Proposed fixture: inject unavailable or contradictory device identity during drag/drop and verify copy-only behavior, or a safe refusal if the operation contract cannot represent that choice. Source removal must require positively verified same-filesystem rename or verified cross-device commit. Pending.

## Resume

Continue with scoped history searches and inspect remaining candidates, especially Trash restore/error paths, move fallback, and cancellation. The first pass surfaced additional candidates (`d4df328`, `0f07903`, `67375dd`, `64cc079`) that have not yet been examined. Compare each against existing GVfs, Caja, Nautilus and KIO mechanisms; add only distinct triggers or post-state requirements. Then move to UDisks2.

```sh
git -C file-manager/upstream-defects/raw/libfm log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail\|trash' -n 45 -- src/job src/gtk
git -C file-manager/upstream-defects/raw/libfm log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='cancel\|symlink\|mount\|conflict\|trash' -n 45 -- src/job src/gtk
```

Six patches reviewed, mapped to six proposed regression families. No local fixture, backend implementation or qualification result is claimed.
