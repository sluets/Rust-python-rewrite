# Application launcher shortcuts

Open the installed application launcher with `./run.sh --app applications` or your Hyprland keybind. The resident shell handles ordinary open requests. Profiling and explicit bookmark or cache-rebuild options use a standalone launcher. The window switcher has its own search state.

Set `show_descriptions = false` in `config/launcher.toml` above `[style]` to hide app descriptions and give names more room. The setting reloads live and defaults to true. Description text remains searchable. Window switcher details remain visible.

App names are left-aligned. Adjust `icon_text_padding` above `[style]` for the space between each icon and name (0–96 logical pixels, default 12, capped to fit the available name area). Changes reload live.

| Input | Action |
|---|---|
| Type to search | Match app names and descriptions using fuzzy search. |
| ↑ / ↓ | Select the previous or next result. |
| Page Up / Page Down | Move through a page of results. |
| Enter / left-click | Launch the selected app or focus its existing window. |
| Ctrl+Enter / Ctrl+click | Bring the selected app's matching open window to the launcher's current regular workspace and focus it. |
| Ctrl+D | Toggle the selected app's favorite. Favorites appear first when search is empty. |
| Ctrl+H | Hide the selected app, or restore it in the hidden-app list. |
| Ctrl+Shift+H | Switch between visible and hidden applications. |
| Ctrl+A | Select all search text. |
| Ctrl+C | Copy the full nonempty query. |
| Ctrl+V | Paste plain text at the caret or replace the selected query. |
| Ctrl+U | Clear search text. |
| Escape | Close the launcher. |

If Ctrl+Enter or Ctrl+click has no matching window, the launcher stays open and displays a message.

## Clipboard

The user confirmed physical copy and paste in the home launcher on 27 December 2026. [Home checks](../FEATURES.md#home-playback-and-launcher-follow-up--27-december-2026)

The installed launcher, simulated launcher and window switcher use the Wayland clipboard. Ctrl+V accepts single-line UTF-8 text and removes trailing line endings. The resulting query must fit within 512 bytes. Empty, oversized, malformed or multiline input leaves the field intact. A new key press, focus change or replacement selection cancels a pending transfer. The launcher stops waiting after two seconds.

Copying an empty field leaves the clipboard alone. The launcher supplies the copied text while it owns the selection. Persistence after closing depends on the desktop clipboard manager. On the home Hyprland session the copied URL was available while the launcher was open. The selection cleared when it exited. [Desktop check](../FEATURES.md#desktop-launcher-clipboard--27-december-2026)

## Startup and icon cache

The launcher discovers applications and reads preferences on a worker while fonts and graphics initialize. If discovery takes longer, the search field opens with a loading message. You can type while waiting. The current query is applied when the list arrives.

Named icon lookups use a disposable cache. The default is `target/runtime-cache/shell-lab/launcher-icons.json`. A checkout-local `XDG_CACHE_HOME` overrides that location. Use `./run.sh --app applications --rebuild-launcher-cache` on a fresh launch to repeat the searches. The cache stores candidate indices and missing-icon results. Preferences, website history and bookmarks stay in their original databases.

## Startup profiling

Close the launcher first. Run `./run.sh --app applications --profile-startup` to print a single startup report to stderr. The simulated `launcher` and live `windows` modes accept the same flag. A repeat request to an existing window reopens it and reports that a fresh launch is required.

The report uses microseconds from argument parsing. Each stage has its own duration and a cumulative total. Worker timings overlap graphics setup. `font_wait` measures the remaining wait for font discovery. `catalog_ready` marks the time results entered the UI, which can be later than presentation. SQLite calls are included in the preference or bookmark stage. Glyph preparation is included in the draw. Icon probes include theme index metadata, directory validation and candidate file checks. The report excludes titles, paths, queries, URLs and history.

The first successful EGL swap submits a buffer. Hyprland may discard it in favor of a later frame. The profiler follows presentation feedback for up to one second and reports the first presented frame when the compositor supplies a monotonic timestamp. Feedback receipt has its own timing.

For a repeatable live run, use `python3 -IB tests/launcher_startup.py applications` from a built checkout. It opens and closes one initial window and ten more fresh processes, then prints medians and worst cases. Use `--warm 0` for a single first launch after login or extended inactivity. Repeat with `launcher` and `windows` for controls. The runner uses repository-local temporary and cache paths. It closes only its own windows and makes no selections.

## Desktop measurements

The 26 December 2026 AMD Hyprland runs used Rust 1.90.0 release builds on a Radeon RX 9070 XT. Each series had an initial launch and ten fresh warm starts in an existing session. Timings exclude the script and build. The sequential baseline preceded the changes in `04bf386`.

| Installed launcher | First swap median / worst (ms) | First presentation median / worst (ms) | Icon probes |
| --- | ---: | ---: | ---: |
| Sequential baseline | 88.12 / 92.47 | 99.52 / 105.19 | 12,145 |
| Parallel font and catalog startup | 47.26 / 50.26 | 59.78 / 59.98 | 12,145 |
| Parallel startup with lookup cache | 48.75 / 49.94 | 59.60 / 61.62 | 711 |

Parallel startup accounted for most of the presentation gain. The cache reduced warm icon resolution from 13.40 to 1.24 ms. A cache miss presented in 60.85 ms and a forced rebuild in 59.06 ms. With a synthetic SQLite lock the window appeared in 57.28 ms and results arrived in 669.40 ms. The proposed 50 ms presentation target remains open. [Verification details](../FEATURES.md#launcher-startup-improvements--26-december-2026)

## Work laptop follow-up

Deferred until the user returns to the work laptop. Capture a single startup after login and again after the usual period of inactivity using `--warm 0`. Compare with ten warm launches using the same checkout-local cache. For a late catalog, inspect GIO, icons and SQLite. For a late first swap, compare font wait with EGL setup. For a late presentation after an early swap, inspect compositor feedback. The reported multi-second delay remains unexplained.

## Websites

Type `/` to show the 100 most recently opened websites. Use the arrow keys and Enter, or click an entry, to open it again. Continue typing to filter the list. Enter `/example.org` to open `https://example.org`, or type a full HTTP or HTTPS address. The launcher can also search Firefox bookmarks when configured with the optional `--firefox-bookmarks` argument.

Paste a URL with Ctrl+V to show the direct web result. Press Enter or click the result to open it.

See the [README](../README.md#installed-applications) for configuration, preferences, application discovery and Hyprland keybind examples.
