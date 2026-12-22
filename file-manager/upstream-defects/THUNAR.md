# Xfce Thunar defect review

## Checkpoint 1 · 22 December 2026

- Public mirror: https://github.com/xfce-mirror/thunar
- Local partial clone: `raw/thunar`, no checkout.
- Retrieved HEAD: `253cf5f219427c6edda4b85dfcb8d62c27e666ff`, 22 December 2026.
- 13,388 commits reachable from HEAD. Initial two bounded subject/message searches (65 and 60 maximum results), six selected patches inspected including relevant portions of larger changes. No source build or test execution. Thunar is a reference implementation, not a dependency.

## Findings and proposed regression coverage

### UP-THU001 — byte comparison and direct-I/O verification

Sources: [3828d868a892359cf71a7b58d05137c7b66bd758](https://github.com/xfce-mirror/thunar/commit/3828d868a892359cf71a7b58d05137c7b66bd758), 17 October 2024, and [e62022e949afba7cc00753e81b6084caf608251e](https://github.com/xfce-mirror/thunar/commit/e62022e949afba7cc00753e81b6084caf608251e), 25 October 2024; linked issue #1471. Earlier optional checksum verification was identified in a1f5df54 (2021), patch pending review.

Thunar replaced hashing both files with streaming byte comparison, then added Linux O_DIRECT reads for local destination verification to reduce reliance on the kernel page cache. The latter patch queries direct-I/O alignment through statx where available, allocates aligned buffers, performs a trial read, and falls back to ordinary reads if direct I/O cannot be established. Its commit message explicitly acknowledges storage/controller and network caching limitations. This is useful evidence of a mature file manager independently addressing the verification concern that motivated our N43 test.

Applicability: F/D, G0 checker qualification, G1 verification and G4 filesystem profiles, related K03–04, K08–09, F04–06, N43 and AR03. The existing independent source manifest and digest remain important for retry and recovery. Comparing two live files would not independently prove either matches the accepted original.

Proposed fixture family and engineering follow-up:

- Evaluate a separately qualified direct-I/O destination verifier after successful sync, using held identity-checked handles. Compare throughput and CPU cost with the existing independent hash path, retaining the accepted manifest and separate readback. Do not change the current engine or dependency pin during research.
- Check empty files, one byte, filesystem/block alignment boundaries minus/equal/plus one, sparse files, unaligned final tails, files larger than RAM, and differing short-read lengths from source and destination. Accumulate stream reads correctly rather than treating differing chunk boundaries alone as content mismatch.
- Qualify statx alignment available/unavailable, unsupported direct-I/O open/read, alignment errors, allocation failure, cancellation, and real EIO during the trial or subsequent reads. If a stronger verification mode is explicitly requested, report its actual achieved mode and any inability to perform it. Treat confirmed I/O errors as failures; a cached fallback must never conceal an observed storage error.
- Compare known source-manifest bytes with the stable destination identity after sync, and inject source or destination changes during verification. Test independently retained manifests after remount and controlled power interruption. Direct I/O can reduce kernel cache involvement but cannot establish physical persistence by itself.

Pending. Direct I/O is an evaluation candidate, not yet an adopted feature or additional mandatory runtime dependency.

### UP-THU002 — interrupted-copy cleanup removes by path

Source: [4294980556650d0ec6324d410a6162f6b860233d](https://github.com/xfce-mirror/thunar/commit/4294980556650d0ec6324d410a6162f6b860233d), 28 July 2021.

Historical change tries to delete the destination on direct-copy failure or the .partial name on staged-copy/rename failure, ignoring the original cancellation token and any cleanup error. It illustrates the practical motivation to remove incomplete files, but a failed operation does not establish authority over a destination name. The historical patch does not independently prove surviving source bytes or ownership.

Applicability: D, G1/G5, related AR01–02, AR09–13, UP-KIO007 and UP-NAU002.

Proposed variants: failure before destination creation with a pre-existing final name, collision on a partial name, late rename failure after staging, cancellation and cleanup unlink failure. Preserve unrelated destinations and unique verified source bytes. Require durable cleanup intent, verified owned inventory and explicit cleanup-pending/recovery outcomes. Deduplicate the common mechanism with existing AR cases while adding uncovered fault boundaries. Pending.

### UP-THU003 — overwrite response lost across move fallback

Source: [8194689218ce19cfa57b031388216c3c1dba8001](https://github.com/xfce-mirror/thunar/commit/8194689218ce19cfa57b031388216c3c1dba8001), 15 February 2026; linked issue #1794.

The direct move and copy/delete fallback could separately ask the same conflict question. The fix stores one response per transfer node and carries it through the fallback. It distinguishes subsequent retry/skip responses from the original conflict result. This corroborates the independently observed Nautilus move-fallback issue.

Applicability: D/A, G2/G6, related UP-NAU005, P08–10, M03, IC13.

Proposed variant: preserve a bound decision through an EXDEV fallback, including Skip, Keep Both, Merge, Replace and cancel at their qualified gates. Distinguish the later retry/skip response to an I/O error from the original replacement approval. Confirm a changed destination requires a fresh decision and an unchanged destination does not generate duplicate prompts. Include operation retry after lost response with persisted choices. Pending.

### UP-THU004 — Trash failure offers permanent deletion

Source: [3d377f91b84cfd01b6526ea733bd4f568faf59ec](https://github.com/xfce-mirror/thunar/commit/3d377f91b84cfd01b6526ea733bd4f568faf59ec), 23 December 2019; linked bug #15975.

The historical change adds a permanent-delete question after a failed GIO Trash request, including all/none responses. The important local distinction is the additional destructive authorization required for an unavailable Trash. An ambiguous failure or stale selection provides insufficient deletion authority.

Applicability: D, G7/G10, related D04–05, V06, UP-GIO002.

Proposed fixture: mixed selection with a Trash success, permission-denied Trash, unsupported Trash and ambiguous interruption. Default failure behavior preserves non-trashed originals. If the user separately requests permanent deletion, present the exact current authorized inventory, validate that the original identity remains at its name and exercise cancellation, stale approval, all/none choices and a replaced source. No reuse of Trash consent as permanent-delete consent, and no deletion of an ambiguous retained recovery copy. Pending.

### UP-THU005 — unnecessary move-to-copy/delete fallback

Source: [89e4b9506f757537893ec3c579c14d06ab44415f](https://github.com/xfce-mirror/thunar/commit/89e4b9506f757537893ec3c579c14d06ab44415f), 26 August 2019; linked bug #15727.

The change enables a native overwrite move after the user's decision and limits fallback to specified GIO errors (unsupported, would merge, would recurse). Previously a wider set of unsuccessful native moves could lead to copy/delete. It also propagates a replacement-confirmed value to collected child nodes, which needs care when applying our directory-merge versus per-item replacement authority.

Applicability: D/F, G3/G5/G6, related M01–03, M11, P06–09 and UP-KIO005.

Proposed fixture: route direct move failure based on confirmed semantics. Exercise same-mount supported rename, EXDEV, permission denial, read-only mount, busy entry, EIO, source disappearance and incompatible target types. No automatic copy/delete fallback after terminal errors or an ambiguous native mutation. For an authorized fallback, retain the source until verified durable publication and enforce independently bound replacement decisions per child. Verify that same-mount native rename preserves identity and avoids unnecessary payload transfer. Pending.

## Resume

Review the earlier checksum feature a1f5df54, recent copy failure message 1a39194f, D-Bus overwrite crash 7074fbc6, non-empty Trash restoration 92b29110, Trash undo/redo 886264da and statusbar cancellation/cache changes 501c503b and f4d4cc55. Inspect linked Xfce issues and source evolution after historical cleanup fixes. Compare verification-mode proposals with N43 and existing home-drive readback strategy. All five fixture families remain pending; detailed source/dependency history review is incomplete.

```sh
git -C file-manager/upstream-defects/raw/thunar log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail\|verify' -n 65
git -C file-manager/upstream-defects/raw/thunar log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='cancel\|symlink\|trash\|mount\|conflict' -n 60 -- thunar/thunar-transfer-job.c thunar/thunar-io-jobs.c thunar/thunar-job.c
```

## Checkpoint 2 · Verification, operation context and Trash/UI lifecycle

Eleven named and related patches inspected against pinned HEAD `253cf5f219427c6edda4b85dfcb8d62c27e666ff` (13,388 reachable commits). One repeats the prior UP-THU003 patch and was checked in context; ten newly inspected patches bring the total to 16 distinct patches across the two checkpoints. No upstream or local tests executed.

### UP-THU006 — verifier failures must not compare equal as missing digests

Source: [a1f5df5456c18cb5876cd50d50f2b270420a6230](https://github.com/xfce-mirror/thunar/commit/a1f5df5456c18cb5876cd50d50f2b270420a6230), 12 August 2021, issue 511. This introduces the optional checksum verification preceding UP-THU001. The reviewed historical comparator obtains two possibly failing checksums and compares the results; the surrounding copy path relies on the accompanying error. This reinforces independent read-error qualification and the distinction between a valid digest and missing evidence, rather than proving an installed-runtime failure.

G0/G1, D/F, F04–06/F20, K04, N43, UP-THU001, UP-RS012/035. Test one and both checksum reads failing, cancellation, short/zero reads, complete wrong digest and empty valid content. Require a verified accepted manifest, no success on absent or invalid digest, and exact per-item error. Pending.

### UP-THU007 — copy versus source-removal failure must be identifiable by item

Source: [1a39194fa45c9d80fd23c2c95d0d0308696b13c2](https://github.com/xfce-mirror/thunar/commit/1a39194fa45c9d80fd23c2c95d0d0308696b13c2), 7 March 2025, issue 1570. The patch includes the file display name and distinguishes copy from move failure in retry/skip prompts. This is a diagnostics improvement, not proof that all underlying errors are handled correctly.

G1/G6/G10, F/D, F07–09, M08–09, H03–04. Verify structured job/item ID, operation phase and actual cause apart from display text. Distinguish failed transfer from committed destination with retained source, and scope retry or skip to the intended item. Pending.

### UP-THU008 — optional undo record must be independent of mandatory operation evidence

Source: [7074fbc6e8ce7a466d0a8e15f5295cd33fd3e864](https://github.com/xfce-mirror/thunar/commit/7074fbc6e8ce7a466d0a8e15f5295cd33fd3e864), 10 January 2023, issue 1002. Overwrite through a D-Bus entry point could try to update a nonexistent optional undo operation. The patch guards both overwrite and add-log paths with the logging mode. The mandatory durable operation journal has a different role from optional user undo history.

G0/G1/G5/G10, F/A/D, AR15, H09, UP-NAU016. Exercise invocation without a window or undo support, failure of optional logging, callback loss, and required journal failure separately. Never allow lack of optional history to omit mandatory intent/receipt evidence or crash a mutation. Pending.

### UP-THU009 — restoring a nonempty tree needs explicitly qualified fallback

Source: [92b29110322e27489709ce293b58455884576ca5](https://github.com/xfce-mirror/thunar/commit/92b29110322e27489709ce293b58455884576ca5), 22 February 2018, bug 13535. Restore of nonempty directories could leave a Trash copy under the no-fallback move policy; the patch permits fallback for Trash restore. The change itself does not establish verified durable restoration or safe metadata cleanup.

G3/G6/G7, D/F, D11–14, M02/M08–09, UP-GVFS002/003, UP-GIO026. Restore nested, empty and nonempty directory structures on qualified mounts, force allowed fallback, inject interrupted child copy and later source cleanup failure, and account for surviving payload and restore info. No removal until durable destination verified and exact restore target authorized. Pending.

### UP-THU010 — repeated Trash operations require stable job/item identity

Source: [886264da0754210fda44c23ec69cfd56015d09f7](https://github.com/xfce-mirror/thunar/commit/886264da0754210fda44c23ec69cfd56015d09f7), 5 October 2022, issue 819. The previous logging layer treated matching operation content as evidence of redo and rewrote old timestamps. The patch separates a redo-specific timestamp update from ordinary history commits. Generic undo/redo remains outside initial scope; approximate time and matching names do not prove object identity.

G7/G10 conditional undo, D/F, D11–14, H05, AR15, UP-NEMO004. Verify independent Trash payload/metadata identity across repeated same-name operations and restore collision. A repeated user request or regenerated timestamp cannot grant cleanup authority over another item. Pending for supported Trash restore; generic undo deferred.

### UP-THU011 — status summaries need cancellable, immutable metadata snapshots

Sources: [501c503b7941320b7f3c0b7abd3f3622c9050042](https://github.com/xfce-mirror/thunar/commit/501c503b7941320b7f3c0b7abd3f3622c9050042), 15 October 2026, and [f4d4cc55cded8e1ae624d49df8781cb6135e8214](https://github.com/xfce-mirror/thunar/commit/f4d4cc55cded8e1ae624d49df8781cb6135e8214), 19 October 2026. The earlier patch propagates cancellation through file and filesystem-space queries and publishes results via a checked completion handler. The following patch snapshots cached metadata and queries only missing entries, with tests for isolation, fallback and cancellation. Avoid both stale summaries and redundant I/O.

G3/G9/G10, A/F, R02–04/R10–15, U16–18, H04/H09, UP-DOL010/017, UP-GVFS012/024. Test pre-cancelled and in-flight metadata tasks, fast selection changes, slow or unavailable volume, cache invalidation, missing optional attributes, missing required capacity and distinct generation. Check actual summary inventory and bounded idle/worker counts. Pending.

### UP-THU012 — intermediate-file publication and replacement policy

Sources: [7344cd3d7a8718010a6f818a0da9df966ec3c0aa](https://github.com/xfce-mirror/thunar/commit/7344cd3d7a8718010a6f818a0da9df966ec3c0aa), 18 July 2021, and [e3d3720710425ea2d0f9b7a0cc44ff05aebc965b](https://github.com/xfce-mirror/thunar/commit/e3d3720710425ea2d0f9b7a0cc44ff05aebc965b), 21 December 2022, issue 974. The initial optional intermediate-name copy distinguishes incomplete data from a published file. The historical implementation also removes an existing intermediate name based on path; the later replacement patch removes an occupied destination before creating the new copy. These historical policies do not meet our independently owned staging and preservation contract. Reinspection of [81946892](https://github.com/xfce-mirror/thunar/commit/81946892) confirms UP-THU003 preserves per-node responses across fallback.

G1/G2/G5/G6, D/F, AR01–02/09–14, P03/P08, C06b, UP-THU002/003, UP-NAU017, UP-RS006/016. Require unique private staging with independently established ownership, preserve unrelated names and accepted old destination until verified durable replacement; never assume a partial-looking name is disposable. Pending.

### UP-THU013 — successful content transfer with unsupported metadata is a separate capability outcome

Source: [6ca1168e181377523d4b0b0bf4f690ef4562e37a](https://github.com/xfce-mirror/thunar/commit/6ca1168e181377523d4b0b0bf4f690ef4562e37a), 1 February 2026, issue 1782. A reported successful copy could also supply a not-supported error for features such as metadata. The patch clears that error when the return value is successful. That does not independently establish which required attributes were preserved. Shell Lab's declared metadata policy must determine whether that outcome is accepted.

G0/G1/G4, D/E/F, K15–18, G03–09, F20, UP-GIO008/028, UP-NEMO005. Inject a positive transfer response with missing required or explicitly optional attribute, unsupported metadata profile, contradictory result, and a fully supported control. Verify content and each required attribute independently. Refuse or report explicit approved conversion; never silently treat a contradictory result as fully qualified. Pending.

### Resume

Thirteen finding IDs recorded across 16 distinct reviewed patches. All named Thunar handoff candidates examined, with related partial-name and conflict-policy changes. Current G1 applicability emphasizes checked verification outcomes, stage ownership, mandatory journal independence and exact diagnostics. Broader history, issue discussions and tests remain open. Continue Nemo and Caja comparison next.
