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

## Checkpoint 2 · Trash identity and provider failures

Five additional selected patches inspected at the same pinned history. Three additional finding groups.

### UP-COS008 — original Trash names and metadata identity

Sources: [6f249f9](https://github.com/pop-os/cosmic-files/commit/6f249f97ed7fb4931ab21d3da51dc61c1188e024), [dc36bdc](https://github.com/pop-os/cosmic-files/commit/dc36bdc8d3805b2b938b1337b4238d8a6f1178f1). Copying or moving out of Trash uses the original name rather than the collision-adjusted storage name. A companion correction decodes percent-encoded bytes before UTF-8 conversion; another appends the metadata suffix to the entire storage basename instead of replacing its extension.

G7. Independently verify original identities for dotted names, non-ASCII names, multiple collision generations and missing or invalid metadata. Preserve backing data when original naming evidence is uncertain. Pending; related UP-NEMO007 and UP-LFM007.

### UP-COS009 — Trash recognition requires actual storage identity

Source: [8ef1082](https://github.com/pop-os/cosmic-files/commit/8ef1082a4ca6cf018ccb1ab7da7c96096c2ee303). Earlier detection recognized ordinary directories named files as Trash descendants. The patch consults known Trash roots, with a fallback based on the presence of an info directory. It also logs missing original paths in the listing. Our preservation qualification requires authoritative current root and mount identity, and explicit accounting of unrecognized entries.

G7/G9. Test ordinary files directories, stale cached Trash roots after remount, unavailable metadata and visible valid siblings. No destructive operation based solely on naming conventions. Pending.

### UP-COS010 — provider failures and post-mount continuations

Sources: [9503516](https://github.com/pop-os/cosmic-files/commit/95035166d37e80f910186284eb303f4582ce0bad), [a93fc1d](https://github.com/pop-os/cosmic-files/commit/a93fc1d9eecc435eea00b4ef5a6970183299d0be). A mount task now returns a success indication so navigation does not retry after a failed mount. The MTP copy correction closes the open source and selects GIO fallback when opening the destination fails. Fallback capability requires separate qualification, especially where error categories or partial state differ.

G1/G9/G10. Test destination-open failure, unsupported alternate provider, canceled mount and delayed success from a replaced provider. Verify no duplicate job, no source modification, explicit outcome and bounded retry. Pending; related UP-COS007.

Ten findings across thirteen selected patches. Broader review remains open.
