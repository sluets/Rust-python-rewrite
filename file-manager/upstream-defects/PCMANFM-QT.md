# PCManFM-Qt defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/lxqt/pcmanfm-qt
- Local partial clone `raw/pcmanfm-qt`, no checkout. Pinned HEAD `607e8db0f5656d82487795952cd87a2ffc1fb9ef`, 1,786 reachable commits, matches the work inventory.
- Bounded subject search for copy, move, rename, Trash, cancellation, clipboard, mount, selection and error terms (55 results maximum). Six selected patches inspected as ancestors of the recorded revision. Qt is reference technology only; Shell Lab remains native Rust. No tests run.

### UP-PCQ001 — mount failure after tab disposal

Source: [1adb16a52bc0740406ffc5acc6cd2ff08c2de86d](https://github.com/lxqt/pcmanfm-qt/commit/1adb16a52bc0740406ffc5acc6cd2ff08c2de86d), 10 September 2025, issue 2091. A mount wait could outlive the originating tab and attempt to show an error on released view state. The patch parents the mount operation to the view and checks that the folder still exists before delivering errors.

G9/G10, A/F/D, H09, U05–11, X05–07, UP-GVFS005/016, UP-NAU016. Exercise tab/window close during mount, delayed failure, reconnect and new view generation. Preserve service job supervision, actual mount state and bounded view lifetime; stale replies cannot act on the replacement tab. Pending.

### UP-PCQ002 — bulk rename failure retains editable request state

Source: [77666669e3dc941ea92c332109d79cb8097bd6d0](https://github.com/lxqt/pcmanfm-qt/commit/77666669e3dc941ea92c332109d79cb8097bd6d0), 14 March 2025, issue 2030. Reopens the bulk rename dialog with previous settings if no item is renamed or the search parameters are invalid, and makes rename modes mutually exclusive. The boolean dialog result is not complete per-item transaction evidence.

G3/G6/G10 conditional, F/D, S01/S13, P07, H03/H04, UP-NAU021. If bulk rename is approved, validate proposed mappings and collisions before mutation, show actual committed and remaining items, retain parameters for correction without repeating already completed actions, and revalidate selection before retry. Pending.

### UP-PCQ003 — transient file notifications and filter changes can distort selection

Sources: [e5160d1406befeaff4301ea021e0d28b732dd121](https://github.com/lxqt/pcmanfm-qt/commit/e5160d1406befeaff4301ea021e0d28b732dd121), 8 December 2021, issue 1504, and [8f17949ff46394d5f6f4d8d37fb013852adbac69](https://github.com/lxqt/pcmanfm-qt/commit/8f17949ff46394d5f6f4d8d37fb013852adbac69), 22 May 2021, issue 1373. Selection batching previously started a timer even when no new item was selected, including instantaneously removed hidden files. The filter changes distinguish current focus/visible items from selected entries and defer filter handling until the model is consistent.

G10, F/A/D, S01/S06/S19, R06–09, UP-NAU020, UP-DOL018. Test transient create/remove, hidden outputs, resorting/filter changes, manual selection and delayed operation result. Keep focus distinct from explicit selection; independent identity checks govern destructive actions. Pending.

### UP-PCQ004 — workaround reversal across application/library versions

Source: [c9717271cdae0c4167737e02c7a9635894acc50a](https://github.com/lxqt/pcmanfm-qt/commit/c9717271cdae0c4167737e02c7a9635894acc50a), 26 July 2021, issue 1426. Removes an application workaround that delayed volume-manager initialization until pending GUI mount work completed, after a libfm-qt nested event-loop fix (`1b734ec`). This is a dependency-pair compatibility observation; removing the workaround without the underlying fix would require fresh testing.

G9/G10, A/F, U01/U05–11/U15, UP-GVFS010/016. Test event subscription before discovery, overlapping accepted mount requests, slow/failed interaction and teardown without reentrant dispatch deadlocks. Qualify the actual application/library runtime pair; direct UDisks service events remain the planned path. Pending.

### UP-PCQ005 — drop target geometry must match its intended action

Source: [3f124b4f2d4892ffb16c84865b420de41222d156](https://github.com/lxqt/pcmanfm-qt/commit/3f124b4f2d4892ffb16c84865b420de41222d156), 15 October 2020, issue 1206. The desktop Trash hit calculation omitted vertical item margins; the intended drop could fail. Our native UI must route actions using the actual visible target and operation policy, rather than rely on a stale or approximate position.

G7/G10, D/F, B01–10, S15–18, UP-LFM009. Test drop boundaries, scale and scrolling, target changes during drag, and explicit payload/action identity. Verify the action is refused when target cannot be established; no permanent-delete fallback. Pending.

## Resume

Five finding IDs from six patch inspections. Continue the dependent libfm-qt first pass, including the mount lifecycle fix referenced by UP-PCQ004. Broader application history/issue review remains open.
