# KDE Dolphin application defect review

## Checkpoint 1 · 22 December 2026

- Source: https://github.com/KDE/dolphin (public KDE mirror).
- Local partial clone: `raw/dolphin`, no checkout.
- Retrieved HEAD: `aa113fa925c630bf8d0bafc0071a2ce79c60c6b2`, 22 December 2026.
- 9,705 commits reachable from HEAD. Bounded message searches of application source and clipboard-specific paths; six selected patches examined in relevant portions. No build or tests ran.
- KIO's operation engine has its own [checkpoint](KIO.md). Dolphin provides application-side selection, action routing, event reconciliation and job ownership lessons. Qt is reference technology only; the Shell Lab GUI remains native Rust.

### UP-DOL001 — clipboard state changes can block on filesystem queries

Source: [e066139830fb33c3a11d80ed4a69d18f7aa892e8](https://github.com/KDE/dolphin/commit/e066139830fb33c3a11d80ed4a69d18f7aa892e8), 3 December 2026, KDE bug 528900. Updating Paste's disabled reason queried destination writability again on every clipboard change. The reported problem was a freeze while a network server was slow. The patch uses writability already obtained by the view's completed listing for the reason shown in the UI. It changes that second query, not the entire paste-action implementation.

G9/G10, A/F, R12, B03/B08/B10, UP-KIO018. Cache observation state with a directory identity and generation; subscribe to relevant events and update presentation asynchronously. Test repeated clipboard changes while the selected location is unavailable and another location remains responsive. After moving to another directory, delayed permission results must not update the new location. The backend independently revalidates write capability on an actual Paste request; cached UI eligibility is not authorization. Pending.

### UP-DOL002 — a rename refresh can be lost after the model already changed the name

Source: [bbab9e6d23c488ef83013e81d213b1c08c6e9fc0](https://github.com/KDE/dolphin/commit/bbab9e6d23c488ef83013e81d213b1c08c6e9fc0), 21 October 2026, KDE bug 527059. An optimistic model rename changed the URL before the directory lister supplied the old/new refresh pair. The old URL was no longer found, so the MIME type and default application remained stale. The patch looks up the refreshed item by its new URL if needed. The added test verifies that an extension change refreshes the MIME type without reloading the entire directory.

G10, A/F/D for stale mutation selection, S01/S06, R06/R09, O01–05. Test a rename followed by a delayed refresh, filter/sort change, navigation away and return, plus another file appearing under the old name. Bind event reconciliation to object identity and directory generation. Independently establish actual file metadata and application association before acting. Preserve selection for the intended object where appropriate. Pending.

### UP-DOL003 — actions must use the active view and current selection

Sources: [7f4a258609755714e5dd6a433d6829cd853f8442](https://github.com/KDE/dolphin/commit/7f4a258609755714e5dd6a433d6829cd853f8442), 8 November 2026, and [44618d3be8186ffa1c2afc97051d53dfbd7f23de](https://github.com/KDE/dolphin/commit/44618d3be8186ffa1c2afc97051d53dfbd7f23de), 11 August 2026, KDE bug 522372. The first routes operations/metadata and selection behavior to the active column rather than a hidden original container. The second announces a pending selection clear before constructing the background context menu; previously action inputs could remain those of the file just deselected. Reviewed relevant view changes and selected test additions. These are separate triggers for the same application contract.

G10, D/F/E, S06/S17/S19, B04–07, O06, X03. Capture the active directory, selected object IDs and action intent when the user activates an action. Test fast switching between views, right-click background after selection, delayed context-menu construction, inline rename across sorting and view changes, and paste completion after navigation. Actions must use the originally accepted request or require a fresh decision if context changed. Status, focus and selection updates should apply only to the matching view generation. Pending.

### UP-DOL004 — view-owned information jobs need bounded lifetime

Source: [714830f8dda873fbefa6de9704c90220e16a6133](https://github.com/KDE/dolphin/commit/714830f8dda873fbefa6de9704c90220e16a6133), 28 May 2026. Mount free-space and status information jobs could outlive the view/observer that initiated them. The patch keeps pending jobs, cancels older observer queries and cancels active information jobs during destruction. This is a read-only information-job fix. It does not establish a general policy that closing a view should terminate an active transfer.

G9/G10, F/A, R12–14, H09, X05–07. Bound outstanding listing, free-space, thumbnail and status requests; cancel obsolete queries on navigation or destruction and discard late completions by generation. Mutation jobs have their own explicit coordinator ownership and close/quit contract. Test closing views during both a delayed information query and a supervised transfer, with accurate terminal state and no orphan or duplicated job. Pending.

### UP-DOL005 — repeated Empty Trash activation can create duplicate jobs

Source: [7f98031fa1b461c01c447b89382ac41e4112e212](https://github.com/KDE/dolphin/commit/7f98031fa1b461c01c447b89382ac41e4112e212), 11 July 2026. The button previously remained enabled until Trash emptiness changed, allowing repeat clicks to create several jobs and duplicate completion notifications. The patch disables the button immediately and reconnects availability to the job result and actual Trash state. This is an application guard, while cooperating views and backend retries still need an operation-level rule.

G7/G10, D/F, D13–14, H08, X05–06, AR15. Test repeated activation, confirmation cancellation, concurrent cooperating windows, lost result and retry. Only one accepted operation may act on the approved inventory; newly added items must have an explicit scope decision. Verify one terminal receipt and truthful notification, including partial failure. Re-enable the action according to reconciled availability. Pending.

## Resume

Continue with clipboard-owner disappearance/null data, post-paste selection after Keep Both, focus transitions, job ownership and delayed model events. Candidate commits include `9dc1513f`, `804d8119`, `f31ffa68`, `28ed4139`, `5111068e`, `b7973b8b`. Review the remaining KIO items in its own checkpoint. Broader historical messages, issue discussions and regression sources remain pending.

```sh
git -C file-manager/upstream-defects/raw/dolphin log aa113fa9 --format='%H %s' -i --extended-regexp --grep='clipboard|cut.*paste|paste.*cut|selection|trash|job.*(cancel|finish)|rename' -- src
```

Six patches reviewed, grouped into five proposed regression families. No executable local qualification or backend change.


## Checkpoint 2 · Clipboard, paste results and asynchronous selection

Six additional patches inspected (12 total). Reviewed clipboard handling, paste/drop result routing and selected regression additions for split-view activation and repeated inline rename. No upstream or local tests ran.

### UP-DOL006 — clipboard disappearance and format changes invalidate previous cut state

Sources: [9dc1513f8bae968a363ea74af90a4042382d3d20](https://github.com/KDE/dolphin/commit/9dc1513f8bae968a363ea74af90a4042382d3d20), 12 June 2014, KDE bug 335053, and [2099f4a0c5d36fda8d20c54a5b001dacebe0e6db](https://github.com/KDE/dolphin/commit/2099f4a0c5d36fda8d20c54a5b001dacebe0e6db). Reviewed historical clipboard state update changes. Missing clipboard MIME data caused unchecked access; a later/earlier separate historical issue involved stale cut highlighting when the clipboard changed to non-file data. The latter patch changes the update logic so non-file content clears prior state. These specific historical implementations do not establish current cut MIME semantics.

G10, D/F/A, S15–18, B03/B08/B10. Treat clipboard generation and action type as explicit state. Cover absent offer, clipboard owner exit, replacing file cut with copy or text, empty list, incompatible types, disconnect/reconnect and delayed reads. Clear stale cut presentation and do not create a move request without a valid accepted source list and cut intent. An already accepted job retains its own request independent of later clipboard changes. Pending.

### UP-DOL007 — paste/drop results must identify actual outputs and reach the user across views

Sources: [804d8119b3e9afeb900d54814d665f820cb79adb](https://github.com/KDE/dolphin/commit/804d8119b3e9afeb900d54814d665f820cb79adb), 9 January 2013, KDE bug 233335, and [39b77e9861c1318bff1a26627dde3fd1c9c71861](https://github.com/KDE/dolphin/commit/39b77e9861c1318bff1a26627dde3fd1c9c71861). The former changes post-paste/drop selection from predicted basenames to operation-reported destinations after conflict handling; the inspected change uses historical creation/result signals and does not establish durable completion. The latter ensures a drop job's result is connected even when its destination is a different directory, instead of tying error presentation to whether newly created items should be selected in the current view.

G2/G3/G10, F/D/A, P02/05/08, B04–07, H04/06/08. Use the coordinator's actual committed item receipts, including final Keep Both names, to update selection and reveal destinations. A skipped, failed or unattempted item must not be represented as newly created. Cover an occupied original basename, several independent conflict decisions, drop into a subfolder, navigation away before completion, lost UI acknowledgement and reopening the destination. Deliver job errors independently of the current view and apply selection changes only to a matching view generation. Pending.

### UP-DOL008 — repeated pane activation must be idempotent

Source: [f31ffa68145884dc4798c44b3d5f25b128e01ce0](https://github.com/KDE/dolphin/commit/f31ffa68145884dc4798c44b3d5f25b128e01ce0), 6 September 2026, KDE bug 509525. Split view activation previously toggled a pane flag instead of assigning it from the view that sent the activation event. If view state and the flag diverged, a repeated activation selected the other pane. The added regression deliberately desynchronizes state and verifies the correct pane remains active. This refines UP-DOL003.

G10, D/F, S17/S19, X03, B01–02. Deliver explicit pane identity rather than toggle messages at asynchronous boundaries. Test repeated activation, rapid tab/split changes and keyboard Cut/Copy/Paste against distinguishable selections in each pane. Verify the accepted request and eventual completion belong to the intended selection even if focus changes. Pending.

### UP-DOL009 — repeated inline rename can duplicate callbacks or discard editing state

Source: [28ed41399aab91a040ce9fbf3510df5893777dd6](https://github.com/KDE/dolphin/commit/28ed41399aab91a040ce9fbf3510df5893777dd6), 18 July 2026, KDE bug 514401. The patch makes a rename-finished connection unique and adds a regression asserting that another edit request on the same item leaves the live editor intact until explicitly cancelled. The test verifies callback counts and confirms editing was active; it does not exercise a full filesystem commit or recovery.

G6/G10, D/F/A, C05–08, H03, AR15. Treat repeated rename activation as one editing session and accepted operation ID. Repeated key events or delayed duplicate callbacks cannot initiate duplicate mutations. Test repeat activation while typing, cancellation, focus change, re-sort and repeated completion delivery. Require the actual terminal result and correct selection, with one successful accepted rename per commit. Pending.

### Resume

Next review directory-size job lifetime (`5111068e`), test isolation and signal timing (`b7973b8b`), selection of skipped/pasted items (`ce1bdf40`, `67de3b73`), and additional context-menu action state. Continue case-specific review before consolidating Dolphin with KIO application-facing findings. Linked issues and broader history remain open.


## Checkpoint 3 · Background scans, delayed events and test reliability

Six additional patches inspected (18 total), covering directory counts, thread-local job ownership, shared process state and test event timing. No upstream or local runtime tests ran.

### UP-DOL010 — background directory scans must release jobs and model references

Source: [5111068ed16c78b700205f9adf3edd16ca4786cc](https://github.com/KDE/dolphin/commit/5111068ed16c78b700205f9adf3edd16ca4786cc), 21 August 2026. Reviewed the directory-size listing job ownership change. Previously a scan could continue after destruction of the view/updater, retaining its job and UI delegate. The patch attaches the job to the updater and guards access to the model, which has a different destruction lifetime. This corroborates UP-DOL004 for a distinct recursive information task.

G10, A/F, R12–14, H09, N30/N34. Require bounded background scan queues, explicit cancellation when the information consumer disappears and safe disposal after completion. Test rapidly opening/closing views, interrupted large directory counts, late events during model replacement, and a clean repeated browse workload. Track live jobs, descriptors and settled memory. Keep mutation jobs under their separate supervisor. Pending.

### UP-DOL011 — traversal must not change process-global working directory

Source: [19c42048fdab8f9236104b91c4befc70f46866f2](https://github.com/KDE/dolphin/commit/19c42048fdab8f9236104b91c4befc70f46866f2), 14 October 2026, KDE bug 526853. Reviewed the directory-counter patch adding FTS_NOCHDIR. A threaded file traversal could change the process working directory, affecting concurrent operations that rely on relative paths; the upstream report names archive creation as an example. The related added test source remains pending review.

G3/G8/G10, D/F, S19, N03, H09. Keep background traversal local to its explicitly bound directory and avoid changing process-global working directory during threaded jobs. Qualify concurrent counting, independent job paths, relative-path application requests and cancellation, including checking that the process working directory remains unchanged. Prefer explicit per-job paths/handles and child-specific working directories where needed. Pending.

### UP-DOL012 — directory counts and sizes must distinguish incomplete enumeration

Sources: [914cd9010b52125a01e607c0b0f08401be225106](https://github.com/KDE/dolphin/commit/914cd9010b52125a01e607c0b0f08401be225106), and [50b991323351d886d67df179d5a0998c5a44abd5](https://github.com/KDE/dolphin/commit/50b991323351d886d67df179d5a0998c5a44abd5). The first replaces a cumulative generic progress count with per-job accumulation of actual listing batches and explicit filtering. The second prevents a failed child-directory size result from being added to a parent total. Avoiding negative/error arithmetic is useful, but does not establish that the displayed total includes all descendants.

G3/G10, F/A, R02–04/R10–11, H04, N34, IC11. Test paged/streamed directory listings with hidden entries, directories-only filters, empty folders, multiple batches, cancellation and unreadable descendants. Keep per-job/generation totals, distinguish exact values from partial or unavailable totals, use checked wide counters and ensure filtering and display do not change the underlying mutation inventory. File operation resource planning must use independently enumerated accepted scope, not a potentially incomplete cached size. Pending.

### UP-DOL013 — selected file statistics need refresh after external changes

Source: [7d79f850dd11cf3d4fd81be9928b2ddb372adf08](https://github.com/KDE/dolphin/commit/7d79f850dd11cf3d4fd81be9928b2ddb372adf08), 16 October 2026, KDE bug 446084. The model sent item-change notifications for externally modified files but selection statistics were not refreshed until the selection changed. The patch schedules a selection/status update on changed items, avoids work when the status bar is disabled and bounds its coalescing delay. This is event-triggered refresh rather than periodic filesystem discovery.

G10, F/A, R07/R10, S06, X03. Test size and metadata changes while a file remains selected, event bursts, view switching and disabled status UI. Refresh only the matching location/selection generation, coalesce bursts without indefinite staleness, and resnapshot after overflow or lost connection. Any later mutation independently revalidates the accepted file identity and manifest. Pending.

### UP-DOL014 — reliability fixtures must isolate configuration and observe events before startup

Source: [b7973b8b09ba965d7bcc7c9758ebd01360449cff](https://github.com/KDE/dolphin/commit/b7973b8b09ba965d7bcc7c9758ebd01360449cff), 8 September 2026. The test had implicitly depended on user templates and occasionally missed directory-loading completion because observers were installed after the window was exposed. The patch isolates test configuration and registers observers before exposure, accepting an already-received completion. Our repository's existing test-storage restriction requires repository-local fixture and configuration directories. Do not adopt the upstream temporary-home setup verbatim or modify the real user configuration.

G0/G10, F/A, UP-RS035, UP-KIO020. Qualify isolated test configuration, subscribe to expected events before initiating asynchronous work, and explicitly verify both early and delayed completion. A missed observation or timeout is a harness failure or unavailable result rather than a pass. Keep deterministic controls, actual event evidence and separate production startup observations. Pending.

### Resume

Further candidates include `ce1bdf40`, `67de3b73` (paste/selection), `a3765abf` and `5b21e7c3` (preview and information-panel cleanup), `da5f3977` (queue scaling), `dd2cc41f` (counter reset), and `a1c5c5cf` (intermediate size/cancellation). Review remaining application history, linked issues and representative test sources. No claim of full Dolphin history coverage or GUI qualification.


## Checkpoint 4 · Preview lifecycle, queue scaling and pending selections

Six additional patches inspected (24 total). Reviewed preview and information-panel ownership, directory-count queue indexing, cached count invalidation, and paste selection behavior. No upstream build or local tests ran.

### UP-DOL015 — preview and folder-stat requests must stop when their consumer changes

Sources: [a3765abfba11a69afe1e7cf9b1f6ca6ff45a64db](https://github.com/KDE/dolphin/commit/a3765abfba11a69afe1e7cf9b1f6ca6ff45a64db), 19 November 2026, and [5b21e7c3105258f90745ff12e6877e7a8e8cb366](https://github.com/KDE/dolphin/commit/5b21e7c3105258f90745ff12e6877e7a8e8cb366), 15 June 2026. The preview patch centralizes disconnect/cancel/disposal when refreshing or destroying the panel. The folder-stat patch attaches the request to its owning panel so destruction cancels it. Related to UP-DOL004/010, with preview-specific applicability.

G10, A/F, R12–15, H09. Qualify rapid hover/selection changes, delayed or corrupt previews, large files, view closure, mount disappearance and repeated reopen. Limit in-flight jobs, decoded memory and pending results; accept previews only for the current object identity and view generation. Cancel obsolete read-only work without disturbing unrelated mutation jobs. Measure settled RSS and handle/worker counts. Pending.

### UP-DOL016 — duplicate queue lookup can dominate large directory views

Source: [da5f3977db2e589c1f15766131fb87d362687b20](https://github.com/KDE/dolphin/commit/da5f3977db2e589c1f15766131fb87d362687b20), 11 November 2026. The worker maintained two lists for ordinary and priority scans and linearly searched them on every insertion. The patch uses a hash index of queued paths to move existing entries, removes the index when dispatching an entry, and clears it with the queues on stop. The upstream commit reports 56 ms for 5,000 folders and 634 ms for 20,000 in a standalone copy of the older lookup. These are upstream measurements, not our benchmark results.

G3/G10, A/F, R02, K07, N30/N34. Benchmark enqueue, promotion, cancellation and dispatch independently on 1k/10k/50k/100k directory entries. Require bounded memory, deduplicated work per object and view generation, consistent queue/index lifetime and responsive foreground navigation. Include repeated priority changes, navigation while work is queued, a cancelled worker's late completion, and fairness for retained low-priority work. Avoid assuming path text alone implies identical live object identity. Pending.

### UP-DOL017 — cached directory count needs explicit invalidation and state

Source: [dd2cc41fdeed515f8b7921caa9da823e3cba424c](https://github.com/KDE/dolphin/commit/dd2cc41fdeed515f8b7921caa9da823e3cba424c), 13 March 2025, KDE bug 500502. Historical size/count state could remain locked in a pending sentinel and fail to refresh after additions or removals. The patch invalidates counts and schedules recounting on item events; it also changes counting to use a generic processed amount, which later UP-DOL012's patch replaced with job-specific accumulation. Preserve the relationship between these changes rather than accepting the earlier arithmetic as current guidance.

G10, A/F, R07/R10–11, S06, X03, UP-DOL012/013. Model unknown, pending, partial, complete and invalidated values explicitly. Refresh on relevant filesystem events and discard results from superseded scans. Test additions/deletions while a count is pending, repeated events, changed filtering, inaccessible descendants, late results and subsequent successful recount. Avoid an indefinitely pending UI or false exact count. Pending.

### UP-DOL018 — partial paste selection must reconcile as actual items arrive

Sources: [ce1bdf40cf6f8c9b6c7d330df91cd79947617212](https://github.com/KDE/dolphin/commit/ce1bdf40cf6f8c9b6c7d330df91cd79947617212), 9 November 2012, KDE bug 217575, and [67de3b7344fd8a9af89017405b1edda6e1cda9ff](https://github.com/KDE/dolphin/commit/67de3b7344fd8a9af89017405b1edda6e1cda9ff), 4 May 2024, KDE bug 476670. The older patch keeps unmatched pending selected URLs until their entries appear and clears them on navigation/selection reset. The newer patch adjusts paste signal handling and closes anchored selection state before scrolling. Some of those signals are emitted before a durable file operation outcome; they cannot establish committed output for our local protocol. This refines UP-DOL007 with streamed listing and user-selection behavior.

G2/G3/G10, F/A/D, P05, H04/H06, B04–07. Test committed results arriving before or after listing entries, skipped names, Keep Both names, multiple views and user selection changes during completion. Selection based on completed jobs must reflect confirmed actual items only. Bound pending view updates to the matching directory generation and expire them when superseded. Do not overwrite a newer user selection with old job events. Preserve the backend receipt independently of presentation. Pending.

### Resume

The first Dolphin pass now has 18 finding families, with outstanding issue discussions and older history. Remaining candidate areas include the revised directory walk (`389dba3a`), intermediate count cancellation (`a1c5c5cf`), service menu action ownership, and mount/eject behavior. Next consolidate the KIO and Dolphin findings into one operation/application mapping before advancing to deeper GLib/GIO review. No implementation or verification result is claimed.

## Coverage consolidation

The [KDE coverage index](KDE-COVERAGE.md) maps the current KIO and Dolphin finding IDs into shared gate requirements. Broader source and issue review remains open.
