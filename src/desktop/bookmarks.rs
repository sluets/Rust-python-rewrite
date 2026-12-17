//! Explicit, read-only Firefox bookmark import. Never discovers profiles.
use super::{Entry, display_text, http_url};
use serde::Deserialize;
use std::{fmt::Write as _, io, os::unix::ffi::OsStrExt, path::Path, process::Command};

#[derive(Deserialize)]
struct Bookmark {
    id: i64,
    title: String,
    url: String,
}

pub(super) fn read(path: &Path) -> io::Result<Vec<Entry>> {
    let path = std::path::absolute(path)?;
    if !path.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Bookmark database must be a file",
        ));
    }
    // An immutable, read-only SQLite connection cannot create sidecars next
    // to a Firefox profile. An active profile's uncheckpointed WAL is omitted.
    let result = Command::new("sqlite3")
        .args([
            "-init",
            "/dev/null",
            "-batch",
            "-bail",
            "-json",
            "-readonly",
        ])
        .arg(database_uri(&path))
        .arg(
            "SELECT b.id, substr(coalesce(nullif(b.title,''),p.title,p.url),1,1024) AS title,
              substr(p.url,1,4097) AS url FROM moz_bookmarks AS b
              JOIN moz_places AS p ON p.id=b.fk
              WHERE b.type=1 AND (p.url LIKE 'https://%' OR p.url LIKE 'http://%')
              ORDER BY b.lastModified DESC LIMIT 2000;",
        )
        .output()?;
    if !result.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&result.stderr).trim().to_owned(),
        ));
    }
    if result.stdout.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<Bookmark> = serde_json::from_slice(&result.stdout).map_err(io::Error::other)?;
    Ok(rows.into_iter().filter_map(entry).collect())
}

fn database_uri(path: &Path) -> String {
    let mut uri = String::from("file:");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            write!(&mut uri, "%{byte:02X}").expect("write to String");
        }
    }
    uri.push_str("?mode=ro&immutable=1");
    uri
}

fn entry(bookmark: Bookmark) -> Option<Entry> {
    let url = http_url(&bookmark.url)?;
    let title = display_text(&bookmark.title);
    let host = url.split_once("://")?.1.split(['/', '?', '#']).next()?;
    Some(Entry {
        id: format!("bookmark:{}", bookmark.id),
        name: if title.is_empty() {
            display_text(host)
        } else {
            title
        },
        detail: format!("Firefox bookmark · {host}"),
        startup_class: None,
        terminal: false,
        icon: Some("user-bookmarks".into()),
        bookmark: Some(url.into()),
        builtin: None,
        path: Vec::new(),
        command: Vec::new(),
    })
}

#[test]
fn firefox_import_is_opt_in_and_only_builds_web_bookmark_rows() {
    assert_eq!(
        database_uri(Path::new("/tmp/f? x#.sqlite")),
        "file:/tmp/f%3F%20x%23.sqlite?mode=ro&immutable=1"
    );
    let row = Bookmark {
        id: 1,
        title: "Docs".into(),
        url: "https://example.org/link".into(),
    };
    assert_eq!(entry(row).unwrap().detail, "Firefox bookmark · example.org");
    assert!(
        entry(Bookmark {
            id: 2,
            title: "Local".into(),
            url: "file:///private".into()
        })
        .is_none()
    );
}
