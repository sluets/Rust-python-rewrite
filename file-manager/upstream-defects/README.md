# Upstream defect review progress

Started 22 December 2026. Review one component at a time, starting with rsync because copy-v1 delegates transfers to the pinned 3.5.2-g41bbd895 runtime. The [review method](../UPSTREAM-RESEARCH.md#historical-defect-review) and [master plan](../MASTER-VALIDATION.md) govern collection and test mapping.

## Work queue

| Order | Component | Status |
|---|---|---|
| 1 | rsync | Ten-topic review consolidated, [coverage index](RSYNC-COVERAGE.md); broader history review ongoing |
| 2 | KIO | Current batches consolidated, [KDE coverage](KDE-COVERAGE.md); broader review pending |
| 3 | GIO / GLib / GVfs | [GIO coverage index](GIO-COVERAGE.md) and [GVfs coverage index](GVFS-COVERAGE.md) consolidated; broader history pending |
| 4 | Nautilus | 21 findings across 27 inspected patches; [checkpoint 3](NAUTILUS.md); broader review pending |
| 5 | Thunar | 13 findings across 16 distinct inspected patches; [checkpoint 2](THUNAR.md); broader review pending |
| 6 | Nemo / Caja | [Nemo checkpoint 2](NEMO.md), 12 findings; [Caja checkpoint 2](CAJA.md), 10 findings |
| 7 | PCManFM / libfm | 12 findings across 14 selected patches; [checkpoint 2](LIBFM.md) |
| 8 | UDisks2 | 10 findings across 15 selected patches; [checkpoint 2](UDISKS2.md) |
| 9 | libarchive | 9 findings across 12 selected patches; [checkpoint 2](LIBARCHIVE.md) |
| 10 | Dolphin | Current batches consolidated, [KDE coverage](KDE-COVERAGE.md); broader review pending |
| 11 | PCManFM-Qt / libfm-qt | [PCManFM-Qt](PCMANFM-QT.md), 5 findings; [libfm-qt](LIBFM-QT.md), 8 findings; initial passes complete |
| 12 | COSMIC Files | [COSMIC-FILES.md](COSMIC-FILES.md), 10 findings across 13 selected patches |
| 13 | Yazi | [YAZI.md](YAZI.md), 8 findings across 8 selected patches |
| 14 | Solid | [SOLID.md](SOLID.md), 5 findings across 6 selected patches |
| 15 | Ark | [ARK.md](ARK.md), 5 findings across 6 selected patches |

The [source inventory](INVENTORY.md) records all 18 retrieved revisions, commit counts and scope. The seven additional repositories identified by the audit are available for review.

Keep source clones and generated search output under ignored `raw/`. Keep reviewed findings, scope, evidence links and checkpoint notes in tracked Markdown files. Update the component checkpoint at every completed review batch. Preserve existing scenario and fixture IDs, and label proposed cases pending until implemented and independently tested.

## Resume · session handoff, 22 December 2026

The [ten-item rsync review sequence](REVIEW-SEQUENCE.md) records the user-requested topic order. All ten initial topic reviews are checkpointed; see the [35-finding coverage index](RSYNC-COVERAGE.md). Current KIO/Dolphin batches are [consolidated](KDE-COVERAGE.md). The GLib/GIO checkpoints are [consolidated](GIO-COVERAGE.md). Deeper GVfs review covered 24 additional patches and 18 new findings, with all 24 IDs [consolidated](GVFS-COVERAGE.md). Remaining rsync, KDE, GIO and GVfs research stays open.

### Next session

1. Completed: [GIO-COVERAGE.md](GIO-COVERAGE.md) maps all 28 finding IDs from the six prior patch checkpoints, including the Windows-specific exclusion, existing related fixtures and shared pending requirements.
2. Completed: master plan/indexes updated, [GVfs](GVFS.md) raw clone restored at its recorded HEAD, all nine named handoff candidates and fifteen additional patches inspected, with 24 total finding IDs consolidated in [GVFS-COVERAGE.md](GVFS-COVERAGE.md).
3. Completed the named [Nautilus](NAUTILUS.md) handoff/audit candidates and additional application fixes. Completed the [Thunar](THUNAR.md) handoff candidates and related follow-ups. Completed deeper [Nemo](NEMO.md) and [Caja](CAJA.md) batches; completed [libfm](LIBFM.md) handoff candidates; completed [UDisks2](UDISKS2.md) deeper mount lifecycle batch; completed [libarchive](LIBARCHIVE.md) audit follow-ups; completed [PCManFM-Qt](PCMANFM-QT.md) initial review; completed [libfm-qt](LIBFM-QT.md) initial pass; completed [COSMIC Files](COSMIC-FILES.md) initial pass; completed [Yazi](YAZI.md) initial pass; completed [Solid](SOLID.md) initial pass; completed [Ark](ARK.md) initial pass; completed [cross-component finding index](FINDING-INDEX.md); completed COSMIC Files and Yazi follow-up batches and initial [Rust application G0/G1 reconciliation](FINDING-INDEX.md#rust-application-findings-relevant-to-copy-v1); resume broader fixture mapping and operation-specific research next. All 18 pinned histories are available and have initial selected-patch checkpoints. The [finding index](FINDING-INDEX.md) catalogs 253 unique finding IDs. Broader histories, linked issues, follow-up fixes, release notes and advisories remain open for all components as applicable.

The [independent audit](AUDIT.md) records the earlier collection and corrections. The [source inventory](INVENTORY.md) provides the exact retrieved revisions for all 18 repositories (144,483 reachable commits). Raw partial clones are ignored, so another PC may need to retrieve missing source objects at the recorded revisions. Keep the documented checkpoint and finding IDs stable.

GIO and current GVfs batches are consolidated. The home PC has all 18 retrieved raw histories; they are ignored by Git. The home tree workload passed before this review, as recorded in [TEST-LEDGER.md](../TEST-LEDGER.md). No new local regression execution or backend implementation was performed during these deeper reviews. G0/G1 qualification remains open, including AR01–16 and applicable upstream regression variants. Current evidence does not unlock G2.
