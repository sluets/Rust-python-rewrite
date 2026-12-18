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

## Websites

Type `/` to show the 100 most recently opened websites. Use the arrow keys and Enter, or click an entry, to open it again. Continue typing to filter the list. Enter `/example.org` to open `https://example.org`, or type a full HTTP or HTTPS address. The launcher can also search Firefox bookmarks when configured with the optional `--firefox-bookmarks` argument.

Clipboard copy/paste is still a planned text-entry enhancement.

See the [README](../README.md#installed-applications) for configuration, preferences, application discovery and Hyprland keybind examples.
