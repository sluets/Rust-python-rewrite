# Desktop Utilities — Version 1.0 Release Plan

**Status:** Proposed release specification. The [current shell checklist](shell_refinement_and_hardening.md) tracks active work and the [release audit](docs/RELEASE_1.0_AUDIT.md) records the 26 December decisions.

**Date:** December 24, 2026  
**Source of truth:** https://github.com/sluets/Rust-python-rewrite

## 1. Purpose and permanent scope

The project is a collection of native Rust desktop utilities primarily for Hyprland, intended as a cohesive alternative to Waybar, Rofi and Dunst. It includes the complementary tools already built for the author's own workflow. Shared rendering and theming are central to its identity.

This is not a distribution, desktop environment, Hyprland configuration manager, general widget framework or attempt at feature parity with existing alternatives. Public availability does not create an obligation to implement feature requests. Development remains directed by the author's needs, with stability, efficiency and visual consistency taking precedence over feature count.

The [file manager](https://github.com/sluets/file-manager) has an independent repository. Its first public revision after the split is `f44a3ba`. Standalone offline builds and local fixture checks passed. Physical-drive checks and release qualification remain open. The file manager is a separate product with independent safety requirements and release criteria. Existing file-operation audit and trash-handling plans remain applicable to that project.

### Non-negotiable boundaries

- Preserve the native Rust / Wayland / EGL / OpenGL ES / Cosmic Text approach; no GTK, Qt or Quickshell dependency.
- Preserve user ownership of Hyprland configuration. Never generate, rewrite or manage hyprland.lua or other compositor configuration. Document optional window rules and keybinds for manual installation.
- Do not expand the feature set merely to attract users.
- No telemetry, undisclosed network activity or silent self-updating.
- Git is the source of truth. Read existing design, launcher and hardening documents before implementing changes.

## 2. Implementation sequence

| Priority | Work | Completion evidence |
|---|---|---|
| P0 | Audit current repository and existing design documents | Inventory of modules, processes, dependencies, scripts and configuration ownership |
| P0 | Separate file manager | Independent repositories, build and release workflows; verified preservation of history and functionality |
| P0 | Proposed resident shell migration | In-scope shell utilities share a process with tested IPC and lifecycle. Music keeps its separate process. |
| P0 | Configuration and security hardening | Audit findings resolved or documented; regression tests |
| P1 | Finish existing launcher and theme editor work | Existing requirements verified; no unrelated scope expansion |
| P1 | Stress tests and performance baselines | Reproducible tests and recorded results |
| P1 | Installation, upgrade, rollback and removal | Clean-environment test results |
| P2 | Name, branding, website and public documentation | Reviewed public materials and actual screenshots |
| P2 | Release packaging | Versioned artifacts, checksums and tagged source |

Repository separation before migration is the proposed default. Inspect the actual dependency graph first and obtain approval before moving or deleting repositories. Preserve the working baseline and history. Do not combine unrelated refactors with the split. Shared theme formats may remain compatible without runtime coupling.

## 3. Single-process architecture

The proposed resident shell would own the application lifecycle, event dispatch, configuration, theme state, shared renderer, GPU resources and glyph caches. The bar (including per-monitor instances), launcher, notifications, wallpaper picker, power menu, calculator, timer/stopwatch/alarm, theme editor and existing auxiliary menus should operate as modules or surfaces within that process. The music player stays independent. Confirm the final module inventory against Git.

Hyprland keybinds may invoke a small command client using local IPC; short-lived clients and explicitly launched external applications are not violations of the single persistent process requirement. The file manager remains independent.

- [ ] Share GPU and text resources where compatible with Wayland/EGL surface and context requirements.
- [ ] Implement reliable startup, shutdown and duplicate-instance handling.
- [ ] Verify transient surfaces release resources and hidden surfaces do not render continuously.
- [ ] Validate IPC requests, restrict access appropriately and avoid shell interpolation.
- [ ] Support disabling individual modules for diagnosis.
- [ ] Handle unavailable services, recoverable module errors and GPU/context loss where feasible.
- [ ] Document fatal failure behavior and provide appropriate restart supervision without restart loops.
- [ ] Verify notification ownership, tray, MPRIS and multi-monitor behavior after migration.

A fatal failure can affect the entire suite; Rust memory safety alone does not eliminate this risk. Test failure paths explicitly.

## 4. Release qualification checklist

All items begin unchecked. Implementation is not verification. Record the commit, environment, test procedure, result and any relevant logs for each gate. No unresolved release-blocking defects may remain.

### Stability

- [ ] Complete a proposed minimum 90 days of daily use after single-process migration and feature freeze.
- [ ] Complete at least 30 consecutive days without an unresolved application crash; investigate every crash and restart.
- [ ] Test monitor disconnect/reconnect, DPMS, suspend/resume and compositor restart behavior.
- [ ] Stress repeated opening/closing of every utility and rapid configuration changes.
- [ ] Verify no unbounded memory, GPU resource, file descriptor or thread growth.
- [ ] Test malformed configuration and unavailable services without uncontrolled crashes or data loss.

### Performance

- [ ] Record idle and active CPU, RAM and GPU baselines using documented methods.
- [ ] Test AMD desktop and Intel laptop hardware, including single and multiple monitors.
- [ ] Verify hidden surfaces do not continuously render and unnecessary polling is eliminated.
- [ ] Compare with the separate-process baseline using equivalent workloads.
- [ ] Agree measurable regression limits after baseline collection; investigate regressions before release.

### Configuration and theming

- [x] Inventory configuration files, defaults and consumers in the [configuration audit](docs/CONFIGURATION_AUDIT.md).
- [ ] Resolve or document unsupported and ignored settings before publishing the supported options.
- [ ] Verify all in-scope utilities use the shared theme system.
- [ ] Verify live reload and validation before applying changes.
- [ ] Preserve the last working configuration on invalid edits; make configuration writes safe.
- [ ] Verify that no operation takes ownership of Hyprland configuration.

### Installation and removal

- [ ] Test on a clean Arch Linux environment and document supported compositor versions.
- [ ] Document all required and optional dependencies.
- [ ] Provide readable install and uninstall procedures.
- [ ] Verify upgrades preserve user configuration and rollback works.
- [ ] Verify installation and removal do not touch unrelated files or follow unsafe paths.

### Documentation and public release

- [ ] Publish architecture, configuration, troubleshooting and logging documentation.
- [ ] Document supported environments, known limitations and contribution policy.
- [ ] Choose a license and audit third-party licenses and attribution obligations.
- [ ] Choose a permanent project name and publish a static website.
- [ ] Provide actual screenshots, demonstrations and reproducible performance results.
- [ ] Publish versioned release artifacts and checksums; document build provenance.
- [ ] Tag the audited source v1.0.0 only after all release gates pass.

## 5. Security and AI-generated source review

The author reports that the implementation was generated by AI rather than personally handwritten. This is not itself evidence of a vulnerability, but neither successful builds nor daily use constitute a security review. Treat generated source as untrusted until inspected. Conduct a dedicated review separate from feature implementation, preferably with an independent reviewer or separate review pass; AI review is useful but not a guarantee of security.

### Source audit gates

- [ ] Inventory all filesystem reads/writes, subprocess execution, IPC endpoints, D-Bus interactions, network access and privilege requirements.
- [ ] Review command construction, quoting, input validation, untrusted desktop entries, URLs and paths. Avoid shell execution where direct argument passing suffices.
- [ ] Review symlink handling, path traversal, temporary files, permissions, races and configuration persistence.
- [ ] Review unsafe Rust, FFI, EGL/OpenGL/Wayland boundaries and resource lifetime assumptions.
- [ ] Review panic paths, unchecked assumptions, error propagation and resource exhaustion.
- [ ] Review dependency graph, build scripts, procedural macros and third-party licenses. Check known vulnerabilities with appropriate tooling (for example cargo audit and cargo deny, subject to current documentation).
- [ ] Run formatting, linting, tests and targeted negative/failure tests. Review warnings rather than suppressing them indiscriminately.
- [ ] Verify no embedded secrets, unexpected outbound connections, telemetry or silent update behavior.
- [ ] Audit logs for sensitive information and document retention and location.
- [ ] Record findings, severity, affected commits, fixes and regression tests. Resolve release blockers and re-review affected code after changes.

Do not claim the project is secure or independently audited unless the evidence supports that exact claim. Document the review scope and limitations.

### Distributed script policy

Every script shipped or recommended by the project must be straightforward to inspect. This includes installation, uninstall, upgrade, build, launch, helper and release scripts.

| Area | Required policy |
|---|---|
| Readability | Clear names, comments explaining non-obvious actions, straightforward commands; no obfuscation |
| Privileges | No root for normal operation; explain any optional system package installation requiring elevation |
| Downloads | No silent remote execution or curl-to-shell installation; disclose and verify downloads |
| Writes | Document destinations and ownership; preserve unrelated files and user configuration |
| Destructive actions | Validate paths and ownership; avoid broad recursive deletion and unsafe symlink traversal |
| Errors | Meaningful exit status and diagnostics; do not report success on partial failure |
| Network | Document necessary network activity; no hidden requests |
| Removal | Remove only project-owned files; preserve user data by default |
| Verification | Review scripts against the tagged source; publish artifact checksums |

Provide scripts for inspection before execution. The compiled binary must meet the same transparency expectations. Checksums establish integrity against a trusted reference, not security by themselves.

## 6. Release stages

| Stage | Gate |
|---|---|
| Development | Repository separation, architecture migration, existing hardening and configuration work |
| 0.9 Alpha | Intended 1.0 functionality complete; feature freeze |
| 0.9 Beta | Proposed 90-day daily-use qualification, stress tests and bug fixes |
| 1.0 RC | Final source/script audit, clean installation, upgrade, rollback, uninstall and documentation checks |
| 1.0.0 | All release gates satisfied; tag source, publish artifacts and website |

Major architectural changes during qualification restart the affected qualification period. Small fixes require targeted regression testing rather than automatically restarting the entire clock. Define release blockers as security issues, data loss, repeatable crashes, uncontrolled resource growth, broken supported workflows or unsafe installation/configuration behavior. Record accepted non-blocking limitations explicitly.

## 7. Website and public identity

Build a lightweight static website matching the visual identity of the utilities. No accounts, analytics, advertising or unnecessary JavaScript frameworks. Do not publish invented performance claims or illustrative mockups as actual screenshots.

Required content: homepage, genuine screenshots, installation guide, configuration reference, architecture overview, security/transparency policy (including reads, writes, subprocesses and network activity), performance methodology/results, known limitations, release history, source and release links, license and contribution policy.

Plan branding and content during beta; populate with measured results and actual screenshots. Hosting, domain, project name and license remain to be selected.

### Proposed homepage / README statement

This project is a collection of native Rust desktop utilities designed primarily for Hyprland. It provides an alternative to Waybar, Rofi and Dunst, alongside a small collection of complementary desktop tools, with a shared rendering system and consistent theming.

It is not a Linux distribution, a desktop environment, a Hyprland configuration framework or an attempt to replace every feature offered by existing applications.

I built this software because I wanted a desktop that looked and behaved exactly the way I wanted it to. The project reflects my personal preferences and daily workflow. I'm making it publicly available because other people might find it useful.

Feature parity with other projects is not a goal. Feature requests may be considered, but development will remain focused on stability, performance, visual consistency and the original purpose of the software.

Your system remains yours. The project does not take ownership of your Hyprland configuration, install an entire desktop setup or silently modify unrelated system settings. Installation scripts are intended to be readable and auditable. The source code is available for inspection, and users are encouraged to understand what they are installing.

If this software suits your workflow, great. If it doesn't, Linux has plenty of excellent alternatives.

## 8. First Codex session after allowance reset

Read this document and all existing repository design, launcher, hardening and file-manager safety documents. Inspect the current Git state, architecture, build targets, dependency graph and scripts. Produce a gap analysis against this specification and a staged repository-separation and single-process migration proposal. Identify conflicting requirements and risks. Do not change source, split repositories, modify Hyprland configuration or start feature development until the author approves the plan. Preserve existing working behavior and record the baseline commit.

## 9. Decisions and limitations

This specification is based on project discussions, not a fresh source-code audit. No repository changes, security checks or release tests have been performed in preparing it. The current module inventory and existing documentation must be verified against Git. The 90-day/30-day qualification periods, release stage labels, repository split order, static website approach and proposed review procedure are planning defaults, subject to author approval. Numeric performance limits, supported version matrix, project name, license, hosting and artifact formats remain open.

The goal is a mature, maintainable personal desktop suite, not an ever-expanding product. After 1.0, prioritize maintenance, compatibility, security and visual refinement.
