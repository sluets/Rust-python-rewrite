# Hyprland shell | Rev 0 project plan

15 December 2026 • Arch Linux • Hyprland Lua • Project name open

**Goal** — Preserve the daily behavior of the working Python suite in one lightweight Rust process. Improve the launcher after reproducing the existing behavior. Keep the original setup available until the replacement passes daily use.

## Tonight’s handoff

- [ ] Gather the exact Python files currently launched, local imports, helper scripts, stylesheets, themes, icons and configuration. Include the bar, MPRIS, notifications, launcher, wallpaper picker and any utilities still in use.
- [ ] Include relevant Hyprland Lua startup lines, keybinds, window and layer rules, wrapper scripts, environment settings and systemd user units, if used. Preserve directory structure and include targets of relevant symlinks.
- [ ] Optional context includes screenshots of both bars and open tools, plus output from `hyprctl version` and `hyprctl monitors`. Redact serial numbers if desired.
- [ ] Send one archive. Leave out secrets, browser profiles, personal databases, notification history, caches, virtual environments and wallpaper collections.
- [ ] Set up Git. Review staged files, commit the sanitized working source and config, tag it `python-baseline`, and push to a private remote. Verify the tag on the remote. Ignore build output, local overrides, logs, databases and caches. Push each tested revision.

## First session

1. Trace the actual startup commands and keybinds to their source files. Identify dependencies and distinguish active code from experiments.
2. Build a checklist with one row per behavior, its Python source, reproduction steps, expected result and Rust test status. Include mouse actions, keyboard navigation, focus, monitor selection and dismissal behavior.
3. Record baseline combined PSS, private memory and idle CPU for the suite and awww on both monitors. Capture launcher opening time and memory after closing the picker. Compare under the same conditions after each milestone.
4. Deliver a test build with a separate config directory, socket and layer namespace. Keep production startup files unchanged. Start manually with unmistakable test styling and no reserved bar space until testing layout.

## Implementation order

| Revision | Deliverable | Ready when |
|---|---|---|
| 1 | Rust, GTK4, gtk4-layer-shell, command socket, TOML and shared CSS | One resident process shows both bars. Toggling the focused monitor leaves the other intact. Exiting removes both test bars. |
| 2 | Complete bar | Workspace state, hover effects, clock, MPRIS controls, external shortcuts and monitor hotplug match Python. Hiding a production bar releases its reserved space. |
| 3 | Notifications | Replay representative notifications against the checklist. Test with the old notification service temporarily stopped, then verify rollback. |
| 4 | Launcher parity | Existing app discovery, keyboard controls, focus and terminal apps in kitty work. Keep a reference configuration for the old appearance. |
| 5 | Launcher upgrades | Pass the search and persistence checks below. |
| 6 | Picker and static wallpaper backend | Restore per-output choices after restart and reconnect. A bad image leaves the current wallpaper intact. Test with awww stopped before retiring it. |
| 7 | Remaining active utilities | Port only confirmed tools, including calculator, power menu, color picker, clock or timer where applicable. |
| 8 | Cutover | Compare performance, exercise repeated opens and monitor changes, test restart and rollback, then switch startup and keybinds. |

## Launcher acceptance checks

- Open with the search field focused and results visible. Start with eight rows, favorites first, then frequently and recently launched items. Deduplicate results. Keep height configurable.
- Type `chatgpt.com` and press Enter to open HTTPS in the default browser. Accept full HTTP(S) URLs. A plain search stays local until an explicit web search.
- Match apps and Firefox bookmarks by name, title and URL. Read bookmarks only from the selected local profile, read-only. Keep the launcher responsive if Firefox data is unavailable. No history indexing by default.
- Star or unstar apps and websites independently of Firefox. Hide and restore entries without editing desktop files. Provide mouse and keyboard actions. Persist changes across restarts.
- Store counts and last-used times in local SQLite. Initially count successful launches through this launcher only. Keep exact matches ahead of weak frequent matches. Track websites independently of the browser.
- Later candidates include aliases, calculator, commands, window switching, file search, web search, clipboard and emoji. Confirm priorities before expanding scope.

## Design and test boundaries

- Share Hyprland IPC and MPRIS subscriptions across outputs. Use the GTK event loop, keep expensive work off the UI thread and release unused images after closing the picker. Benchmark Cairo first.
- Use one TOML file for behavior, shared colors and common CSS plus module overrides. Keep valid styles active after a bad edit. Provide a separate `shell.lua` for Hyprland to load. Use stable window titles and layer namespaces.
- Let Hyprland handle placement, borders and animations. Launch pavucontrol, kitty with nmtui, and blueman-manager on demand. No built-in settings panels or widget framework. Wallpaper changes are immediate. Transitions are optional and deferred.
- I handle implementation, automated tests, build scripts and troubleshooting. You validate the live dual-monitor experience. Each build includes short run, test and rollback instructions. Keep one-command rollback to the working setup as a cutover requirement.

## Rev 1 onward | Overnight and stress testing

Ship shell-soak.py as a standalone development tool. It only runs during tests. Implement a read-only ping on the GTK main loop in Rev 1, independent of visible outputs. Provide an isolated stress action as modules land. Never rely on PID existence alone. The July Quickshell notes document both an unresponsive live process after about two minutes without outputs and separate sustained memory growth under load.

- Baseline the Python bar with `python shell-soak.py PID` using its numeric PID. Default duration is 10 hours at 30-second intervals. Without a ping this measures resources only. Use a writable log directory.
- For the Rust build add `--ping 'BINARY ping'` using the real executable. Begin with both displays on. Test one off, both asleep via DPMS and both physically switched off separately. Check outputs in the JSONL log. An empty list confirms no active Hyprland monitors at that sample. Record any fallback output separately. Keep the PC awake and idle. Suspend gaps or absent output evidence mean incomplete coverage.
- Leave both off overnight, then wake in reverse order before logging ends. Verify no restart, no timeouts, correct visibility and reserved space, one bar per enabled output, working clock, workspaces, MPRIS, notifications, launcher and wallpapers as implemented. Check memory after settling, CPU and thread/descriptor trends. Investigate sustained growth or busy loops before cutover.
- Separately use `--stress 'BINARY test-action' --interval 0.35 --seconds 10800` once the test-only command exists. Cycle synthetic media updates, notification replacement, bar toggles and popup open/close on an isolated instance. Repeat with screens off. Follow with idle monitoring for delayed growth. Stress stops issuing actions on action error and continues sampling. Do not automatically restart a hung shell.
- Review timestamped JSONL and first/peak/last summary. Zero probe errors alone does not certify visual recovery. Save logs outside Git. Repeat overnight before cutover and after monitor lifecycle changes.
