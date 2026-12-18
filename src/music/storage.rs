//! Project-local ordered playlists and queue. Each save is one SQLite transaction.
use crate::desktop::{sql_text, sqlite};
use serde::Deserialize;
use std::{fmt::Write as _, fs, io, path::Path, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Playlist {
    pub id: u64,
    pub name: String,
    pub tracks: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Session {
    pub playlists: Vec<Playlist>,
    pub queue: Vec<String>,
    pub selected: Option<String>,
    pub shuffle: bool,
    pub shuffle_order: Option<Arc<[usize]>>,
    pub repeat: bool,
    pub queue_cursor: Option<usize>,
    pub position_us: u64,
    pub volume_percent: Option<u16>,
}
#[derive(Deserialize)]
struct Row {
    id: u64,
    name: String,
    path: Option<String>,
}
#[derive(Deserialize)]
struct Selection {
    path: String,
}
#[derive(Deserialize)]
struct Resume {
    position: u64,
}
#[derive(Deserialize)]
struct SavedVolume {
    percent: u16,
}
#[derive(Deserialize)]
struct SavedRepeat {
    enabled: u8,
}
#[derive(Deserialize)]
struct SavedShuffleOrder {
    indices: String,
}
#[derive(Deserialize)]
struct Playback {
    shuffle: u8,
    cursor: Option<usize>,
}

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS music_lists(id INTEGER PRIMARY KEY, name TEXT NOT NULL); CREATE TABLE IF NOT EXISTS music_tracks(list_id INTEGER NOT NULL, position INTEGER NOT NULL, path TEXT NOT NULL, PRIMARY KEY(list_id, position)); CREATE TABLE IF NOT EXISTS music_selection(path TEXT NOT NULL); CREATE TABLE IF NOT EXISTS music_playback(shuffle INTEGER NOT NULL, cursor INTEGER); CREATE TABLE IF NOT EXISTS music_resume(position INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS music_volume(percent INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS music_repeat(enabled INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS music_shuffle_order(indices TEXT NOT NULL);";

pub(super) fn load(path: &Path) -> io::Result<Session> {
    match fs::metadata(path) {
        Ok(meta) if meta.len() == 0 => return Ok(Session::default()),
        Ok(_) => (),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Session::default()),
        Err(error) => return Err(error),
    }
    let bytes = sqlite(
        path,
        true,
        "SELECT l.id,l.name,t.path FROM music_lists l LEFT JOIN music_tracks t ON t.list_id=l.id ORDER BY l.id,t.position;",
    )?;
    let rows: Vec<Row> = if bytes.is_empty() {
        Vec::new()
    } else {
        serde_json::from_slice(&bytes).map_err(io::Error::other)?
    };
    let mut state = Session::default();
    for row in rows {
        if row.id == 0 {
            state.queue.extend(row.path);
        } else {
            if state.playlists.last().is_none_or(|list| list.id != row.id) {
                state.playlists.push(Playlist {
                    id: row.id,
                    name: row.name,
                    tracks: Vec::new(),
                });
            }
            state.playlists.last_mut().unwrap().tracks.extend(row.path);
        }
    }
    let bytes = sqlite(path, true, "SELECT path FROM music_selection LIMIT 1;")?;
    if !bytes.is_empty() {
        let rows: Vec<Selection> = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        state.selected = rows.into_iter().next().map(|row| row.path);
    }
    if !sqlite(
        path,
        true,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name='music_playback';",
    )?
    .is_empty()
    {
        let bytes = sqlite(
            path,
            true,
            "SELECT shuffle,cursor FROM music_playback LIMIT 1;",
        )?;
        if !bytes.is_empty() {
            let rows: Vec<Playback> = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            if let Some(row) = rows.first() {
                state.shuffle = row.shuffle != 0;
                state.queue_cursor = row.cursor.filter(|index| *index < state.queue.len());
            }
        }
    }
    if !sqlite(
        path,
        true,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name='music_resume';",
    )?
    .is_empty()
    {
        let bytes = sqlite(path, true, "SELECT position FROM music_resume LIMIT 1;")?;
        if !bytes.is_empty() {
            let rows: Vec<Resume> = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            state.position_us = rows.first().map_or(0, |row| row.position);
        }
    }
    if !sqlite(
        path,
        true,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name='music_volume';",
    )?
    .is_empty()
    {
        let bytes = sqlite(path, true, "SELECT percent FROM music_volume LIMIT 1;")?;
        if !bytes.is_empty() {
            let rows: Vec<SavedVolume> =
                serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            state.volume_percent = rows.first().map(|row| row.percent.min(200));
        }
    }
    if !sqlite(
        path,
        true,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name='music_repeat';",
    )?
    .is_empty()
    {
        let bytes = sqlite(path, true, "SELECT enabled FROM music_repeat LIMIT 1;")?;
        if !bytes.is_empty() {
            let rows: Vec<SavedRepeat> =
                serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            state.repeat = rows.first().is_some_and(|row| row.enabled != 0);
        }
    }
    if !sqlite(
        path,
        true,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name='music_shuffle_order';",
    )?
    .is_empty()
    {
        let bytes = sqlite(
            path,
            true,
            "SELECT indices FROM music_shuffle_order LIMIT 1;",
        )?;
        if !bytes.is_empty() {
            let rows: Vec<SavedShuffleOrder> =
                serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            if let Some(row) = rows.first() {
                let order: Vec<usize> =
                    serde_json::from_str(&row.indices).map_err(io::Error::other)?;
                state.shuffle_order = Some(order.into());
            }
        }
    }
    Ok(state)
}

pub(super) fn save(path: &Path, state: &Session) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("music database directory"))?;
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(_) => (),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(error),
    }
    let mut sql = format!(
        "PRAGMA temp_store=MEMORY; PRAGMA journal_mode=PERSIST; BEGIN IMMEDIATE; {SCHEMA} DELETE FROM music_tracks; DELETE FROM music_lists; DELETE FROM music_selection; DELETE FROM music_playback; DELETE FROM music_resume; DELETE FROM music_volume; DELETE FROM music_repeat;"
    );
    let lists = std::iter::once((0, "Queue", &state.queue)).chain(
        state
            .playlists
            .iter()
            .map(|list| (list.id, list.name.as_str(), &list.tracks)),
    );
    for (id, name, tracks) in lists {
        write!(
            &mut sql,
            "INSERT INTO music_lists VALUES({id},{});",
            sql_text(name)
        )
        .unwrap();
        for (position, path) in tracks.iter().enumerate() {
            write!(
                &mut sql,
                "INSERT INTO music_tracks VALUES({id},{position},{});",
                sql_text(path)
            )
            .unwrap();
        }
    }
    append_playback(&mut sql, state);
    append_shuffle_order(&mut sql, state)?;
    sql.push_str("COMMIT;");
    sqlite(path, false, &sql)?;
    Ok(())
}

fn append_playback(sql: &mut String, state: &Session) {
    if let Some(path) = &state.selected {
        write!(
            sql,
            "INSERT INTO music_selection VALUES({});",
            sql_text(path)
        )
        .unwrap();
    }
    let cursor = state
        .queue_cursor
        .filter(|index| *index < state.queue.len())
        .map_or_else(|| "NULL".into(), |index| index.to_string());
    write!(
        sql,
        "INSERT INTO music_playback VALUES({},{});",
        u8::from(state.shuffle),
        cursor
    )
    .unwrap();
    write!(
        sql,
        "INSERT INTO music_resume VALUES({});",
        state.position_us.min(i64::MAX as u64)
    )
    .unwrap();
    write!(
        sql,
        "INSERT INTO music_repeat VALUES({});",
        u8::from(state.repeat)
    )
    .unwrap();
    if let Some(volume) = state.volume_percent {
        write!(sql, "INSERT INTO music_volume VALUES({});", volume.min(200)).unwrap();
    }
}

fn append_shuffle_order(sql: &mut String, state: &Session) -> io::Result<()> {
    sql.push_str("DELETE FROM music_shuffle_order;");
    if let Some(order) = &state.shuffle_order {
        let indices = serde_json::to_string(order.as_ref()).map_err(io::Error::other)?;
        write!(
            sql,
            "INSERT INTO music_shuffle_order VALUES({});",
            sql_text(&indices)
        )
        .unwrap();
    }
    Ok(())
}

pub(super) fn save_playback(path: &Path, state: &Session, order_changed: bool) -> io::Result<()> {
    if !path.is_file() {
        return save(path, state);
    }
    let mut sql = format!(
        "PRAGMA temp_store=MEMORY; PRAGMA journal_mode=PERSIST; BEGIN IMMEDIATE; {SCHEMA} DELETE FROM music_selection; DELETE FROM music_playback; DELETE FROM music_resume; DELETE FROM music_volume; DELETE FROM music_repeat;"
    );
    append_playback(&mut sql, state);
    if order_changed {
        append_shuffle_order(&mut sql, state)?;
    }
    sql.push_str("COMMIT;");
    sqlite(path, false, &sql)?;
    Ok(())
}

pub(super) fn save_resume(path: &Path, position: u64) -> io::Result<()> {
    let sql = format!(
        "PRAGMA temp_store=MEMORY; PRAGMA journal_mode=PERSIST; BEGIN IMMEDIATE; CREATE TABLE IF NOT EXISTS music_resume(position INTEGER NOT NULL); DELETE FROM music_resume; INSERT INTO music_resume VALUES({}); COMMIT;",
        position.min(i64::MAX as u64)
    );
    sqlite(path, false, &sql)?;
    Ok(())
}
