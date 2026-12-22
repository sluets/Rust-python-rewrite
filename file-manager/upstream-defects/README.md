# Upstream defect review progress

Started 22 December 2026. Review one component at a time, starting with rsync because copy-v1 delegates transfers to the pinned 3.5.2-g41bbd895 runtime. The [review method](../UPSTREAM-RESEARCH.md#historical-defect-review) and [master plan](../MASTER-VALIDATION.md) govern collection and test mapping.

## Work queue

| Order | Component | Status |
|---|---|---|
| 1 | rsync | Ten-topic review consolidated, [coverage index](RSYNC-COVERAGE.md); broader history review ongoing |
| 2 | KIO | Current batches consolidated, [KDE coverage](KDE-COVERAGE.md); broader review pending |
| 3 | GIO / GLib / GVfs | [GIO coverage index](GIO-COVERAGE.md) and [GVfs coverage index](GVFS-COVERAGE.md) consolidated; broader history pending |
| 4 | Nautilus | First pass paused by user direction, [checkpoint 1](NAUTILUS.md) |
| 5 | Thunar | First pass paused by user direction, [checkpoint 1](THUNAR.md) |
| 6 | Nemo / Caja | First passes paused, [Nemo checkpoint 1](NEMO.md) and [Caja checkpoint 1](CAJA.md) |
| 7 | PCManFM / libfm | First pass paused, [checkpoint 1](LIBFM.md) |
| 8 | UDisks2 | First pass paused, [checkpoint 1](UDISKS2.md) |
| 9 | libarchive | First pass paused, [checkpoint 1](LIBARCHIVE.md) |
| 10 | Dolphin | Current batches consolidated, [KDE coverage](KDE-COVERAGE.md); broader review pending |
| 11 | PCManFM-Qt / libfm-qt | Both histories retrieved, review pending |
| 12 | COSMIC Files | History retrieved, review pending |
| 13 | Yazi | History retrieved, review pending |
| 14 | Solid | History retrieved, review pending |
| 15 | Ark | History retrieved, review pending |

The [source inventory](INVENTORY.md) records all 18 retrieved revisions, commit counts and scope. The seven additional repositories identified by the audit are available for review.

Keep source clones and generated search output under ignored `raw/`. Keep reviewed findings, scope, evidence links and checkpoint notes in tracked Markdown files. Update the component checkpoint at every completed review batch. Preserve existing scenario and fixture IDs, and label proposed cases pending until implemented and independently tested.

## Resume · session handoff, 22 December 2026

The [ten-item rsync review sequence](REVIEW-SEQUENCE.md) records the user-requested topic order. All ten initial topic reviews are checkpointed; see the [35-finding coverage index](RSYNC-COVERAGE.md). Current KIO/Dolphin batches are [consolidated](KDE-COVERAGE.md). The GLib/GIO checkpoints are [consolidated](GIO-COVERAGE.md). Deeper GVfs review covered 21 additional patches and 15 new findings, with all 21 IDs [consolidated](GVFS-COVERAGE.md). Remaining rsync, KDE, GIO and GVfs research stays open.

### Next session

1. Completed: [GIO-COVERAGE.md](GIO-COVERAGE.md) maps all 28 finding IDs from the six prior patch checkpoints, including the Windows-specific exclusion, existing related fixtures and shared pending requirements.
2. Completed: master plan/indexes updated, [GVfs](GVFS.md) raw clone restored at its recorded HEAD, all nine named handoff candidates and twelve additional patches inspected, with 21 total finding IDs consolidated in [GVFS-COVERAGE.md](GVFS-COVERAGE.md).
3. Resume the [Nautilus checkpoint](NAUTILUS.md) next at recorded revision `46ddf262b21c963629d6f38396cac26a512cd4bd`, then Thunar and remaining components in the work queue. The home PC lacks the other ignored raw clones; retrieve each pinned public history when needed. Six additional repositories still need their first review pass. Broader histories, linked issues, follow-up fixes, release notes and advisories remain open for all components as applicable.

The [independent audit](AUDIT.md) records the earlier collection and corrections. The [source inventory](INVENTORY.md) provides the exact retrieved revisions for all 18 repositories (144,483 reachable commits). Raw partial clones are ignored, so another PC may need to retrieve missing source objects at the recorded revisions. Keep the documented checkpoint and finding IDs stable.

GIO and current GVfs batches are consolidated. The home PC has the retrieved GVfs raw history; other raw histories were excluded from Git synchronization. The home tree workload passed before this review, as recorded in [TEST-LEDGER.md](../TEST-LEDGER.md). No new local regression execution or backend implementation was performed during these deeper reviews. G0/G1 qualification remains open, including AR01–16 and applicable upstream regression variants. Current evidence does not unlock G2.
