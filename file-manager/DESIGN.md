# Shell Lab file manager and file picker — design and scope

**22 December 2026 · Copy-v1 qualification remains open.** See the [master validation plan](MASTER-VALIDATION.md) for the independent review, regression requirements and scenario index. The earlier 48-case result covers only the registered suite and has outstanding fault evidence gaps.

**Design discussion, 21 December 2026.** The user approved the three-pane direction and subsequently chose backend-first development with extensive integrity and stress testing before live GUI operation integration. Implementation and visual sign-off remain ahead.

See [filesystem and system risk assessment](RISK-ASSESSMENT.md) for the proposed safeguards and validation sequence.

See [upstream research](UPSTREAM-RESEARCH.md) for established file-manager source repositories, initial findings and the review sequence before real filesystem operations are implemented.

See [maintenance and dependency qualification](MAINTENANCE.md) for ongoing upstream review, controlled updates, release compatibility and rollback.

See [backend validation and endurance plan](BACKEND-VALIDATION.md) for the headless test architecture, integrity checks, logging and proposed home-PC drive tests. Isolated frontend development may overlap backend validation after research; live integration follows technical readiness review.

See [backend operation contract](BACKEND-CONTRACT.md) for proposed metadata/conflict policies, expected states, durable recovery journal and deterministic fault points. Agree the contract and validate the verifier before implementing copy; move and other mutation features follow their own gates.

## Independent application

The file manager will be a standalone native Rust application, kept in this repository so its design and future source can travel through Git with Shell Lab. It will run in its own process, including after the bar, notification daemon and other resident shell services are consolidated into a single process. It can reuse the existing Rust GUI, renderer, TOML theme definitions and other source components without sharing the resident shell's runtime or memory lifetime.

The file manager and its Open/Save file picker mode will use a common filesystem and UI engine. Desktop portal integration can come after the standalone application is ready. Decide later whether automatic mounting should also operate while no file-manager window is open. Any always-running device worker belonging to the file manager will remain independent of the consolidated shell.

## Proposed layout

Start with a roughly 1100 × 700 logical-pixel window, using the existing Shell Lab theme and native Wayland/EGL/GLES rendering. Follow the user's Yazi-like three-pane direction within a regular graphical window.

```text
┌─────────────────────────────────────────────────────────────────────┐
│  ←  →  ↑    Home / Documents / Projects       Search    View   ⋮    │
├────────────────┬─────────────────────────────────┬──────────────────┤
│ Places         │ Name                Size   Date │                  │
│                │                                 │                  │
│ Home           │ Designs                         │                  │
│ Desktop        │ Reference                       │                  │
│ Documents      │ Project Archive                │     Preview      │
│ Downloads      │ Project Notes.pdf              │                  │
│ Pictures       │ Parts.csv                      │                  │
│ Music          │ Archive.zip                    │                  │
│ Work           │                                 │                  │
│ Trash          │                                 │                  │
│                │                                 │                  │
│ Devices        │                                 │                  │
│ Internal SSD   │                                 │                  │
│ USB Drive    ⏏ │                                 │                  │
├────────────────┴─────────────────────────────────┴──────────────────┤
│ 6 items · 1 selected                                  120 GB free   │
└─────────────────────────────────────────────────────────────────────┘
```

The sample paths and entries are illustrative. Use simulated data during layout design.

- **Left — shortcuts and devices.** Home, Desktop, Documents, Downloads, Pictures, Music, Work, Trash, and custom bookmarks. Show connected storage volumes with mounted state and eject or unmount controls.
- **Middle — files and folders.** Compact Yazi-style list as the default, with sortable name, size and modification date columns. Support keyboard and mouse navigation and selection. Consider an optional grid view after the list is accepted.
- **Right — preview pane.** Reserve space in the initial layout. Implement file preview generation later.
- **Top — navigation.** Back, forward, parent directory, editable path or breadcrumbs, search, view and menu controls.
- **Bottom — status.** Item and selection counts, available storage space and operation progress where useful.

Panes should be independently resizable. Final window dimensions, spacing, typography, icon sizes and behavior will be refined in the native GUI before real file operations are connected.

## Mandatory preview security

**Agreed 23 December 2026. Security is a release-blocking requirement.** A preview is a passive, read-only representation of untrusted data. Selecting, hovering over, scrolling past, searching for or navigating to a file must never cause its contents to execute, even when the file is deliberately crafted to attack a decoder. Apply this contract to the preview pane, thumbnails, cached or embedded previews, content-derived icons and metadata, and every file-picker and background preview path.

- **Default deny.** Maintain a closed allowlist of individually reviewed and qualified format/decoder combinations. Use bounded content identification and validate the actual format; filename extensions, MIME labels, executable bits and other file-supplied claims alone never authorize decoding. Reject unknown, ambiguous, mismatched, malformed, unsupported or unqualified content. Use a generic icon and safe filesystem metadata with a clear unavailable status. Do not try alternate decoders, embedded previews or external handlers after refusal. Executable binaries, archives, office documents and other complex containers are metadata-only unless a specific passive format has separately passed this contract. Executable content is never executed even when its format is recognized.
- **Literal text only.** Recognized text, including HTML, XML, SVG source, Markdown, scripts, configuration files and source code, may be shown only as bounded plain text using the native text renderer. Never evaluate markup, execute scripts, interpret terminal escape sequences, render web pages, expand includes or activate hyperlinks. Escape or visibly represent unsafe control and bidirectional formatting characters in content, filenames and metadata. No automatic link navigation or external fonts/resources from the file. Ambiguous or binary content is refused.
- **Passive image and PDF decoding.** Only allow explicitly qualified static raster image formats and passive PDF page rendering. Disable or refuse active features (including PDF JavaScript, actions, forms, XFA, embedded media/files, launch or URI actions and external resources). No interactive PDF viewer, browser engine, plugin, shell, interpreter, document converter, user-selected command or desktop thumbnailer. Never dispatch based on a file's association, declared handler or instructions. A format whose active features cannot be reliably excluded stays disabled. PDF content and images may only reach the GUI as bounded, validated pixels and inert metadata.
- **Contain all untrusted parsing.** Run content identification and format-specific decoding in a dedicated, reviewed, least-privilege process isolated from the GUI, operation engine and resident shell. A fixed application-owned worker is the only permitted processing path for untrusted bytes. Establish and verify OS-enforced isolation before giving the worker input: no privilege elevation, network, desktop/session sockets, service buses, credentials, arbitrary filesystem reads or writes, devices, process creation, program execution or executable memory mappings under the decoder's control. Pass only a bounded read-only input or immutable snapshot and a narrowly defined result channel. No inherited unrelated descriptors or secrets, and no access to file-operation dispatch. Treat all worker output as untrusted; validate sizes, lengths, dimensions, strides, encoding and request identity before allocating or rendering. Failure to establish or maintain isolation disables the preview. A normal-user process or a background thread alone does not satisfy this requirement.
- **Bind inputs and enforce limits.** Use verified regular-file identities and read-only access, with no symlink following, special devices, FIFOs, sockets or automatic mounting for preview. Prevent path substitution and discard results when the selected identity, content revision or mount changes. Never read a path named inside a file. Apply strict input, output, pixel, page, decompression, memory, CPU, wall-time, concurrency and queue limits before expensive work and allocation. Cancel stale work, terminate hung workers, and reject partial or invalid results. Keep preview data ephemeral; no persistent content-derived cache or external thumbnail service. Previewing must not modify the source or other user files.
- **No execution or fallback.** Explicit Open and Open With remain separate, deliberate actions via the ordinary file-manager action path. Preview requests and results have no authority to invoke them, including through double-click handlers, keyboard shortcuts, worker messages, errors or configuration. No preference, debug mode or retry can weaken these restrictions. When safety cannot be established, show the unavailable placeholder.

Approve each format and its exact decoder/version and isolation profile independently under [G10 preview security qualification](MASTER-VALIDATION.md#preview-security-qualification-g10). Review dependency vulnerabilities and reopen qualification on changes affecting the boundary. Safety takes priority over preview availability and performance. The preview capability remains disabled until the required evidence and technical readiness decision are recorded. Simulated previews remain available using inert fixtures.

## Reusable system libraries

The laptop was checked on 21 December 2026. GLib/GIO, UDisks2, libarchive, libzip, shared-mime-info, Poppler, wl-clipboard, 7zip, polkit and xdg-utils are already installed. The Rust project already dynamically loads GIO and has native Wayland, text, widget, image and configuration foundations. No installation is required for the proposed initial design work.

| Feature | Library or interface |
|---|---|
| File metadata and navigation | GIO / Rust standard library |
| Directory change monitoring | Linux inotify |
| USB mounting, unmounting and ejecting | UDisks2 |
| File associations and Open With | GIO AppInfo |
| Copy and cross-filesystem transfer | Unmodified rsync, with checked completion and application-managed staging where needed |
| Same-filesystem rename and move | Native filesystem rename |
| Trash | GIO File |
| ZIP, TAR, 7z and other archives | libarchive |
| Clipboard and drag-and-drop | Native Wayland |
| PDF and image previews | Candidate decoders only (Poppler and existing image libraries). Subject to the mandatory preview security contract and per-format isolation qualification |

GIO is already used for the application launcher, MPRIS and notifications. Its file and application APIs provide the foundation for browsing and desktop integration behind our native Rust GUI. Following the backend failure-injection research, unmodified rsync is the preferred transfer engine. It was evaluated using a repository-local binary and existing system libraries without installation. The application owns conflict handling, cancellation, operation results, safe publication and recovery. [Backend selection](UPSTREAM-RESEARCH.md#backend-selection--21-december-2026) · [GIO File documentation](https://docs.gtk.org/gio/iface.File.html) · [GIO AppInfo documentation](https://docs.gtk.org/gio/iface.AppInfo.html)

Reuse the existing theme, row and column layout, pointer and keyboard focus, search, scrollable list, image worker, text shaping, context-menu and typed-action foundations. Keep filesystem and service work off the GUI thread. Subscribe to events before initial discovery, cache state and refresh on relevant events.

## USB and external drives

Use the installed UDisks2 service to discover connected storage, subscribe to device and filesystem state changes, mount eligible removable drives when they appear, and update the Devices section immediately. Provide unmount and safe-eject controls and handle busy or disconnected drives. UDisks2 provides the mount path and uses the existing desktop authorization mechanism. [UDisks2 filesystem documentation](https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Filesystem.html)

Use event-driven monitoring throughout. The standalone application's process ownership is independent of the shell consolidation plan.

## Right-click menu

Adapt the menu to the selected item or empty directory space. The proposed actions are:

- Open
- Open with…
- Set default application
- Cut, copy and paste
- Copy path
- Rename
- New folder
- Move to Trash
- Delete permanently
- Properties
- Extract here
- Extract to folder
- Extract and delete

Use GIO application associations and Trash, with the selected transfer engine for copying and the application coordinator for moves and conflicts. Clipboard support should cooperate with other Wayland applications, including the ability to share file selections and text. Existing shell input fields can benefit from shared source implementations of clipboard support. [Wayland data-device protocol](https://wayland.freedesktop.org/docs/book/Protocol.html)

Use libarchive for archive operations and its extraction protections. Extract and delete must remove the source archive only after successful extraction. Preserve it on cancellation, failure or unresolved conflicts. [Libarchive documentation](https://www.libarchive.org/) · [Archive extraction API](https://github.com/libarchive/libarchive/blob/master/libarchive/archive.h)

## Incremental folder copying and synchronization

The user wants to copy an entire music collection onto an external drive again after downloading new albums, with existing identical files left in place. Offer a recursive folder merge that compares corresponding relative paths and copies only the items required by the selected policy. Show planned missing, identical, changed, conflicting and destination-only items before committing an update where practical.

| Mode | Intended behavior |
|---|---|
| Copy missing files | Create absent files and folders. Preserve every existing destination item, and report differing or unverified files as skipped or conflicting |
| Update folder | Copy missing files, recognize verified identical files, and apply the chosen conflict policy to changed files. Replacement requires the qualified replacement protocol |
| Mirror folder (later proposal) | Plan an exact destination tree including source-absent destination items. Require explicit approval of the deletion inventory and a separate qualified deletion/recovery protocol |

Offer quick comparison based on supported metadata as a candidate filter and verified comparison using independent content and required metadata checks. Use verified comparison by default for integrity-sensitive updates. A quick metadata match may justify an explicitly selected skip, with its comparison basis reported. Only independently verified matches count as identical. Preserve destination-only files in both ordinary copy modes. Keep the existing copy/paste interaction and allow these policies to be selected when merging folders.

See [incremental copy contract](BACKEND-CONTRACT.md#incremental-copy-and-folder-merge) and [incremental regression cases](MASTER-VALIDATION.md#incremental-folder-copy-regressions) for qualification requirements.

## Development scope

| Stage | Work |
|---|---|
| 1 | Review [single-file copy milestone](COPY-MILESTONE.md) and its data fixtures; qualify independent verifier against deliberately corrupted fixtures; standalone runner, journal and structured logs |
| 2 | One regular-file copy to an absent name, with deterministic interruption, synchronization, concurrency and recovery tests; then expand copy capabilities one at a time before same- and cross-filesystem moves |
| 3 | Dedicated home-drive endurance and backend review; later separate Trash, archive and device failure gates |
| 4 | Three-pane native GUI, shortcuts, simulated browsing, sorting, selection and directory watching; qualified read-only integration |
| 5 | Live device controls, right-click menus, clipboard, tested file operations and application associations, followed by frontend integration checks |
| 6 | Passive previews, individually qualified under the mandatory preview security contract |
| 7 | System-wide Open/Save portal integration |

The earlier estimate of 10–15 development iterations preceded the decision to conduct extended backend validation. Reassess scope and effort after establishing the headless engine and measuring test results.

Start with the actual backend using repository-local synthetic files. Exercise the same code intended for the eventual GUI. Extend testing to the designated home-PC drive after identification and authorization, independently of the running resident shell. After the research phase, build the isolated native frontend alongside overnight headless testing. Real operation integration waits for Codex to record technical readiness under the [integration and release rule](MASTER-VALIDATION.md#integration-and-release-readiness). The proposed visual layout remains the agreed direction.

## Deferred public command-line interface

**Agreed 22 December 2026.** After completing the original file manager plan and qualifying the intended backend and GUI, consider exposing the same operation engine through a supported public CLI for scripts, automation and agents managing large local projects. This is deferred product work. The existing headless runner remains the current test interface, and the public CLI does not add a prerequisite to the original release.

Potential commands cover verified copy, incremental folder copy, move, explicitly authorized replacement, Trash/restore, operation status and recovery. Provide a dry-run plan, explicit conflict choices, stable operation IDs, versioned machine-readable results, per-item outcomes, cancellation and recovery queries. Ordinary Linux utilities and Git remain appropriate for routine development tasks.

Reuse the same typed requests, journal, verification pipeline and capability checks as the native GUI. Public commands must pass the same [technical readiness rule](MASTER-VALIDATION.md#integration-and-release-readiness), plus CLI-specific tests for malformed requests, arbitrary filename bytes, interrupted clients, retries, concurrent invocation, explicit conflict authorization, exit status and machine-readable output. Keep fault injection confined to the test interface. Public API syntax, packaging and integration with agent tooling remain undecided. No new network service is implied.

Reference tools for the later design review include [rsync](https://download.samba.org/pub/rsync/rsync.1), [rclone](https://rclone.org/commands/) and its [job API](https://rclone.org/rc/), and [restic](https://github.com/restic/restic). Review their interface and failure semantics when this work enters scope.

## System file picker integration

Later, the same UI can present Open File, Save As and Select Folder modes with appropriate single or multiple selection, file filters, filename entry and native dialog actions. A separate FileChooser backend can handle requests from applications via XDG Desktop Portal, including cancellation and parent-window positioning. Applications that use the portal can select the new backend; applications with their own chooser dialogs need individual compatibility checks.

The laptop currently uses Hyprland's portal backend alongside the GTK fallback. Configure only the FileChooser interface for the new backend after isolated verification. Production portal configuration changes will be a separate cutover step. [Backend FileChooser specification](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.impl.portal.FileChooser.html) · [Portal backend selection](https://flatpak.github.io/xdg-desktop-portal/docs/portals.conf.html)
