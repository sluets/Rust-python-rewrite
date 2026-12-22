# Solid defect review

## Checkpoint 1 · 22 December 2026

- Public repository: https://github.com/KDE/solid
- Pinned HEAD `6e73fcfa9e51faa9b7dbf527b8d0ab16fc83a189`, 1,356 reachable commits. Selected public patches inspected; no upstream software execution.

### UP-SOL001 — Root mount versus bind mount

Source: [13de1d863c7dd52d20ebcfad8c88943685b9e870](https://github.com/KDE/solid/commit/13de1d863c7dd52d20ebcfad8c88943685b9e870). StorageAccess selects the actual root mount when the mountpoint list includes it.

G9. Test multiple mount paths per device, root and bind mounts, distinct identity and refusal of inappropriate device actions. Pending.

### UP-SOL002 — Device cache removal precedes notification

Source: [fd7e3de51879ab7a91a36cc6d272dfd5ebef0f67](https://github.com/KDE/solid/commit/fd7e3de51879ab7a91a36cc6d272dfd5ebef0f67), [bf42547c87652822120b26eda5c9deaf0cacd83e](https://github.com/KDE/solid/commit/bf42547c87652822120b26eda5c9deaf0cacd83e). KDE Connect and udev backends remove cached device identity before notifying observers, which may immediately query device state.

G9/G10. Test removal, service-owner change, immediate reread, same-path recreation and stale replies. Pending.

### UP-SOL003 — Network-mount accessibility and latency

Source: [5d368887928f4f2d7d97edfaf82ab7a798edb727](https://github.com/KDE/solid/commit/5d368887928f4f2d7d97edfaf82ab7a798edb727). Fstab storage access adds readability checks for certain network mounts, explicitly noting blocking metadata requests and disconnected FUSE providers.

G9/G10. Keep discovery and UI responsive under slow, denied and disconnected provider responses; avoid equating configured mount with usable storage. Pending.

### UP-SOL004 — Check completion and mutually exclusive actions

Source: [2313e2d26c0fdf3899110897d85918d558136fa2](https://github.com/KDE/solid/commit/2313e2d26c0fdf3899110897d85918d558136fa2). Filesystem check becomes asynchronous and mutually excluded with mount, unmount and repair operation state.

G9. Simulate delayed, failed and false result, conflicting device actions and generation changes. No live filesystem check or repair in this research. Pending.

### UP-SOL005 — Media capacity change does not determine device lifecycle

Source: [99510948944ecda04f9cec6b3bd94b140d191a1c](https://github.com/KDE/solid/commit/99510948944ecda04f9cec6b3bd94b140d191a1c). Optical media size changes no longer independently add/remove cached device objects.

G9. Test property-only events, zero-size media, asynchronous disappearance and rediscovery; use authoritative event identity. Pending.

## Resume

5 findings across 6 selected patches. Broader history and linked issue review remain open. Continue Ark.
