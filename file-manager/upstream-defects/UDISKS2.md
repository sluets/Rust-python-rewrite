# UDisks2 defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/storaged-project/udisks
- Local partial clone: `raw/udisks`, no checkout.
- Retrieved HEAD: `3189c93c5c3f04333ba3b096d8e4ca0d79270c1e`, 15 December 2026.
- 4,437 commits reachable from retrieved HEAD. One bounded subject search was used to identify candidates; four patches were inspected. No upstream build or tests were run.
- Scope: mount/eject coordination and device-facing behavior relevant to a future file-manager integration. The project does not itself implement file copy and mutation tests remain out of scope.

## Findings

### UP-UD2-001 — mount-point name reservation had a TOCTOU race

Source: [d0379bf09faf294e4b0af049ce1424473f51ff7a](https://github.com/storaged-project/udisks/commit/d0379bf09faf294e4b0af049ce1424473f51ff7a), 27 August 2026.

The previous `exists` check followed by `mkdir` allowed concurrent mount requests to choose the same candidate. The fix uses `mkdir` itself as the atomic reservation inside the uniquification loop. This supports the backend's mount-generation and changed-device tests: a path string or preflight existence check cannot establish exclusive ownership. Proposed integration case: two concurrent mount requests race for one mount base; each must get a distinct reserved directory or one clear failure. If later mount setup fails, cleanup may remove only the directory reserved by that request and only while its identity is still owned. Pending.

### UP-UD2-002 — failed fstab mount could leave a stale mount-point directory

Source: [a66dc4c660528f09148d686111e3ac8bf453950a](https://github.com/storaged-project/udisks/commit/a66dc4c660528f09148d686111e3ac8bf453950a), 9 March 2026.

The failure path after creating a mount-point directory did not clean it up. The fix tracks whether this request created the directory and removes it on subsequent mount or authorization failure. Proposed fixture: distinguish a pre-existing directory from one created by the current attempt; inject authorization and mount failures; preserve pre-existing contents and avoid removing a replaced or non-empty directory. This is cleanup ownership coverage, not permission to recursively remove anything. Pending.

### UP-UD2-003 — cancellation of a format job could report success

Source: [c48355d0a9a68cbb8c398d8422f944ea0540b551](https://github.com/storaged-project/udisks/commit/c48355d0a9a68cbb8c398d8422f944ea0540b551), 25 February 2026.

The format monitor loop could leave on cancellation and fall through to a successful return. The fix explicitly returns a cancellation error. Formatting is an explicit non-goal for the file manager; apply the general contract only to supported mount/eject or future operation jobs: cancellation must never map to success, and a canceled response must not imply that the external operation was rolled back. Proposed simulated integration case: cancel after request acceptance and during a delayed completion; report canceled/unknown until observed device state is reconciled. Pending; no formatting operation proposed.

### UP-UD2-004 — private mount options lacked safety defaults

Source: [5e7277debea926370e587408517560afe87d28c9](https://github.com/storaged-project/udisks/commit/5e7277debea926370e587408517560afe87d28c9), 5 June 2025.

The private mount used while taking filesystem ownership was changed to request `nodev,nosuid`, plus `errors=remount-ro` for selected filesystems. This is not a file-copy contract and does not establish that all mounts should receive the same options. Record as a security review prompt for any future privileged helper or mount integration: use least privilege, make option policy explicit per filesystem and do not infer that a successful mount is writable or safe for a mutation. Pending; no implementation change.

## Resume

Review remaining UDisks2 history for mount state races, removal/eject ordering and permission behavior, then review libarchive. Separate project defects from requirements that only apply if Shell Lab later integrates that service. Existing filesystem observation and mount lifecycle cases remain in G9; no new direct disk mutation capability is proposed.

```sh
git -C file-manager/upstream-defects/raw/udisks log HEAD --format='%H %cs %s' --regexp-ignore-case --grep='mount\|unmount\|eject\|remove\|race\|permission\|cancel\|device.*gone' -n 60 -- src
```

Four patches reviewed, three applicable proposed integration refinements and one explicit formatting non-goal. No local fixtures, implementation or qualification results are claimed.
