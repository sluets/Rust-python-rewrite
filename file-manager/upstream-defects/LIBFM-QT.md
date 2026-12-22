# libfm-qt defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/lxqt/libfm-qt
- Local partial clone `raw/libfm-qt`, no checkout. Pinned HEAD `fbb4d8ee4b4de827b23c0d16948c86fa76da4cb3`, 1,667 reachable commits, matches work inventory.
- Bounded subject search for file operations, mount, clipboard and errors (65 results maximum); eight selected patches inspected as ancestors of that revision. The Qt implementation is reference only. No execution.

### UP-LFQ001 — directory move fallback must carry explicit tree semantics

Source: [6bdec327f23bc408d8f1512d327ef1fd98c8326b](https://github.com/lxqt/libfm-qt/commit/6bdec327f23bc408d8f1512d327ef1fd98c8326b), 20 May 2025, issue 1059. The library routes a same-named directory move to copy/delete fallback because of a backend restriction. The heuristic alone does not establish whether the existing target is a directory, whether the user approved merge/replace or when source deletion is allowed.

G3/G5/G6, D/F, P06–09, M02–03/M08–09, UP-THU005, UP-NAU008/017. Qualify conflicting trees with mixed child outcomes, native move unsupported, permitted fallback and explicit refusal. Keep separately authorized child or tree operations, no source removal until verified durable output and required conditions. Pending.

### UP-LFQ002 — drive and volume removal actions have different scope

Source: [63f3cefca42c67fde66f5f18eef633639b58d606](https://github.com/lxqt/libfm-qt/commit/63f3cefca42c67fde66f5f18eef633639b58d606), 20 April 2025, issue 1050. Adds safely-remove UI availability and chooses drive stop or eject when supported, otherwise volume eject. Drive-level operation can affect several mounted filesystems; the UI capability snapshot cannot establish their actual busy state.

G9/G10, D/F, U05–11/U15, UP-GVFS004, UP-NAU018, UP-UD2-008. Test multi-volume drive, one still busy, unsupported/failed stop or eject, removed drive and delayed completion. Only offer the scope accepted by user and verify actual post-state before any safe-removal statement. Pending.

### UP-LFQ003 — absent clipboard data under Wayland

Source: [8620461a320267a64debae8a9ccc43af143d29d3](https://github.com/lxqt/libfm-qt/commit/8620461a320267a64debae8a9ccc43af143d29d3), 24 December 2022, issue 867. Adds null checks in cut-file state update and paste when clipboard MIME data is unavailable. This reinforces treating the current offer as optional and generation-scoped, particularly in native Wayland.

G10, D/F/A, B01–10, S16–18, UP-NAU019, UP-DOL001/006. Test missing, expired or changed offer and cut-state transition, delayed read/owner disappearance. No paste request or source removal follows missing/unverified data. Pending.

### UP-LFQ004 — failed link replacement must not continue retrying or remove unrelated data

Source: [8533cc761b30553276d37b464bd055760c458bfe](https://github.com/lxqt/libfm-qt/commit/8533cc761b30553276d37b464bd055760c458bfe), 29 July 2022, issue 822. The link-creation flow repeatedly attempted a conflicting operation if removal of the existing target failed, notably with a nonempty directory. The change checks actual removal failure and exits the retry loop. Our contract requires separately qualified replacement preserving existing objects.

G2/G4/G5, D/F, P07/P12, C06b, UP-NAU008, UP-THU012. Refuse incompatible types and unapproved replacement, bound retries on explicit failures, preserve existing directory tree and external entries. Verify exact link object and source/target separation in supported profiles. Pending.

### UP-LFQ005 — overwrite policy cannot authorize replacing the selected source itself

Source: [f77b7f15827cddff5b9f886f199ace488902ac67](https://github.com/lxqt/libfm-qt/commit/f77b7f15827cddff5b9f886f199ace488902ac67), 22 May 2021, issue 687. Prompts for a different name instead of applying a cached overwrite choice to identical source/destination paths. The dialog check uses path equality; actual object aliasing also matters.

G1/G2/G5, D, S01/S03, P02–09, UP-NAU001/008, UP-NEMO006. Test exact same object, alias paths and links where enabled, previously accepted Replace All, changed target type or identity. Reject self-overwriting and require distinct approved target. Pending.

### UP-LFQ006 — mutation lifetime and progress dialog lifetime are independent

Source: [bb6acbc2e3c82f713a16fc91f8ba90ef15f2c646](https://github.com/lxqt/libfm-qt/commit/bb6acbc2e3c82f713a16fc91f8ba90ef15f2c646), 27 December 2020, issue 604. Empty Trash had been parented to a pane, so window close could interrupt it. The patch detaches operation lifetime from that view and disposes the progress dialog when the job is destroyed, avoiding cancellation of released state.

G7/G10, D/F/A, D09/D13–14, H02/H09, UP-NAU016, UP-GVFS016. Test close/reopen last window while an authorized job continues under supervisor ownership, cancel after actual finish and lost view callback. Verify exact completed/remaining inventory and no stale cancellation authority. Pending.

### UP-LFQ007 — hidden entries remain part of the authoritative view inventory

Source: [9969a50f09117e77c4eee3e5ac6719b453a42da4](https://github.com/lxqt/libfm-qt/commit/9969a50f09117e77c4eee3e5ac6719b453a42da4), 3 October 2026, issue 1128. Folder removal previously removed visible rows but could leave cached hidden directory objects. The patch removes matching hidden cache entries too. The commit notes that a proposed regression test was withdrawn; no test execution asserted.

G3/G10, D/F/A, S06/S19, R06–09, UP-NAU020, UP-LFM011. Verify independent complete inventory including filtered/hidden entries, external removal, same-name recreation, toggle hidden view and delayed events. A stale cached entry cannot authorize operations on a new object. Pending.

### UP-LFQ008 — nested mount interaction loops can block volume event reconciliation

Source: [1b734eccc3e53da0422573341c840ff925d8d06d](https://github.com/lxqt/libfm-qt/commit/1b734eccc3e53da0422573341c840ff925d8d06d), 21 July 2021, issue 704. The upstream report associates a nested authentication-dialog loop during a mount request with a freeze when another volume appeared/disappeared. The patch separates the initial mount completion from the later interaction and retry. The companion PCManFM-Qt workaround was then removed (UP-PCQ004). Root cause attribution between frameworks remained uncertain.

G9/G10, A/F, U01/U05–11/U15, UP-PCQ004, UP-NEMO010, UP-GVFS010. Simulate an interaction-required request, other device arrival/removal, cancel, denied reply and changed target generation. Avoid nested service dispatch blocking, avoid automatic retry without live valid authorization, and keep secrets outside general diagnostics. Encrypted-device implementation remains separately deferred. Pending.

## Resume

Eight finding IDs across eight patches. First-pass coverage now exists for the application and library pair, including the named dependent mount fix. Broader operation-specific history, linked issues and code/test review remain open. Continue COSMIC Files next.
