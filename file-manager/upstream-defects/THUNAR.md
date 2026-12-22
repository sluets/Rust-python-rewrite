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
