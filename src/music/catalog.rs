//! Read-only music library, grouped by the user's artist/album directories.
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path, time::UNIX_EPOCH};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Stamp {
    pub length: u64,
    pub modified: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Track {
    pub path: String,
    pub artist: String,
    pub folder_artist: String,
    pub album: String,
    pub title: String,
    pub folder: String,
    pub search: String,
    pub duration: Option<u64>,
    pub disc: Option<u32>,
    pub number: Option<u32>,
    pub stamp: Option<Stamp>,
    pub probed: bool,
}

fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "mp3" | "flac" | "m4a" | "ogg" | "opus" | "wav" | "aac" | "aiff"
            )
        })
}

pub(super) fn metadata(path: &str) -> Track {
    let relative = Path::new(path);
    let parent = relative.parent().unwrap_or(Path::new(""));
    let folders: Vec<_> = parent.iter().filter_map(|part| part.to_str()).collect();
    let artist = if folders.len() >= 2 {
        folders[0].trim()
    } else {
        "Unknown artist"
    };
    let album = folders.last().map_or("Unknown album", |name| name.trim());
    let title = relative
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
        .trim();
    let number = title
        .split(|ch: char| !ch.is_ascii_digit())
        .next()
        .and_then(|n| n.parse().ok());
    Track {
        path: path.into(),
        artist: artist.into(),
        folder_artist: artist.into(),
        album: album.into(),
        title: title.into(),
        folder: parent.to_string_lossy().into_owned(),
        search: format!("{artist} {album} {title}").to_lowercase(),
        duration: None,
        disc: None,
        number,
        stamp: None,
        probed: false,
    }
}

pub(super) fn scan(root: &Path) -> io::Result<(Vec<Track>, usize)> {
    let mut tracks = Vec::new();
    let mut skipped = 0;
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if directory == root => return Err(error),
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        for entry in entries {
            let Ok(entry) = entry else {
                skipped += 1;
                continue;
            };
            let Ok(kind) = entry.file_type() else {
                skipped += 1;
                continue;
            };
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            if kind.is_dir() {
                directories.push(path);
            } else if kind.is_file() && supported(&path) {
                let Some(relative) = path.strip_prefix(root).ok().and_then(Path::to_str) else {
                    skipped += 1;
                    continue;
                };
                let mut track = metadata(relative);
                if let Ok(info) = entry.metadata() {
                    track.stamp = info
                        .modified()
                        .ok()
                        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                        .and_then(|time| time.as_nanos().try_into().ok())
                        .map(|modified| Stamp {
                            length: info.len(),
                            modified,
                        });
                }
                tracks.push(track);
            }
        }
    }
    sort(&mut tracks);
    Ok((tracks, skipped))
}

pub(super) fn sort(tracks: &mut [Track]) {
    // Folder boundaries remain authoritative, even for inconsistent album tags.
    tracks.sort_by_cached_key(|track| {
        (
            track.folder.to_lowercase(),
            track.folder.clone(),
            track.disc.unwrap_or(1),
            track.number.unwrap_or(u32::MAX),
            track.title.to_lowercase(),
            track.path.clone(),
        )
    });
}
