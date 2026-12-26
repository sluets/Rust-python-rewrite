# Application launcher shortcuts

Open the installed application launcher with `./run.sh --app applications` or your Hyprland keybind.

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
| Ctrl+U | Clear search text. |
| Escape | Close the launcher. |

If Ctrl+Enter or Ctrl+click has no matching window, the launcher stays open and displays a message.

## Startup and icon cache

The launcher discovers applications and reads preferences on a worker while fonts and graphics initialize. If discovery takes longer, the search field opens with a loading message. You can type while waiting. The current query is applied when the list arrives.

Named icon lookups use a disposable cache. The default is `target/runtime-cache/shell-lab/launcher-icons.json`. A checkout-local `XDG_CACHE_HOME` overrides that location. Use `./run.sh --app applications --rebuild-launcher-cache` on a fresh launch to repeat the searches. The cache stores candidate indices and missing-icon results. Preferences, website history and bookmarks stay in their original databases.

## Startup profiling

Close the launcher first. Run `./run.sh --app applications --profile-startup` to print a single startup report to stderr. The simulated `launcher` and live `windows` modes accept the same flag. A repeat request to an existing window reopens it and reports that a fresh launch is required.

The report uses microseconds from argument parsing. Each stage has its own duration and a cumulative total. Worker timings overlap graphics setup. `font_wait` measures the remaining wait for font discovery. `catalog_ready` marks the time results entered the UI, which can be later than presentation. SQLite calls are included in the preference or bookmark stage. Glyph preparation is included in the draw. Icon probes include theme index metadata, directory validation and candidate file checks. The report excludes titles, paths, queries, URLs and history.

The first successful EGL swap submits a buffer. Hyprland may discard it in favor of a later frame. The profiler follows presentation feedback for up to one second and reports the first presented frame when the compositor supplies a monotonic timestamp. Feedback receipt has its own timing.

For a repeatable live run, use `python3 -IB tests/launcher_startup.py applications` from a built checkout. It opens and closes one initial window and ten more fresh processes, then prints medians and worst cases. Use `--warm 0` for a single first launch after login or extended inactivity. Repeat with `launcher` and `windows` for controls. The runner uses repository-local temporary and cache paths. It closes only its own windows and makes no selections.

## Websites

Type `/` to show the 100 most recently opened websites. Use the arrow keys and Enter, or click an entry, to open it again. Continue typing to filter the list. Enter `/example.org` to open `https://example.org`, or type a full HTTP or HTTPS address. The launcher can also search Firefox bookmarks when configured with the optional `--firefox-bookmarks` argument.

Clipboard copy/paste is still a planned text-entry enhancement.

See the [README](../README.md#installed-applications) for configuration, preferences, application discovery and Hyprland keybind examples.
