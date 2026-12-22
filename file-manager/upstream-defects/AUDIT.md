# Independent review of initial upstream collection · 22 December 2026

## Assessment

The initial collection is a credible discovery pass. All 62 originally cited commit hashes resolve and are ancestors of their recorded repository HEADs. All eleven recorded HEADs and reachable-history counts match the local clones. The 120,514 total counts commits across repositories, including shared ancestry and unrelated changes. It is an inventory, not a count of individually inspected fixes. The audit checked every cited commit subject against its finding heading, independently searched all eleven HEAD histories for high-risk messages, and read additional selected patches and the pinned rsync receiver. Full patch-by-patch validation of the original findings and linked issue discussions remains open.

| Repository | Reachable commits | Original cited patches |
|---|---:|---:|
| rsync | 8,157 | 2 |
| KIO | 9,159 | 7 |
| GLib | 33,905 | 8 |
| GVfs | 6,834 | 6 |
| Nautilus | 27,804 | 10 |
| Thunar | 13,388 | 6 |
| Nemo | 2,700 | 5 |
| Caja | 1,843 | 4 |
| libfm | 3,273 | 6 |
| UDisks2 | 4,437 | 4 |
| libarchive | 9,014 | 4 |
| Total | 120,514 | 62 |

## Corrections and expanded findings

- Correct UP-LFM001 from G5 (replacement) to G6 (move). Partial source removal is a move contract even without replacement.
- UP-RS003 establishes that the pinned worker intentionally tolerates a growing source. UP-RS004 establishes the separate worker fsync and close failure boundaries after progress. These are G0/G1 work, before expanding copy features. See [rsync](RSYNC.md).
- UP-NEMO005 adds the missed ownership correction already referenced by the original research plan. See [Nemo](NEMO.md).
- Initial source coverage omits Dolphin itself, PCManFM-Qt/libfm-qt, COSMIC Files and Yazi, all present in the wider research inventory. KIO and libfm are useful but have distinct application consumers. Solid and Ark belong in the device and archive work respectively.
- All component checkpoints describe bounded searches. Issue trackers, open reports, advisories, release notes, follow-up changes and older operation-specific history are still incomplete. No local fixture coverage may be inferred.

## Remaining review queue

Prioritize current copy-v1 over later features. Continue rsync path-scoped history and pinned-version applicability before G1 closes. Review all existing patch claims against actual diffs and linked regressions, including reversions. Then expand by operation and gate. The following uncited candidates were surfaced by the independent message search and await patch inspection. These are leads only.

| Component | Candidate | Review focus |
|---|---|---|
| GLib | `3f705ffa1230757b910a06a705104d4b0fee2c05`, `6cff88ba18b3bc0d118308f109840cb163dcea03` | Truncation and replacement sync |
| KIO | `f34c2cf0abf12a96806f9eaac5153dd764ea2215`, `750866a85804478d9be0f5f50c42bfbdc4e94a5b` | Safer overwrite and batch-copy tests |
| Nautilus | `e613a10b8860f762bac8e88fb7b21fcff987742a`, `62a4f09390781afd66715eca568f045dcb840801` | Job lifetime and move error propagation |
| GVfs | `6af03154d8ca46bf91281cd30f84a2b9ede08689`, `f45b677201abb6b8471fa5bc935afda420c28c39` | Close error and signed write result; assess remote-only scope |
| libarchive | `080a8715a2189c5f97142607edb2d3d899d174a8`, `402d829d2f0f28f304263d12769bbd3674bb4ba7` | Missing archive volume and truncated entry |

Reproducible candidate query (run per local clone):

```sh
git log HEAD --format='%H %s' -i --extended-regexp --grep='data.loss|data corruption|silently (fail|ignore|overwrite)|incorrectly (delete|remove)|unsafe (delete|remove)|false success|overwrit.*(source|original)|truncat.*(file|data)'
```

Search results include unrelated commits. Path-scoped examination and explicit candidate dispositions are required for a deeper review. The initial pass is accepted as research input; comprehensive defect review remains open. No backend tests were run in this audit.

**Home continuation:** both GVfs audit candidates were inspected at the original pinned history and are now recorded as UP-GVFS022–23. The watcher-thread predecessor to UP-GVFS009 is UP-GVFS024. See [GVfs checkpoint 7](GVFS.md#checkpoint-7--independent-audit-and-watcher-thread-follow-up).

The two named Nautilus audit commits have now been inspected (UP-NAU016–17). See [Nautilus checkpoint 2](NAUTILUS.md#checkpoint-2--file-operation-follow-ups-and-independent-audit).

The two named libarchive audit commits have now been inspected as UP-LA005. See [libarchive checkpoint 2](LIBARCHIVE.md#checkpoint-2--incomplete-content-final-close-and-stream-verification).
