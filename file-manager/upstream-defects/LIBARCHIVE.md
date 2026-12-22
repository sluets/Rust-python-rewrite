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
