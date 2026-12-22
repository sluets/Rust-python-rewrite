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

## Checkpoint 2 · Restore evidence, recursive outcomes and view update ownership

Eight additional patches inspected as ancestors of recorded HEAD `417cebe64330d5eea0d0e0a6461c26c96573320a` (3,273 commits), including all four named handoff candidates. Fourteen distinct selected patches across the two checkpoints. No local tests.

### UP-LFM007 — restore original-path evidence and missing parents

Sources: [67375dde62a2b195a7dd2f8723135f9a5244cbe4](https://github.com/lxde/libfm/commit/67375dde62a2b195a7dd2f8723135f9a5244cbe4), 14 February 2011; [efde41fe912ba78ba3d1121ffb1b805ad97b5e86](https://github.com/lxde/libfm/commit/efde41fe912ba78ba3d1121ffb1b805ad97b5e86), 25 April 2010; [d4df32808424aa6bf66114260eff50f988cea1b1](https://github.com/lxde/libfm/commit/d4df32808424aa6bf66114260eff50f988cea1b1), 2 August 2013. Earlier code interpreted the original path as a URI; the fix changes path construction but notes unresolved relative-path handling. The parent-creation patch attempts to create missing original parents before move. Later changes expose missing original-path metadata to the user as an error. None establishes that every original path or missing parent is safe to recreate.

G7/G9, D/F/E, D11–12, N50–52, UP-CAJA001/002/010, UP-GVFS003. Test raw path representation, relative volume-root paths, unavailable or missing parents, occupied or changed parent identities, denied creation and cancel. Require explicit restore authorization and exact retained payload/info when evidence is unclear. Pending.

### UP-LFM008 — recursive deletion must distinguish the Trash root and propagate child failure

Sources: [64cc079ffd4972cd16551335dfcdb833923af773](https://github.com/lxde/libfm/commit/64cc079ffd4972cd16551335dfcdb833923af773), 16 March 2010; [d4df32808424aa6bf66114260eff50f988cea1b1](https://github.com/lxde/libfm/commit/d4df32808424aa6bf66114260eff50f988cea1b1), 2 August 2013. The earlier patch distinguishes virtual Trash root enumeration from ordinary trashed children for counting and deletion. The latter stops recursive deletion when a child reports failure instead of ignoring its result. A root operation's scope and partial outcomes must be proven independently.

G7, D/F, D09/D13–15, N50–52, UP-NAU003, UP-GVFS012, UP-GIO025. Test root versus selected item, nested payload, denied child, cancellation and incomplete enumeration. Preserve all unapproved and remaining items, never cross unknown mount or link boundary, and report only actually removed items. Pending.

### UP-LFM009 — incomplete drop target must not authorize a mutation

Source: [0f079038e595dc70631648b056c0f07eae2a3737](https://github.com/lxde/libfm/commit/0f079038e595dc70631648b056c0f07eae2a3737), 24 November 2012. Initial Trash sidebar information was incomplete, so the drag/drop destination could not be recognized. The change requests asynchronous file information before updating the target state.

G7/G10, F/D/A, B01–10/S15–18, UP-LFM005, UP-NEMO001. Delay or fail drop-target discovery, change or remove target during drag and cancel before response. Show unavailable until capability is established; revalidate exact destination and operation at acceptance. Pending.

### UP-LFM010 — cancelled directory listing is not damaged file information

Source: [96a48e25c354d0bc482857dcad7cba306db78f11](https://github.com/lxde/libfm/commit/96a48e25c354d0bc482857dcad7cba306db78f11), 10 June 2015. A directory listing cancelled during metadata retrieval could enter the damaged-file error path; the patch excludes cancelled jobs before reporting that error. The separate outcome and lifetime principle applies to native enumeration.

G3/G10, A/F, R02–04/R12–15, X05–07, UP-THU011. Test cancellation before enumeration, during entry metadata, after a partial listing and before delivery. Do not present partial inventory as complete or a cancelled lookup as confirmed damage; bound worker release and invalidate stale generation. Pending.

### UP-LFM011 — operation event delivery is separate from filesystem observations

Source: [2d0fb84b9cd7dd15dbc1c5d0f4e1168e0f250943](https://github.com/lxde/libfm/commit/2d0fb84b9cd7dd15dbc1c5d0f4e1168e0f250943), 7 September 2013. Changes operation code from emitting synthetic monitor events for remote locations to notifying folder models directly, carrying folder references into traversal. The relevant source emits additions/removals at operation points; this does not independently establish a durable receipt. Model events and kernel events require explicit origin and reconciliation.

G3/G10, D/F/A, R06–09, H04/H06, X03, UP-DOL018, UP-GIO020/021. Test actual confirmed result event, external directory update, duplicate/missing monitor event, view closure and a partially completed tree. Model entries should converge to independent inventory and only verified outputs should be marked committed. Pending.

### UP-LFM012 — unsupported Trash is a separate explicit deletion request

Source: [9d433658c6427e92b40421e811e8c0c0f0af766e](https://github.com/lxde/libfm/commit/9d433658c6427e92b40421e811e8c0c0f0af766e), 24 April 2010. The patch collects items whose filesystems report unsupported Trash and offers a separate confirmed removal action. Shell Lab's contract requires explicit irreversible authorization and identity revalidation; even a prior Trash request cannot grant it.

G7/G10, D/F, D03–04/D09/D13–14, UP-THU004. Test mixed supported/unsupported batch, cancel or refuse the separate delete action, changed item identity and partial Trash result. Preserve original unsupported entries by default and never silently substitute permanent removal. Pending.

### Resume

Twelve finding IDs across 14 selected patches. Current handoff candidates inspected. The broader libfm history, linked discussions and local reproductions remain open. Continue UDisks2 before libarchive and PCManFM-Qt/libfm-qt. No qualification decision changes.
