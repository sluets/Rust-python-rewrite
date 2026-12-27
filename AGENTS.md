# Working on this repository

## Rules for this PC

- Never install anything.
- Delete only inside the repository directory. Never delete anything outside it.
- Write only inside the current repository directory. Treat every other path as read-only, including `/tmp` and user-wide configuration and caches. This applies to commands, tools, and their side effects, including temporary files and build output. Check where a tool writes before running it.
- Keep work visible to the user. Leave any terminal windows opened for the task visible. Show the commands and their output in the session when a visible terminal is unavailable, and share progress during long runs. Surface errors as they happen.
- For live testing of a changed build, stop affected resident Rust shell processes before rebuilding and restart them after verification. Use the repository startup/restart helpers for the bar and notification daemon, and gracefully Quit the resident music player before reopening it so the new binary loads and playback state is saved.

## Development guidelines

Read shell_refinement_and_hardening.md, README.md, DEPENDENCIES.md and the relevant guides under docs/ before implementation. For historical architecture, scope and native boundary contracts, consult Hyprland-Shell-Plan.md, ARCHITECTURE.md and REV_0.1.md at Git revision e4b27a8. Active docs supersede historical GTK proposals. Do not use GTK, Qt, Quickshell or Vulkan. No real desktop services in Rev 0.1. For functional integrations, subscribe to compositor and service events before initial discovery. Cache state and refresh on relevant events. Do not periodically poll services. Time-based utilities may use deadlines, and failed connections may be retried. Implement the GUI itself, not a mock screenshot. Use safe Rust except isolated audited platform/graphics boundaries. Keep Cargo.lock and a pinned toolchain; never silently upgrade dependencies. Preserve the Python baseline and production startup; use isolated test surfaces and local configuration. No installation required. Update FEATURES.md and CHANGELOG.md with evidence; separate compile checks, simulated tests and live desktop observations. Do not claim unperformed tests. Exclude secrets, browser profiles, databases, caches, build output and raw logs. Use descriptive names and comments. Historical documents are reference only.

## Rev 0.1 continuity

For Rev 0.1 work read REV_0.1_CHECKLIST.md first. The approved copy is available through `git show e4b27a8:REV_0.1_CHECKLIST.md`. Use the latest updated checklist, the active project documents and the current Rust source. Historical snapshots and older bundled plans provide context. Preserve dev4c as the visual baseline. Keep simulated desktop data and the permanent demo path.

For every Rev 0.1 build, fix or new test report, update the same REV_0.1_CHECKLIST.md. Update the date, build, affected items, hardware matrix when applicable, evidence, next step and revision log. Reopen regressions. Keep proposed work separate from agreed scope. Update FEATURES.md and CHANGELOG.md alongside it and synchronize affected documents. Include the current checklist in the source archive and return an identical standalone Markdown file for project upload. Carry this instruction into each Rust archive's AGENTS.md. At Rev 0.1 approval preserve the final checklist and record sign-off.

## File manager integration and release readiness

Follow `file-manager/MASTER-VALIDATION.md#integration-and-release-readiness`. The user delegates technical readiness decisions to Codex. Independently review the evidence and record a positive decision before enabling a real GUI operation or promoting a release. If the required gate evidence is incomplete or invalidated, keep the operation disabled and identify the outstanding work even when the user requests early integration. Parallel native GUI development with simulated events and isolated fixtures is authorized after the research phase. The user's release approval remains required in addition to technical readiness. Carry this rule into future source archives and sessions.

## Mandatory file-manager preview security

Treat every selected file and every preview input as hostile. The preview pane, thumbnails, icon/metadata extraction, file-picker previews and background preview generation must never execute file content, activate document features, launch associated applications, follow links, fetch resources or authorize filesystem mutations. Display recognized text (including HTML, markup and scripts) only as bounded, inert plain text. Use a default-deny format allowlist; unrecognized, ambiguous, unsupported or unqualified content receives a generic metadata-only placeholder. Any approved image or PDF decoding must satisfy the [mandatory preview security contract](file-manager/DESIGN.md#mandatory-preview-security) and [G10 preview security qualification](file-manager/MASTER-VALIDATION.md#preview-security-qualification-g10), including enforced least-privilege process isolation. If classification, isolation or validation fails, refuse the preview. No automatic fallback to an external thumbnailer, application, browser or less restricted decoder, and no user-setting bypass. Explicit Open/Open With actions are separate from preview generation. Safety takes priority over format coverage, convenience and speed. Carry this rule into future source archives and sessions.

## File-manager testing continuity

For all file-manager backend and GUI validation, follow `file-manager/BACKEND-VALIDATION.md` and maintain `file-manager/TEST-LEDGER.md` at run start, completion, read-back, failure investigation and corrective rerun. Record exact run IDs, observed coverage, reproducible cases, evidence locations and outstanding gates; preserve failed and interrupted results. Keep raw logs and synthetic data in ignored run-owned locations, and update FEATURES.md and CHANGELOG.md with reported results and changed scope. The user prioritizes robust bulk transfers and evidence before production use.
For physical-drive endurance testing, capture time-stamped SMART and filesystem/kernel health evidence before and after runs, after remount, and after unexpected failures. Compare counter changes against the operation journals and record outcomes in TEST-LEDGER.md.
