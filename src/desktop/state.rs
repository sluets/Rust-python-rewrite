//! Workspace-local launcher preferences and launch counts.
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs, io,
    io::Write as _,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const TABLE: &str = "CREATE TABLE IF NOT EXISTS apps (id TEXT PRIMARY KEY, favorite INTEGER NOT NULL DEFAULT 0, hidden INTEGER NOT NULL DEFAULT 0, launches INTEGER NOT NULL DEFAULT 0, last_used INTEGER NOT NULL DEFAULT 0);";
const WEBSITE_TABLE: &str =
    "CREATE TABLE IF NOT EXISTS websites (url TEXT PRIMARY KEY, visit_order INTEGER NOT NULL);";
const RECENT_WEBSITES: &str = "SELECT url FROM websites ORDER BY visit_order DESC LIMIT 100;";

#[derive(Deserialize)]
struct Website {
    url: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub(super) struct Preference {
    favorite: u8,
    hidden: u8,
    pub launches: u64,
    pub last_used: i64,
}

impl Preference {
    pub fn favorite(self) -> bool {
        self.favorite != 0
    }

    pub fn hidden(self) -> bool {
        self.hidden != 0
    }
}

#[derive(Deserialize)]
struct Row {
    id: String,
    #[serde(flatten)]
    preference: Preference,
}

#[derive(Default)]
struct Pending {
    favorite: Option<u8>,
    hidden: Option<u8>,
    launches: u64,
    last_used: i64,
}

#[derive(Default)]
pub(super) struct State {
    path: Option<PathBuf>,
    entries: BTreeMap<String, Preference>,
    pending: BTreeMap<String, Pending>,
    pub websites: Vec<String>,
    visited: Option<String>,
}

impl State {
    pub fn open(path: PathBuf) -> Self {
        match Self::read(&path) {
            Ok(entries) => Self {
                websites: Self::read_websites(&path).unwrap_or_else(|error| {
                    eprintln!("Launcher website history unavailable for this session: {error}");
                    Vec::new()
                }),
                path: Some(path),
                entries,
                ..Self::default()
            },
            Err(error) => {
                eprintln!("Launcher preferences unavailable for this session: {error}");
                Self::default()
            }
        }
    }

    pub fn get(&self, id: &str) -> Preference {
        self.entries.get(id).copied().unwrap_or_default()
    }

    pub fn toggle_favorite(&mut self, id: &str) {
        let preference = self.entries.entry(id.into()).or_default();
        preference.favorite = u8::from(!preference.favorite());
        self.pending.entry(id.into()).or_default().favorite = Some(preference.favorite);
    }

    pub fn toggle_hidden(&mut self, id: &str) {
        let preference = self.entries.entry(id.into()).or_default();
        preference.hidden = u8::from(!preference.hidden());
        self.pending.entry(id.into()).or_default().hidden = Some(preference.hidden);
    }

    pub fn launched(&mut self, id: &str, now: i64) {
        let pending = self.pending.entry(id.into()).or_default();
        pending.launches += 1;
        pending.last_used = now;
    }

    pub fn visited(&mut self, url: String) {
        self.visited = Some(url);
    }

    fn read(path: &Path) -> io::Result<BTreeMap<String, Preference>> {
        match fs::metadata(path) {
            Ok(metadata) if metadata.len() == 0 => return Ok(BTreeMap::new()),
            Ok(_) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(error) => return Err(error),
        }
        let output = sqlite(
            path,
            true,
            "SELECT id, favorite, hidden, launches, last_used FROM apps;",
        )?;
        if output.is_empty() {
            return Ok(BTreeMap::new());
        }
        let rows: Vec<Row> = serde_json::from_slice(&output).map_err(io::Error::other)?;
        Ok(rows
            .into_iter()
            .map(|row| (row.id, row.preference))
            .collect())
    }

    fn read_websites(path: &Path) -> io::Result<Vec<String>> {
        if !fs::metadata(path).is_ok_and(|metadata| metadata.len() > 0)
            || sqlite(
                path,
                true,
                "SELECT name FROM sqlite_schema WHERE name='websites' AND type='table';",
            )?
            .is_empty()
        {
            return Ok(Vec::new());
        }
        let output = sqlite(path, true, RECENT_WEBSITES)?;
        if output.is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<Website> = serde_json::from_slice(&output).map_err(io::Error::other)?;
        Ok(rows.into_iter().map(|website| website.url).collect())
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = self
            .path
            .as_deref()
            .filter(|_| !self.pending.is_empty() || self.visited.is_some())
        else {
            return Ok(());
        };
        fs::create_dir_all(path.parent().expect("launcher state directory"))?;
        // Some SQLite builds require an existing file for -nofollow. Create
        // it exclusively so an existing database or symlink stays intact.
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error),
        }
        // Keep the journal file rather than unlinking it. All temp data stays
        // in memory, and concurrent launches merge touched fields and counts.
        let mut sql = format!(
            "PRAGMA temp_store=MEMORY; PRAGMA journal_mode=PERSIST; BEGIN IMMEDIATE; {TABLE}"
        );
        for (id, pending) in &self.pending {
            let id = sql_text(id);
            let favorite = pending.favorite.unwrap_or(0);
            let hidden = pending.hidden.unwrap_or(0);
            let favorite_update = pending
                .favorite
                .map_or("apps.favorite", |_| "excluded.favorite");
            let hidden_update = pending.hidden.map_or("apps.hidden", |_| "excluded.hidden");
            write!(
                &mut sql,
                "INSERT INTO apps VALUES({id},{favorite},{hidden},{},{})                  ON CONFLICT(id) DO UPDATE SET favorite={favorite_update},                 hidden={hidden_update},launches=apps.launches+excluded.launches,                 last_used=MAX(apps.last_used,excluded.last_used);",
                pending.launches, pending.last_used,
            ).expect("write to String");
        }
        if let Some(url) = &self.visited {
            write!(
                &mut sql,
                "{WEBSITE_TABLE} INSERT INTO websites VALUES({}, (SELECT coalesce(MAX(visit_order), 0) + 1 FROM websites)) ON CONFLICT(url) DO UPDATE SET visit_order=excluded.visit_order;",
                sql_text(url),
            )
            .expect("write to String");
        }
        sql.push_str("COMMIT;");
        sqlite(path, false, &sql)?;
        Ok(())
    }
}

pub(crate) fn sqlite(path: &Path, readonly: bool, sql: &str) -> io::Result<Vec<u8>> {
    // SQLite's shell interprets a leading dot as a shell command. An
    // absolute filename also stays unambiguous when passed as an argument.
    let path = std::path::absolute(path)?;
    let mut command = Command::new("sqlite3");
    command.args([
        "-init",
        "/dev/null",
        "-batch",
        "-bail",
        "-json",
        "-nofollow",
        "-cmd",
        ".timeout 2000",
    ]);
    if readonly {
        command.arg("-readonly");
    }
    let output = if sql.len() < 64 * 1024 {
        command.arg(path).arg(sql).output()?
    } else {
        let mut child = command
            .arg(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let written = child
            .stdin
            .take()
            .expect("SQLite stdin")
            .write_all(sql.as_bytes());
        let output = child.wait_with_output()?;
        written?;
        output
    };
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

pub(crate) fn sql_text(id: &str) -> String {
    let mut encoded = String::from("CAST(X'");
    for byte in id.bytes() {
        write!(encoded, "{byte:02x}").expect("write to String");
    }
    encoded.push_str("' AS TEXT)");
    encoded
}

#[test]
fn preference_keys_cannot_change_sql_syntax() {
    assert_eq!(sql_text("a';"), "CAST(X'61273b' AS TEXT)");
    let mut state = State::default();
    state.toggle_favorite("a';");
    state.toggle_hidden("a';");
    state.launched("a';", 42);
    assert!(state.get("a';").favorite());
    assert!(state.get("a';").hidden());
    assert_eq!(state.pending["a';"].launches, 1);
}
