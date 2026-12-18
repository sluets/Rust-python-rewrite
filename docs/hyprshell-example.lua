-- Optional example only. Shell Lab never loads or installs this file.
-- Change this list to match the app IDs of your ordinary windows.
-- Layer surfaces, including the default notification previews, ignore window rules.
for _, view in ipairs({
    "playground", "music", "launcher", "applications", "windows", "wallpaper", "wallpapers", "power",
    "clock", "media", "tray", "notifications", "burst",
}) do
    hl.window_rule({
        match = { class = "^hyprshell[.]" .. view .. "$" },
        float = true,
        center = true,
    })
end
