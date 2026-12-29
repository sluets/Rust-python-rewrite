# Shell configuration audit

26 December 2026 · Rev 0.2-dev16 · Audit started from 04bf386 and recorded with the follow-up changes in e4b27a8

The audit covers the Rust shell's 13 main TOML files, 37 preset files, the editor, startup and reload. The active checkout includes local settings and changes since the commit. The values below describe this checkout. A parser default is the value used when a key is absent. The current value comes from the file in this checkout.

## Findings and proposed decisions

| Finding | Effect | Proposed follow-up |
| --- | --- | --- |
| Hover text and bracket color each have several levels of override. | Changing shared Hover can leave the bar aqua. A saved theme can also change the result of a local bar override. | Implemented. The editor shows the winning setting beneath each bar color. |
| Music previously used the resolved bar theme. | A local bar font, color, border, opacity, size or animation override can also affect the music window. | Implemented. The player now uses the shared theme before bar overrides. |
| The editor resolves the draft bar during editing. Full validation runs on load and save. | The editor previously allowed a 32 px preview on a 38 px bar. The minimum height is 40. | Implemented. The editor now reports the height conflict before Apply and keeps the last valid preview. Font fallback remains a separate check. |
| The editor originally assumed a top-level gradient table. | Nested endpoints could show fallback colors. An absent gradient exposed unusable swatches. | Implemented endpoint editing in either original location. A missing shared gradient now displays No border gradient with no endpoint targets. |
| Some layout keys are accepted outside their effective context. | Calendar and media accept gap but their panel methods never receive it. Playground accepts show_close but has no corresponding button. Live launcher identity is fixed. | Documented the exceptions in the view inventory and README. Existing files retain their current validation behavior. |
| The README listed a −2 text offset. | The current bar file uses −1, and an omitted key defaults to zero. | Distinguish the example, current value and parser default. |
| Each process reloads independently. | One invalid file blocks unrelated changes. An editor draft can differ from the running shell. | Implemented terminal diagnostics and verified draft and playback continuity on isolated AMD surfaces. |
| Concurrent edits can interleave with publication and full reads. | A late external save was overwritten and a mixed theme and bar pair was accepted. | Implemented a directory lock, verified exchange and a second read of each input. [Fixtures and remaining limits](../FEATURES.md#concurrent-configuration-edits--26-december-2026) |

The audit itself made no schema migration, source change or production configuration write. The verification ledger records the implemented follow-ups. The remaining proposals are listed above.

## Ownership and resolution

The launch scripts run from the checkout. The Rust process reads paths relative to its working directory. [Config::load](../src/config.rs#L765) reads theme, bar, then the 11 views in the order of FILES. The same loader serves startup, the configuration check, reload and editor validation. The loader compares every input again after validation and rejects a changed file by name. This includes any legacy palette it read.

1. [Palette resolution](../src/config/palette.rs#L21) uses embedded colors first. With an embedded palette, theme is provenance. Without one, a legacy selector reads only colors from the named preset. A literal-only theme can omit both. The editor needs a palette and imports legacy colors into its draft.
2. [Shared style](../src/config.rs#L622) extracts bar_effects and merges root style keys with the style table. Duplicates are errors. The loader resolves named colors only in known color fields. A dollar-prefixed font name stays literal.
3. [Local overrides](../src/config.rs#L566) apply per file. A local gradient inherits missing fields from the shared gradient. The same file cannot define both gradient locations. A local eight-digit background suppresses inherited opacity. An explicit local opacity still wins.
4. [Rendering](../src/app/surface.rs#L573) uses the resolved per-surface theme. The editor frame uses playground styling, while its preview uses the current draft plus bar overrides. Music uses the shared theme. The renderer shapes labels with the selected font and may substitute a missing face.

| Storage | Owner and write path |
| --- | --- |
| config/theme.toml | Working theme. Apply writes it. Reload saved reads it again. |
| config/themes/*.toml | Preset library. Save as writes a custom preset. The editor protects the 36 names in src/editor/bundled.txt. Charcoal is the additional local preset. Reset to preset loads a draft. |
| config/bar.toml and the 11 view files | User-managed geometry, behavior and local style. The editor reads them for validation. |
| Launcher and music SQLite | Launcher preferences and history, music library and playback state. Managed by their respective applications under .local-archive. |
| Icon lookup cache | Disposable launcher data under a checkout-local XDG cache or target/runtime-cache. SHELL_LAB_ICON_THEME selects the icon theme, default hicolor. |
| Runtime arguments and environment | Application mode, scenarios, debug flags, optional bookmark and music paths and Spotify artwork opt-out. These are launch-time choices. |
| Hyprland configuration | User-owned. Excluded from the audit. |

[Editor publication](../src/editor/storage.rs#L89) takes a nonblocking advisory lock on the configuration directory, validates the candidate, checks the original and syncs a same-directory temporary file. Updates exchange the temporary and target paths using Linux renameat2. The editor compares the displaced file with its snapshot and checks the published draft. If a conflict occurs, it restores the displaced file when the target still matches the draft. If recovery is uncertain it retains the staging file and reports its path. New presets use an exclusive hard link. Custom preset replacement still requires confirmation. Each action publishes one file. The temporary name includes the process ID. A stale temporary file can prevent publication. File sync leaves parent directory durability open.

## Shared theme inventory

| Key or group | Default, validation and consumer |
| --- | --- |
| theme, colors | Optional selector or embedded palette as described above. Names use 1–96 ASCII letters, digits, underscores or hyphens. Palette values are six or eight hex digits with optional #. Palette references are single-level. |
| style.background, panel, foreground, accent, secondary | Required. Frame fill, controls, text, highlights and secondary text. The current Nord mapping is bg0, bg1, fg0, aqua and blue. |
| style.hover, selected | Optional. Fall back to secondary and accent. Shared button tint checks disabled, hovered, selected, then idle. Individual views may use explicit roles for their own controls. |
| style.background_opacity | Optional 0–1. Overrides background alpha and rounds to the nearest byte. Without it the color alpha applies. The editor's Background hex field shows the underlying color before this opacity. |
| style.font, size | Required nonblank family and 10–32 px. The editor offers discovered families. Music clamps its base text size to 14–22. The bar must fit its resolved size plus eight pixels. |
| style.radius, radius_top_left, radius_top_right, radius_bottom_left, radius_bottom_right | Required radius and optional corner overrides, 0–64. Frame corners inherit radius. Some controls and artwork use fixed radii. |
| style.border, animation_ms | Required 0–6 px and 0–2000 ms. A zero border suppresses the frame stroke. Animation duration controls playground motion and burst behavior. Live media, music and notification title changes use a nonzero setting to enable their own timing. |
| border_gradient or style.border_gradient | Optional. enabled, start and end required for a complete table. angle defaults to 0 degrees. A disabled or absent gradient uses the accent stroke. |
| bar_effects.active, hover | Optional, default inherit. Choices are square, round, curly, angle, bars, no_brackets, underline, overline, outline, fill, pill and text_only. The active effect targets workspaces. Explicit bracket styles override brackets.enabled. Hover wins while the pointer is over the active workspace. |
| bar_effects.active_text, active_color, hover_text, hover_color, hover_background, pressed_color | Optional palette links or literal colors. These override individual bar defaults. See the table below. |

The editor opens on **Theme colors** with the seven shared color roles, gradient endpoints when a shared table exists, font, size and opacity. **Bar effects** exposes the active and hover overrides and the pressed color. Both tabs show labeled swatches. The palette and hex editor stay available across tabs. It preserves other validated fields when saving. It does not expose border width, gradient angle or enablement, radii or animation duration. Editing accent or secondary can materialize the previous inherited selected or hover value to preserve its appearance. Copy captures RGBA, while selecting a palette swatch links a role. The editor uses fixed design sizes for its control text and a preview with fixed sample columns. It cannot show every application-specific override. [Editor actions](../src/editor.rs#L197)

## Bar inventory and precedence

[Bar schema](../src/config.rs#L231) · [Validation](../src/config.rs#L666) · [Layout and paint](../src/ui/bar.rs#L176)

| Setting | Parser default and current behavior |
| --- | --- |
| modules | Required nonempty unique list. Workspaces, media, space, tray, network, bluetooth, volume, timer, clock and power are supported. Space absorbs available width. Absent modules are hidden. |
| height, margin, gap | Required. Height is resolved bar font size plus 8 through 100. Margin 0–100 and gap 0–60. Current values 38, 8 and 2. |
| scale, namespace, reserve_space | Scale defaults to 1, range 0.5–2, current 1.1. Namespace defaults to hyprshell-bar. Desktop reservation defaults to false, current true. Geometry and reservation use scaled height. |
| workspace_gap, workspace_padding, module_padding, edge_padding | Defaults 0, 0, 0 and 10. Each 0–60. Current 0, 5, 3 and 10. |
| text_y_offset | Default 0, range −100 to 100, current −1. Shifts text and bracket paint only. |
| left_click_menus | Default true. Swaps the clock and media menu and quick-action buttons when false. |
| max_title_chars, media_font, media_font_size | Default 0 for unlimited, maximum 4096. Optional live media family and size inherit bar settings. Current Noto Sans Mono at 18. Explicit size 10–32 must fit height minus eight. |
| utility_glyphs | Default true. Uses dedicated utility glyphs. False permits available service artwork. |
| widths, limits | Empty maps by default. Zero width means intrinsic. Fixed widths 1–3840 include padding. Limits are [minimum, maximum], ordered with maximum 1–3840. Space cannot have either. The live utility minima are 30. |
| tray.icon_size, icon_padding, gap, icon_color | Optional table. Required size 1–128 if present. Padding 0–64 and gap 0–128 default to zero. Color defaults to original, with monochrome and accent options. Current 20, 4, 2 and monochrome. Without the table the bar uses automatic geometry. |
| brackets.enabled, reserve_space, font, size, bold, color | Enabled, reservation and bold default true. Font inherits bar font, size defaults to bar size plus two, range 6–96. Current reservation false, size 24, bold false. This reservation concerns glyph slots, independent of desktop reservation. |
| hover.workspace_size, utility_size, bold | Optional sizes 6–96. Text inherits bar size when omitted. Tray artwork uses its idle size when the utility size is omitted. Bold defaults false. Current 22, 24 and true. A hovered tray icon expands within the bar height. |
| hover.text, brackets, background, border, pressed | Optional colors. Border adds a one-pixel stroke. Pressed sets the gradient top and defaults to secondary. Current text aqua, brackets yellow and background bg1. |
| style and border_gradient | Optional local overrides as above. They affect the bar's resolved style. |

| Role | First available value wins |
| --- | --- |
| Active workspace text | bar_effects.active_text → resolved selected → accent |
| Active workspace marks | bar_effects.active_color → brackets.color → active text |
| Hover text | bar_effects.hover_text → hover.text in bar.toml → resolved style.hover → secondary |
| Hover marks | bar_effects.hover_color → hover.brackets in bar.toml → hover text |
| Hover background | bar_effects.hover_background → hover.background in bar.toml → panel |
| Pressed color | bar_effects.pressed_color → hover.pressed in bar.toml → resolved secondary |

The current working Nord copy sets hover_color to #81a1c1 and hover_background to #00000000. The bar therefore displays aqua text, blue marks and no fill with the inherited bracket style. The bundled Nord preset has no bar_effects table. Resetting to it restores the local yellow marks and bg1 fill after Apply. A zero-alpha background can still have a configured border. Fill and pill use the accent for their fill. Text only suppresses decoration. Line and outline styles use an explicit theme hover background when supplied. The pressed state can add its own feedback.

## View files

[Layout schema and per-view limits](../src/config.rs#L384) · [Surface identity and placement](../src/app/mod.rs#L116) · [Panel geometry](../src/ui/panels.rs#L79)

Each view requires width 200–3840, height 80–2160, padding 0–96, gap 0–64, title, position, margin 0–300, item_width 64–1600 and item_height 28–800. The per-view minima below further restrict item dimensions. show_close defaults false. scale defaults to 1 and accepts 0.5–2. x_offset and y_offset default to zero and accept −16384 through 16384. Optional app_id and namespace use up to 128 ASCII letters, digits, dots, hyphens and underscores. window_title accepts nonblank text up to 128 bytes without control characters.

Window mode delegates placement to the compositor. Overlay modes use center or a corner with margins and offsets. Bar positioning is limited to clock, media and tray. A standalone bar-positioned panel without an anchor falls back to a window. Window identity defaults to hyprshell.NAME and overlay namespace to hyprshell-NAME. The installed launcher, window switcher and live wallpaper picker use fixed app IDs and titles. Their simulated counterparts use the configured values. Music and the editor use dedicated identities. The canvas fits content and padding inside the available size before application and compositor scaling.

| File | Current size, position, scale | Item minimum | Special settings and consumers |
| --- | --- | --- | --- |
| launcher.toml | 460×400 window, 1.2 | 240×32 | rows 1–6 and search_height 24–120 required. show_descriptions defaults true, current false. icon_text_padding 0–96 defaults 12. icons.enabled defaults true and icons.size defaults 36, range 12–96. Applies to launcher and switcher views. Local border is zero. |
| wallpaper.toml | 800×700 window, 1.25 | 80×48 | columns 1–8 and rows 1–6 required. Current 5×6. Optional awww settings apply on wallpaper requests. |
| notifications.toml | 330×90 top-right, 1 | 120×40 | show_art required. Live cards use item size, gap, artwork, action height and close control. The live card ignores title. A default action can force a close control. |
| power.toml | 540×296 window, 1 | 90×72 | screen_off_delay_ms 1–60000, default 3000. Used for live display blanking. |
| clock.toml | 392×440 bar, 1 | 280×330 | Calendar uses item dimensions and header. Gap has no calendar consumer. |
| media.toml | 460×224 bar, 1 | 300×150 | Live and simulated player panels use item dimensions and header. Gap has no media panel consumer. |
| tray.toml | 396×296 bar, 1 | 300×222 | Tooltip offsets default to 0 and 6, range ±16384. Direct menu and sound use the item center, ignoring the general x_offset. Live menu height comes from content and monitor space. The optional tray table controls popup artwork, independently of bar.toml. |
| burst.toml | 400×358 bottom-right, 1 | 300×270 | Simulated notification burst uses gap, item dimensions and its animation duration. |
| calculator.toml | 360×452 window, 1 | 280×360 | Keypad and result layout use item dimensions and gap. |
| timer.toml | 444×324 window, 1 | 320×260 | Time tools use item dimensions and gap. The live timer may open through the resident bar. |
| playground.toml | 780×700 window, 1 | 140×140 | Window required. switch_height 32–130 required. Optional editor_scale and music_scale inherit scale. Editor and music use their own base dimensions. Playground ignores show_close. |

[Wallpaper settings](../src/wallpaper.rs#L29) default to transition_type random, transition_duration 2 seconds, transition_fps 60, transition_step omitted, transition_angle 45, transition_pos center, transition_bezier 0.54,0,0.34,0.99, transition_wave 20,20, invert_y false, resize crop, crop_gravity center, fill_color 000000ff and filter Lanczos3. The current file selects wipe. The loader checks allowed transition, resize, gravity and filter names, finite numeric values, positive FPS and optional step, and the required numeric list lengths. The client owns the actual transition.

## Reload and failure behavior

[Directory watcher](../src/events.rs#L120) watches config and its themes subdirectory. A parent watch filters events by the config directory name. Replacement or recreation reattaches the child watches and removes obsolete ones. Close-write, rename and deletion events trigger a 120 ms debounce. The main directory also watches creation. A temporary file or unrelated preset edit inside the watched directories can still cause a full read.

[Reload](../src/app/surface.rs#L780) builds a full candidate before swapping the running configuration. On failure, each process logs the error and retains its last valid configuration. On success it refreshes the affected layout, recreates changed surface roles, updates bar geometry, clears hover and pressed state, and schedules drawing. A managed window may retain compositor-controlled dimensions. The editor and music use a separate branch. It preserves draft and playback state, updates the surrounding window and handles scale changes. The editor reloads bar settings but retains its own palette draft and original file snapshot.

## Evidence and remaining checks

- **Source inspection** covered the configuration schema, all 13 main files, 37 presets and their consumers, editor storage, event watch and reload. No new binary was built for this audit.
- **Isolated validation** used the existing release binary with --check-config. The current copy and all 37 presets passed. The 36 bundled names are protected by the editor. The separate Charcoal preset remains user-editable. Each of the 13 missing-file cases failed. Invalid palette references, effects, duplicate style keys, unknown keys, duplicate modules, bad limits, offsets, FPS, power delay and row counts were rejected. A 32 px theme failed against the 38 px bar. The loader accepted a nonexistent font, a non-string provenance label with embedded colors, nested or omitted gradients, 96 px utility hover size, and the unused layout keys noted above. The source configuration matched its pre-test hashes.
- **Live AMD Hyprland** used two non-reserving simulated bars and one simulated notification, with separate namespaces and copied settings. A background change altered the sampled pixels on DP-1, DP-2 and the notification. An invalid clock offset and a missing clock file each produced rejection messages and identical last-good pixels. Restoring the files reproduced the initial pixel hashes. These checks cover the selected demo surfaces.
- **Standalone follow-up** covered nine windows, missing-font rendering in Calculator and recovery after a directory replacement. The editor and music player now log reload failures. [Evidence](../FEATURES.md#standalone-configuration-reload-and-directory-replacement--26-december-2026)
- **Concurrent edits** reproduced a lost external save and a mixed read. The corrective tests preserved the external edit and rejected the mixed pair. The exchange can briefly expose the draft. Open handles to the displaced inode and independently saved file groups remain outside the guarantees. [Evidence](../FEATURES.md#concurrent-configuration-edits--26-december-2026)
- **Gradient follow-up** verified nested endpoint colors and persistence, absent endpoint controls and local bar gradient inheritance. [Results](../FEATURES.md#gradient-editing-and-layout-review--26-december-2026)
- **Draft and playback follow-up** verified the unsaved editor state, conflict protection and active and paused playback during reload. [Test details](../FEATURES.md#draft-and-playback-continuity-during-reload--26-december-2026)
- **Remaining review** covers compatibility before any migration. The current file schema remains in use.
