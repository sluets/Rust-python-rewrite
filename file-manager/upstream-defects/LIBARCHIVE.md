# libarchive defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/libarchive/libarchive
- Local partial clone: `raw/libarchive`, no checkout.
- Retrieved HEAD: `2d3a853910193791ca11e71784542603e17f4924`, 19 December 2026.
- 9,014 commits reachable from retrieved HEAD. One bounded subject search surfaced recent archive security, parsing, and extraction changes; four patches were inspected. No upstream build or tests were run.
- Applicability is primarily the later archive gate (G8). Archive format coverage must be based on the actual library/runtime selected by the project; these history findings do not imply libarchive is currently a dependency.

## Findings

### UP-LA001 — extraction callers must enable path safety and propagate errors

Source: [c6c9b3e7ac1d8f71fd3ea9b4db918946e368a3d6](https://github.com/libarchive/libarchive/commit/c6c9b3e7ac1d8f71fd3ea9b4db918946e368a3d6), 11 December 2026.

Example extractors enabled secure symlink, `..` and absolute-path checks and began returning failure when header, data-copy or close operations failed. The fix is a reminder that using a capable archive library does not automatically provide safe extraction: the caller's flags and result handling matter. Proposed G8 cases: traversal and absolute paths rejected before escaping the extraction root; symlink/hardlink interactions cannot escape; write, data-copy and final close errors prevent Success and extract-and-delete retains the archive. Pending. Check exact semantics against the pinned library version and chosen platform backend.

### UP-LA002 — an archive entry cannot simultaneously be treated as hardlink and symlink

Source: [74882a368f0a3635e66fdc87a5088f996188e1fe](https://github.com/libarchive/libarchive/commit/74882a368f0a3635e66fdc87a5088f996188e1fe), 11 December 2026.

Setting a hardlink target now clears the symlink flag. Conflicting entry metadata can otherwise produce type confusion in extraction policy. Proposed G8 fixture: an archive entry with both link forms set in conflicting order must resolve to one explicitly defined type or be rejected; it must never cause an unexpected symlink traversal or write outside the destination. Pending.

### UP-LA003 — huge archive entry counts overflowed an `int`

Source: [d3ea558c06b1d7329e3875685b094c0535ef4455](https://github.com/libarchive/libarchive/commit/d3ea558c06b1d7329e3875685b094c0535ef4455), 28 November 2026.

The internal entry count could overflow after more than `INT_MAX` entries; the change uses a 64-bit internal count and saturates the old public `int` API. This reinforces a resource-budget contract for G8: entry-count limits must use checked wide arithmetic and stop safely before resource exhaustion. Proposed fixture: synthetic count boundary tests plus a practical low configured entry cap; rejection leaves archive and destination inventory unchanged or removes only proven staging. Pending.

### UP-LA004 — sparse extraction to append-only descriptors must write holes

Source: [8230b869678881853148083dfcaa754bbcace1de](https://github.com/libarchive/libarchive/commit/8230b869678881853148083dfcaa754bbcace1de), 21 October 2026.

The reader previously sought over sparse holes when writing to a regular file, but `O_APPEND` makes seeks ineffective for placement. The fix avoids hole seeking for append-only descriptors and non-regular files. Proposed G8 fixture: extract sparse and ordinary entries through append-only and non-regular output paths where supported, then verify final size and bytes including zero-filled holes. Unsupported output behavior must be explicit. Pending.

## Resume

Inspect earlier extraction security fixes and CVE-linked history, plus platform-specific path handling and archive bomb limits. Compare the findings with the archive plan and avoid adding a dependency until product scope and maintenance policy decide the library/runtime. The current checkpoint is a bounded first pass only.

```sh
git -C file-manager/upstream-defects/raw/libarchive log HEAD --format='%H %cs %s' --regexp-ignore-case --grep='CVE\|security\|path traversal\|dotdot\|symlink\|hardlink\|extract.*fail\|overflow\|sparse' -n 80 -- libarchive tar cpio
```

Four patches reviewed, mapped to four proposed G8 families. No dependency, fixture, implementation or qualification result is claimed.

## Checkpoint 2 · Incomplete content, final close and stream verification

Eight additional public patches and regression sources inspected as ancestors of pinned HEAD `2d3a853910193791ca11e71784542603e17f4924` (9,014 reachable commits), including both independent-audit candidates. Twelve distinct selected patches across two checkpoints. Large upstream fixture payloads were not executed or copied into the project. These requirements remain in the later archive qualification gate; no dependency was selected or upgraded.

### UP-LA005 — clean end of data versus incomplete archive

Sources: [080a8715a2189c5f97142607edb2d3d899d174a8](https://github.com/libarchive/libarchive/commit/080a8715a2189c5f97142607edb2d3d899d174a8), 22 August 2026, and [402d829d2f0f28f304263d12769bbd3674bb4ba7](https://github.com/libarchive/libarchive/commit/402d829d2f0f28f304263d12769bbd3674bb4ba7), 20 July 2026. The first differentiates missing subsequent RAR volumes from normal final end-of-file and includes an upstream regression test. The second rejects ending a WARC entry before its declared length. A successful end-of-stream alone is insufficient to establish an entire requested object.

G0/G8, D/F, A06/A10–14, F04–06/F20, UP-GVFS021. Qualify benign incomplete input (missing volume, truncated file, interrupted read) and full valid control for each adopted format. Verify actual expected entry inventory, size and declared content; preserve the archive and refuse to publish any unverified result. Unsupported formats remain unavailable. Pending.

### UP-LA006 — final output-close error must survive automatic disposal

Sources: [bbf39309f9d4535670d3959766e4f3c24e03c0d0](https://github.com/libarchive/libarchive/commit/bbf39309f9d4535670d3959766e4f3c24e03c0d0) and [bb02caca991f5aa305e4e594cc1afbc35409e4ad](https://github.com/libarchive/libarchive/commit/bb02caca991f5aa305e4e594cc1afbc35409e4ad), 22 October 2026, issue 1713. The writer previously ignored a client's close result so the public close/free functions could report success while an error was recorded. The fix propagates the status, and the regression checks successful, failed and warning close results and that the callback executes once.

G0/G8/G10, D/F, A10–14, F06/F20, UP-GIO009/015/017, UP-GVFS022. Qualify each adopted library/runtime's header, data, finish-entry, close and free outcomes with independent error controls and exact retained inventory. Do not treat archive existence or successful disposal as verified completion; retain source archive/input on failures. Pending.

### UP-LA007 — an omitted archive entry must affect terminal status

Source: [f960d2d83cb1838445c1d3354ac2904f634a3d1f](https://github.com/libarchive/libarchive/commit/f960d2d83cb1838445c1d3354ac2904f634a3d1f), 18 October 2026, issue 3701. A rejected entry header could be warned about and omitted while the utility returned zero. The patch records failure for the rejected entry and reports errors while reading the source payload after its header. This corroborates independent tree inventory and per-item outcomes.

G0/G3/G8, D/F, F05/F20–22, A10–14, H04, UP-NAU004/014. Check mixed entry failures, omitted item, source read failure and warnings with positive tool exit controls. Verify all expected entries and complete bytes independently; distinguish partial output and never delete source based on utility exit alone. Pending.

### UP-LA008 — stream capabilities and actual read/seek outcome

Source: [2874f64575a877167b82f65c6df4f69c97a95dee](https://github.com/libarchive/libarchive/commit/2874f64575a877167b82f65c6df4f69c97a95dee), 16 October 2026. Adds focused upstream tests for seekable/nonseekable file streams, seek error and offset restoration, read error versus EOF, buffered and unbuffered streams, and large-file offsets. Reviewed test scope and representative assertions, not an execution. These checks reinforce that fallback after an I/O failure needs explicit capability and position evidence.

G0/G1/G8, F/D/A, K04, F04–05/F07, N34, UP-GIO011, UP-RS012. Qualify regular-file input, any supported nonseekable profile, checked offsets, interrupted/short reads, real read error versus normal EOF and failed seek. For the file-manager's initial regular-file operation, reject unsupported input types and preserve complete manifest verification. Pending.

### UP-LA009 — sparse metadata validation before applying extent state

Sources: [a67ad6c101957aa69f19f1e33638f73a362bc8c6](https://github.com/libarchive/libarchive/commit/a67ad6c101957aa69f19f1e33638f73a362bc8c6) and [baa8b399537f8361bd7136c189a5e765c975a3b7](https://github.com/libarchive/libarchive/commit/baa8b399537f8361bd7136c189a5e765c975a3b7), 24 October 2026. The change validates sparse extent accounting before adding a list entry and ensures invalid map warnings have diagnostic information. The corresponding tests establish defined regular-file fallback behavior. Whether that fallback satisfies a file-manager extraction contract depends on accepted type, content and logical size; silent reinterpretation is not qualified by library behavior alone.

G4/G8, D/F, K12/N34, A06/A10–14, UP-LA003/004. Use independent benign sparse files, configured resource limits and invalid metadata/refusal controls. Verify logical extent bounds and exact byte content, and report any mismatch or unsupported representation; preserve inputs. Pending.

### Resume

Nine finding IDs mapped across 12 inspected patches. Both named independent audit candidates are reviewed; additional format-specific history, advisory and runtime compatibility review continues when G8 approaches. Continue PCManFM-Qt and libfm-qt first-pass research. No archive operations or tests executed.
