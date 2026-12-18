# Music player

Run `./run.sh --app music` or search for Music Player in the application launcher. The player scans `~/Music` without changing the music files. The optional `--music-root PATH` argument selects another directory, with its own separate playlist database.

## Library import and playlists

- The first launch imports supported files into `.local-archive/music/library.index.sqlite3`. It builds a searchable metadata index in the background with a progress counter. Subsequent launches read that index directly. Refresh scans the collection again, reusing the metadata of unchanged files and removing deleted files from the index. The prior index remains available until import completes.
- Album dividers follow the music directory structure. Cached artist, title, track/disc numbers and duration come from embedded tags when the existing ffprobe tool is available, with filename and folder fallbacks. Select a track or navigate with Up, Down, Page Up and Page Down. Scroll the compact list to browse.
- Click **+** beside the library and playlist tabs to create a playlist. Type a name and press Enter or Save.
- Drag the scrollbar thumb to jump anywhere in a long list, or click the scrollbar track to move directly to that position. The wheel and keyboard navigation still work.
- Double-click a track, press Enter, choose **Play from here**, or use the transport Play button to prepare a playback queue from all currently matching tracks in the visible view. The selected track becomes the queue start. Existing named playlists are preserved.
- Enable **Shuffle** before starting a queue to put the selected track first and randomize the other matching tracks. The shuffle preference and queue start are persistent; the queue contents remain in their displayed order until a new queue is prepared or the user edits them.
- Right-click a track for **Add to queue** or **Add to playlist**. Choose an existing playlist or create a new one directly in the menu. Right-click a track in Queue or a playlist to move it up/down or remove it. Right-click a playlist tab for rename or delete.
- Playlist and queue edits persist separately in `.local-archive/music/library.sqlite3`. Missing files remain in saved lists and can be removed manually. The last selected track is restored on reopening.

The music player inherits the shared TOML theme and resizes with its normal Wayland window. Its window class is `hyprshell.music`; the optional [Hyprland rules example](hyprshell-example.lua) includes floating and centered placement. The player remains a compact text list even during future playback. Album artwork will be supplied through MPRIS to the bar’s existing media dropdown. Current library browsing, selection and queue preparation use cached metadata and never extract artwork or open an audio stream. Playback controls currently prepare the queue without audio output.

The actual laptop import indexed 2,743 tracks, with a 17 ms cached reopen and a 2.45-second refresh. Files whose tags could not be read retain filename and folder information. The index is separate from saved playlists and can be rebuilt using Refresh.

## Audio phase

When audio testing is available at home, evaluate native tagging and audio dependencies against the existing pinned toolchain. Integrate the chosen engine with the queue and persistent playback state, then publish MPRIS events so the existing Rust bar can control it. Preserve source-rate/channel handling where possible and test the actual output path.
