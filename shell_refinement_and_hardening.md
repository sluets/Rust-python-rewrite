# Rust Shell — Refinement, Theming and Hardening

## Purpose and scope

The existing shell is functionally sufficient. The bar is reported to run well on both the laptop and desktop. Freeze major feature expansion; prioritize visual consistency, customization, responsiveness, reliability and data integrity. The original goal is a cohesive desktop whose shell applications, including the file manager, can be styled from one theme editor.

This specification complements `launcher_improvements.md`; launcher caching and startup optimization remain in that separate document. Treat this document as a development backlog, not evidence of existing defects. Audit the current Git revision before implementing anything. Git is the source of truth.

## 1. Non-negotiable Hyprland ownership boundary

- Hyprland Lua configuration is user-owned. Do not generate, rewrite, migrate, normalize, reorder or manage it from the shell, theme editor or configuration audit.
- Application-specific window rules are the only exception: isolate them in a dedicated Lua file and obtain explicit authorization before modifying them. Do not automatically edit the main configuration to include that file.
- Reading compositor state through IPC and using normal runtime dispatchers are allowed; these do not grant permission to persist configuration changes.
- Do not turn the theme editor into a Hyprland settings panel.
- Record this boundary in the repository's agent instructions (e.g. AGENTS.md) when authorized. Previous configuration-management approaches caused ownership and save-order problems; do not repeat them.

## 2. Configuration audit (audit before changes)

Inventory every shell-owned configuration file, setting, default, consumer, writer and reload path. Identify duplicated or unused settings, conflicting precedence, inconsistent naming, hardcoded styling, invalid-value handling, partial reloads and concurrent-write risks. Exclude Hyprland Lua from modification and restructuring.

Proposed ownership model:

| Storage | Responsibility |
| --- | --- |
| Application TOML | Layout, dimensions, behavior |
| Theme TOML | Palette, typography and visual states |
| SQLite | Durable user preferences and history |
| XDG cache | Disposable, regenerable data |
| Hyprland Lua | User-controlled compositor configuration; outside shell ownership |

Document precedence, inheritance and defaults. Preserve existing customizations and support older configurations through a deliberate compatibility or migration plan. Do not silently discard unknown keys. The theme editor must write only the settings it owns; never regenerate unrelated files. Use atomic writes, protect against conflicting edits, and validate before applying. Invalid or temporarily missing configuration should retain the last known good state. Verify live reload on both monitors and all open shell applications. Present audit findings and proposed changes before restructuring.

## 3. Theme editor and shared rendering

Make the theme editor the single place for visual customization of shell-owned applications. Prefer shared rendering components and global defaults with optional per-application overrides, rather than duplicated styling logic.

Suggested sections: global palette and alpha, typography, window borders/gradients/padding/radius, button states, bar styling, lists, inputs, scrollbars, notifications and file manager selection/directory/icon presentation. Audit which settings already exist; these are styling categories, not a mandate to build new applications or unrelated features.

### Move existing bar styling into themes

| Existing key | Proposed owner |
| --- | --- |
| brackets.reserve_space | Bar configuration (layout behavior) |
| brackets.enabled, font, size, bold, color | Theme, Bar Styling section |
| hover.workspace_size, utility_size, bold | Theme |
| hover.background, text, brackets, border, pressed | Theme |

Preserve current values and semantics, including inherited fonts, optional alpha, selected-state color fallback and workspace/utility size differences. The existing appearance must remain the default after migration. Resolve precedence explicitly if old and new settings coexist. The reserve_space placement is a proposed design choice, subject to audit.

### Preview corrections

Update WiFi, Bluetooth and volume previews to use the actual current bar glyphs. Prefer shared glyph definitions and rendering components so previews cannot drift from production. Show normal, hovered, selected and pressed states (disabled where applicable). Verify preview accuracy, save/cancel behavior, preset switching, live reload and multi-monitor consistency. Preserve ESC cancellation behavior where already supported.

### Additional active and hover effects

The editor now stores optional style and color overrides in [bar_effects]. The current bar settings remain the defaults. The editor offers five bracket pairs, no brackets, lines, outline, fill, pill and text only. Custom characters and additional geometry controls remain proposals.


Offer independently configurable active and hover styles: brackets, underline, overline, outline, filled background, pill, side accents and text-only. Allow custom left/right bracket characters and relevant font, size, color, thickness, offset and radius controls. Preserve existing workspace and utility button behavior and avoid layout jitter when effects change. Define precedence for simultaneous active/hover/pressed states. Use existing rendering primitives; avoid continuous animations or idle redraws. Exact TOML schema is intentionally deferred until the configuration audit.

## 4. Reliability requirements

A failure in an individual external service or module should degrade only that functionality, not freeze or terminate unrelated shell components. Use bounded queues, request timeouts, event coalescing, validated inputs, stale-response rejection, controlled retries/backoff and rate-limited diagnostics where appropriate. Avoid blocking the rendering thread. Rust memory safety does not by itself prevent deadlocks, panics, resource exhaustion or process-wide failures; assess actual isolation boundaries.

### Bar and external services

| Fault | Expected behavior |
| --- | --- |
| NetworkManager or Bluetooth service disappears | Mark unavailable; recover on return |
| PipeWire restarts | Reconnect audio state and controls |
| Media player crashes or disappears mid-request | Clear or replace stale state; no crash |
| MPRIS event flood or unresponsive player | Bound work and memory; remain responsive |
| Tray app crashes or re-registers | Remove stale icon/menu; recover without duplicates |
| Tray app freezes or sends malformed menu data | Timeout or reject safely; bar stays responsive |
| Monitor disconnect/reconnect cycles | Destroy only affected resources; no duplicate bars or leaks |
| Invalid/missing configuration or theme | Retain last known good state |
| D-Bus disconnect | Recover where possible with bounded retry |
| Suspend/resume | Restore connections and correct state |
| External command hangs | Timeout without blocking UI |

Audit MPRIS against previously discussed Waybar failure modes, particularly event flooding, callbacks after destruction, excessive polling and stale player state. Prefer shared service state independent of individual monitor windows. Verify existing implementation before changing it.

### Notification daemon

Test normal traffic, bursts, sustained floods, malformed or missing fields, oversized images, disappearing senders, replacement IDs, close/expiry races and simultaneous theme/monitor changes. Bound queue sizes and image allocations; define overload behavior. Ensure notification traffic cannot starve rendering or grow memory indefinitely. Verify expiry, dismissal and recovery after bursts. Use synthetic D-Bus traffic for repeatable tests.

### File manager and launcher dependencies

Preserve the separate file-operation audit logging, verification, filesystem metadata and FreeDesktop trash requirements discussed previously; test interrupted and partial operations. Do not redesign those specifications here. Launcher startup work remains in `launcher_improvements.md`.

### Tray audio follow-up (optional)

Evaluate an established SNI/DBusMenu audio applet, such as Pasystray with AppIndicator support, only if needed. Verify actual menu export and Arch build compatibility before adoption. Keep Pavucontrol available for advanced controls. Do not replace mature services or add a custom mixer merely to expand scope.

## 5. Development-only stress testing

Build or extend a repository-local test harness, not an installed resident service. Prefer existing tools and dependencies. Test isolated/mock services where possible; destructive restarts and real-session disruption require explicit opt-in. Never operate on real user files for destructive tests. Use deterministic seeds for randomized tests, capture failures and provide reproducible commands.

| Profile | Suggested duration | Purpose |
| --- | --- | --- |
| Smoke | 5 minutes | Basic functionality and rapid state changes |
| Stress | 30 minutes | High event rates, malformed inputs, service failures |
| Endurance | 12–24 hours | Memory/resource growth and idle stability |
| Chaos | Configurable | Randomized fault and recovery sequences |

Record revision, environment, test seed, duration, pass/fail, crash/panic details, recovery times, RSS/PSS, CPU, GPU utilization where measurable, thread count, open file descriptors, queue sizes and error counts. Rate-limit logs and avoid private media metadata, notification contents or other sensitive user data by default. Check that resource usage stabilizes after bursts and that idle rendering does not continue unnecessarily.

## 6. Baseline and regression gates

Before substantial changes, identify/tag the known-good revision with user approval and measure on both laptop and desktop. Record idle RSS/PSS, CPU, GPU utilization, threads, file descriptors, memory after 24 hours, notification burst recovery and launcher cold/warm latency (per companion document). Compare equivalent workloads and configurations. Do not invent measured values or enforce arbitrary thresholds before baselining.

Acceptance criteria: no unexpected crashes or UI hangs during agreed tests; no unbounded resource growth; no duplicate bars; correct service recovery; no loss of existing settings; no unauthorized Hyprland changes; no additional idle processes or continuous rendering introduced for styling; no material performance regressions without explicit approval. Document any remaining limitations and reproduce failures before declaring a test passed.

## 7. Suggested implementation order

1. Record the scope freeze and Hyprland ownership boundary; capture baseline.
2. Audit configuration and current reliability mechanisms without changing production behavior.
3. Prioritize data integrity and bar/notification fault testing; fix measured failures incrementally.
4. Perform approved configuration cleanup and theme migration, preserving current appearance.
5. Correct preview glyphs and share preview rendering; add independently configurable styling effects.
6. Execute regression and endurance tests on both machines; review results before further changes.

Launcher improvements can proceed independently under their own specification. Avoid new applications, unnecessary dependencies, background polling and feature expansion. Keep changes small, reviewable and reversible. The goal is a cohesive desktop that can be extensively restyled from one place and then run reliably for long periods without maintenance.
