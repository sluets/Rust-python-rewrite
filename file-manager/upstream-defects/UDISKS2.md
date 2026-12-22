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

## Checkpoint 2 · Mount lifecycle, state locking and device availability

Eleven additional public patches verified as ancestors of recorded HEAD `3189c93c5c3f04333ba3b096d8e4ca0d79270c1e` (4,437 reachable commits) and inspected. Fifteen selected patches across two checkpoints. Focus on read-only discovery and service-mediated mount/eject semantics. No device operations, privileged actions, UDisks builds or local tests performed.

### UP-UD2-005 — bounded mount name allocation and occupied mountpoint refusal

Sources: [fd9674c94aca8860e12fbc870b08ee42f96d1bfc](https://github.com/storaged-project/udisks/commit/fd9674c94aca8860e12fbc870b08ee42f96d1bfc), 9 March 2026, and [e86ea628177c3ea67525175f73a143e15ea74d67](https://github.com/storaged-project/udisks/commit/e86ea628177c3ea67525175f73a143e15ea74d67), 12 May 2019. The first bounds mountpoint name allocation when candidates are occupied; the second checks the actual mounted device before accepting a configured mountpoint match. These reinforce UDisks-managed allocation and independent validation of the intended volume identity; labels and configured paths are not authority.

G0/G1/G9, D/F/A, S10, U08–11/U15/U18, AR16, UP-UD2-001/002, UP-RS034. Use synthetic mount records with occupied paths, duplicate labels, unavailable IDs, stale configuration and exhausted candidate namespace. Refuse ambiguous bindings and never cover an unrelated mounted volume. No host policy edits or real mount changes for these fixtures. Pending.

### UP-UD2-006 — cleanup completion and active device operations must be coordinated

Sources: [a49399b3708ac4f10b026ae4636f7bddb917cc06](https://github.com/storaged-project/udisks/commit/a49399b3708ac4f10b026ae4636f7bddb917cc06), 11 April 2019; [9c8ed537c16abf18797dcb58805f159d6d774388](https://github.com/storaged-project/udisks/commit/9c8ed537c16abf18797dcb58805f159d6d774388) and [502c5163d826e76325cde9ba3a51a592058ba81f](https://github.com/storaged-project/udisks/commit/502c5163d826e76325cde9ba3a51a592058ba81f), 16 December 2019. The first performs cleanup before returning from an unmount method for UDisks-created mountpoints, with accompanying interface documentation. The later pair serializes cleanup relative to active block-device operations, skips busy devices, and schedules reconciliation after the operation releases ownership. No generic cleanup authority flows from a successful method completion.

G1/G9/G10, D/F/A, U05–11/U15, AR16, UP-GVFS004/011, UP-NAU012. Simulate active mutation job, explicit unmount, busy or delayed service result, filesystem state update and owned mountpoint cleanup; externally managed paths remain out of our cleanup authority. Check actual mount disappearance, deferred event processing and no fallback writes after loss. Pending.

### UP-UD2-007 — service reply and published device properties can be ordered differently

Source: [bd19c35911ee94fd1a4937d759597f5db866f23d](https://github.com/storaged-project/udisks/commit/bd19c35911ee94fd1a4937d759597f5db866f23d), 25 March 2020. Adds synchronous device-event processing before completing several filesystem calls, including mount, to improve the consistency of the exposed properties. The caller still needs to reconcile observed device state with the intended identity.

G9/G10, F/D, U01/U05–11/U15, UP-GVFS001/004. Exercise reply before properties, properties before reply, delayed or missing event, duplicate result, provider loss and new generation. Subscribe before discovery and keep operations pending/uncertain until independent actual state is known. No service polling. Pending.

### UP-UD2-008 — power-off success does not independently prove cache persistence

Source: [429892f2ec39d66732bee0f78d093eb6d2c5433f](https://github.com/storaged-project/udisks/commit/429892f2ec39d66732bee0f78d093eb6d2c5433f), 25 March 2014, linked freedesktop bug 71802. The historical power-off path adds a device cache synchronization request and treats unsupported hardware responses as warnings. This is a useful distinction between a service's removal outcome and our earlier durable file/parent/journal checks.

G1/G9/G10, D/F, F06, N43, U05–10, UP-GVFS004, UP-GIO013–15. Require file and directory synchronization and settled writers before requesting removal; verify actual returned errors and remaining device state. A successful service outcome cannot replace independent remount readback or a qualified hardware persistence experiment. No raw storage commands, direct power-off implementation or live destructive tests. Pending.

### UP-UD2-009 — NVMe device graph and capacity may be incomplete during discovery

Sources: [f032f09cc7600b814747ce31741a4678a058856d](https://github.com/storaged-project/udisks/commit/f032f09cc7600b814747ce31741a4678a058856d), 31 March 2026, and [bff6882c937faee1e6819a52172a65234e77ef38](https://github.com/storaged-project/udisks/commit/bff6882c937faee1e6819a52172a65234e77ef38), 25 February 2026. The first derives missing controller capacity from authoritative namespace events instead of a potentially incomplete coldplug object lookup, matching related namespaces to controller parentage. Tests were adjusted for size discovery. The second tolerates an absent subsystem mapping during removal.

G0/G9/G10, F/A/D, U01/U08–11/U15/U18, N33, UP-GVFS011, UP-NEMO011. Simulate namespace-before-controller and controller-before-namespace discovery, partial/unknown capacity, duplicate remove and missing graph entries, multiple controllers and provider reconnect. Use independently measured mounted filesystem space for transfer reservations, never controller aggregate capacity. Pending.

### UP-UD2-010 — mount-list sentinel and busy error interpretation

Sources: [f1d82dac809bf1c67cce95393e406fdde77c8feb](https://github.com/storaged-project/udisks/commit/f1d82dac809bf1c67cce95393e406fdde77c8feb), 4 March 2026; [d8fa361eec2706091e9d7f166f63bb5c0f663f4b](https://github.com/storaged-project/udisks/commit/d8fa361eec2706091e9d7f166f63bb5c0f663f4b), 30 April 2012. One patch corrects a length check that counted a null sentinel as evidence of a mounted filesystem, causing unnecessary size queries. The older correction handles changed busy-error wording in an unmount utility. Shell Lab should use typed service errors plus independently observed mount state and avoid brittle diagnostic-text inference.

G0/G9/G10, F/A/D, U05–11/U16–18, R12, UP-GVFS004, UP-CAJA003. Test empty/absent/multiple mount list, missing attributes, busy/denied/unknown service error and changed localization. Correctly identify unavailable or still-mounted state, do not initiate repeated queries when idle, and do not force unmount. Pending.

### Resume

Ten finding IDs across 15 selected patches. Continued review covers mount lifecycle and actual identity, resource and callback ordering, and NVMe discovery rather than privileged disk manipulation. Additional history, related issues, supported runtime and service simulations remain pending. Continue libarchive next.
