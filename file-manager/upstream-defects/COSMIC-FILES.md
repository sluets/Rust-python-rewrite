# COSMIC Files defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/pop-os/cosmic-files
- Pinned HEAD `77c026b39c1a4107efcb4465663e03b21a6f136d`, 1,967 reachable commits. Selected public patches inspected; no upstream software execution.

### UP-COS001 — Bounded sync descriptors

Source: [a7164ac556249f3dd3d0bf45b609fd4c322041f9](https://github.com/pop-os/cosmic-files/commit/a7164ac556249f3dd3d0bf45b609fd4c322041f9). Dirty file and directory descriptors are flushed in bounded batches to avoid exhausting open-file limits. Merge 84a32e1 incorporates this change.

G0/G1, G3. Exercise large small-file trees under a controlled descriptor limit, including failed flush midway and final partial batch. Pending.

### UP-COS002 — Destination persistence before source cleanup

Source: [3868a8e3ac65f7572861c4668cee4564ac473974](https://github.com/pop-os/cosmic-files/commit/3868a8e3ac65f7572861c4668cee4564ac473974). The move cleanup phase now flushes pending destination file and directory state before removing sources.

G5/G6. Inject file or directory sync failure before cleanup and verify the original source inventory survives. Pending.

### UP-COS003 — Sync the original descriptor and propagate sync/close failures

Source: [e03001c8fc57e05260ba0b9d747daed78be6e5bc](https://github.com/pop-os/cosmic-files/commit/e03001c8fc57e05260ba0b9d747daed78be6e5bc), [3d3e70b4b7db771729ae17527ca4df6dbd57fd33](https://github.com/pop-os/cosmic-files/commit/3d3e70b4b7db771729ae17527ca4df6dbd57fd33). Previously ignored sync errors now reach operation results; a subsequent change retains the written descriptor and checks close instead of reopening by pathname.

G0/G1. Independently inject file sync, directory sync and close failures, including a late pathname replacement and several failures in a batch. Pending.

### UP-COS004 — Root symlink must remain an explicit object

Source: [8166f676e8e81db10c008c374dac9f404d693cbf](https://github.com/pop-os/cosmic-files/commit/8166f676e8e81db10c008c374dac9f404d693cbf). WalkDir no longer follows a root symlink automatically.

G1/G3/G4. Exercise root and nested symlinks, dangling links and targets outside the selected synthetic tree. Pending.

### UP-COS005 — Full writes per asynchronous chunk

Source: [76823cba9fa6831d031e3293cc15842d0d93746d](https://github.com/pop-os/cosmic-files/commit/76823cba9fa6831d031e3293cc15842d0d93746d). A single asynchronous write is replaced by write-all semantics, so successful short writes cannot silently omit bytes.

G0/G1. Inject successful short writes and interrupted writes; compare independent size and byte evidence. Pending.

### UP-COS006 — Failed copy blocks source cleanup

Source: [84ffd15daa7765d5b03e13d0d4330288a30d3950](https://github.com/pop-os/cosmic-files/commit/84ffd15daa7765d5b03e13d0d4330288a30d3950). The operation wrapper marks cleanup skipped on errors; copy error handling also attempts to remove the output and clear active-write state.

G1/G6. Preserve source and preexisting destination, clean only owned staging objects, record cleanup failure and verify recovery state. Pending.

### UP-COS007 — Provider-specific read fallback

Source: [3204c6aafee15dde29b79b9776e5b8dc65dc7de8](https://github.com/pop-os/cosmic-files/commit/3204c6aafee15dde29b79b9776e5b8dc65dc7de8). Read failure on a GVfs FUSE path can fall back to GIO after closing the current handles.

G1/G9. Test failure after a partial transfer and unavailable provider, verify approved fallback semantics and independent output evidence. Pending.

## Resume

7 findings across 8 selected patches. Broader history and linked issue review remain open. Continue Yazi.
