# Upstream Git inventory · 22 December 2026

All seven remaining repositories identified in the independent audit have been retrieved. The corpus contains 18 repositories and 144,483 commits reachable from their recorded HEADs, including 23,969 from the seven new repositories. Counts include overlapping ancestry and unrelated changes. All clones are non-shallow, use `blob:none` partial-clone filtering and have no source checkout. Git can enumerate histories locally and retrieve missing file blobs when patches are inspected. The entire research corpus occupied approximately 151 MiB at this checkpoint. No upstream software was installed or built.

| Repository / origin | Retrieved HEAD | Commit date | Reachable commits | Review status |
|---|---|---|---:|---|
| [ark](https://github.com/KDE/ark) | `619fbbc7f065fa6e8332e9581ec3a9508f582a9c` | 2026-12-22 | 5,891 | 5 findings; initial checkpoint |
| [caja](https://github.com/mate-desktop/caja) | `205c9c78e8b5451c58e644399748b1ef06f343e6` | 2026-12-07 | 1,843 | 10 findings; two patch checkpoints |
| [cosmic-files](https://github.com/pop-os/cosmic-files) | `77c026b39c1a4107efcb4465663e03b21a6f136d` | 2026-12-22 | 1,967 | 10 findings; two patch checkpoints |
| [dolphin](https://github.com/KDE/dolphin) | `aa113fa925c630bf8d0bafc0071a2ce79c60c6b2` | 2026-12-22 | 9,705 | 18 findings; KDE index consolidated |
| [glib](https://github.com/GNOME/glib) | `e712095f35f4f4d6398eece956869268b8c7c17c` | 2026-12-21 | 33,905 | 28 findings; six patch checkpoints and coverage index consolidated |
| [gvfs](https://github.com/GNOME/gvfs) | `7d620adb12409c0d5bda9557b5b3f51985206c17` | 2026-12-22 | 6,834 | 24 findings; six patch checkpoints and coverage index consolidated |
| [kio](https://github.com/KDE/kio) | `bdb0fa58f369974484d6e92c257fcc6423c963e9` | 2026-12-22 | 9,159 | 20 findings; KDE index consolidated |
| [libarchive](https://github.com/libarchive/libarchive) | `2d3a853910193791ca11e71784542603e17f4924` | 2026-12-19 | 9,014 | 9 findings; two patch checkpoints |
| [libfm](https://github.com/lxde/libfm) | `417cebe64330d5eea0d0e0a6461c26c96573320a` | 2026-12-21 | 3,273 | 12 findings; two patch checkpoints |
| [libfm-qt](https://github.com/lxqt/libfm-qt) | `fbb4d8ee4b4de827b23c0d16948c86fa76da4cb3` | 2026-12-19 | 1,667 | 8 findings; initial checkpoint |
| [nautilus](https://github.com/GNOME/nautilus) | `46ddf262b21c963629d6f38396cac26a512cd4bd` | 2026-12-21 | 27,804 | 21 findings; three patch checkpoints |
| [nemo](https://github.com/linuxmint/nemo) | `4aea5878ddc2ce4ce0e086980f080b14ed6f1111` | 2026-12-14 | 2,700 | 12 findings; two patch checkpoints and audit follow-up |
| [pcmanfm-qt](https://github.com/lxqt/pcmanfm-qt) | `607e8db0f5656d82487795952cd87a2ffc1fb9ef` | 2026-12-22 | 1,786 | 5 findings; initial checkpoint |
| [rsync](https://github.com/RsyncProject/rsync) | `aeec62c85e8246abf515db3af94ffa91237b245b` | 2026-12-21 | 8,157 | 35 findings; ten-topic index consolidated |
| [solid](https://github.com/KDE/solid) | `6e73fcfa9e51faa9b7dbf527b8d0ab16fc83a189` | 2026-12-16 | 1,356 | 5 findings; initial checkpoint |
| [thunar](https://github.com/xfce-mirror/thunar) | `253cf5f219427c6edda4b85dfcb8d62c27e666ff` | 2026-12-22 | 13,388 | 13 findings; two patch checkpoints |
| [udisks](https://github.com/storaged-project/udisks) | `3189c93c5c3f04333ba3b096d8e4ca0d79270c1e` | 2026-12-15 | 4,437 | 10 findings; two patch checkpoints |
| [yazi](https://github.com/sxyazi/yazi) | `cc02615c7cfba9371273e16b911bfa0776f55a16` | 2026-12-20 | 1,597 | 8 findings; two patch checkpoints |

## New review scope

| Repository | Priority mechanisms |
|---|---|
| dolphin | Application actions, selections, jobs and clipboard |
| pcmanfm-qt | Selection, clipboard, device state and job integration |
| libfm-qt | File operation library, conflicts, cancellation and errors |
| cosmic-files | Rust task ownership, recursive operations, archives and devices |
| yazi | Rust filesystem and task scheduling, cancellation and previews |
| solid | Device identity, mount/unmount events and lifecycle |
| ark | Archive extraction, containment, errors and cancellation |

## Review procedure

Use the recorded HEAD rather than a moving branch when continuing a historical pass. Keep raw clones under ignored `raw/`. Track candidate queries, reviewed patches, linked issues, applicability, gate, severity, disposition and proposed fixture requirements in component checkpoint documents. Start with the current rsync copy-v1 qualification priorities, then examine any applicable data-loss, containment and false-success mechanisms in the remaining repositories. Issue records, advisories and releases require separate collection. The corpus inventory does not establish reviewed-defect or local regression counts.

Home-PC continuation, 22 December 2026: tracked inventory and checkpoint files were synchronized from work, while ignored raw clones were absent. Re-retrieved GVfs into `raw/gvfs` without a checkout and independently confirmed its recorded commit and 6,834 reachable commits. Other raw clones will be retrieved as each component is resumed. No upstream build or installation.

All remaining 17 histories restored on the home PC in the next research session (22 December 2026). Independently matched all 18 recorded HEADs and reachable-history counts, totaling 144,483; no checkout, installation or upstream build.
