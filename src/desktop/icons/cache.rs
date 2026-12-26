//! Disposable launcher icon lookup results. Store only candidate indices,
//! never commands, history, bookmark contents or arbitrary image paths.
use super::Icons;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 1024 * 1024;
const VERSION: u8 = 1;

#[derive(Serialize, Deserialize, PartialEq)]
struct Directory {
    path: PathBuf,
    // Device, inode, modification and change timestamps including nanoseconds.
    stamp: Option<(u64, u64, i64, i64, i64, i64)>,
}

fn directories(icons: &Icons) -> io::Result<Vec<Directory>> {
    icons
        .locations
        .iter()
        .map(|path| {
            icons.record_probe();
            let stamp = match path.metadata() {
                Ok(m) => Some((
                    m.dev(),
                    m.ino(),
                    m.mtime(),
                    m.mtime_nsec(),
                    m.ctime(),
                    m.ctime_nsec(),
                )),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                    ) =>
                {
                    None
                }
                Err(e) => return Err(e),
            };
            Ok(Directory {
                path: path.clone(),
                stamp,
            })
        })
        .collect()
}

#[derive(Serialize, Deserialize, PartialEq)]
struct Saved {
    version: u8,
    directories: Vec<Directory>,
    choices: BTreeMap<String, Option<(usize, usize)>>,
}

#[derive(Default)]
pub(super) struct Cache {
    path: Option<PathBuf>,
    previous: Option<Vec<u8>>,
    saved: Option<Saved>,
    hits: usize,
}

fn cache_path() -> io::Result<PathBuf> {
    let root = std::env::current_dir()?;
    // Keep writes in the checkout, including when a desktop session exports
    // a user-wide XDG cache directory.
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && path.starts_with(&root))
        .unwrap_or_else(|| root.join("target/runtime-cache"));
    let dir = base.join("shell-lab");
    let mut current = root.clone();
    for part in dir
        .strip_prefix(&root)
        .map_err(io::Error::other)?
        .components()
    {
        let std::path::Component::Normal(name) = part else {
            return Err(io::Error::other("Invalid cache directory"));
        };
        current.push(name);
        if !current.exists() {
            match fs::DirBuilder::new().mode(0o700).create(&current) {
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
                _ => (),
            }
        }
        if !current.symlink_metadata()?.is_dir() {
            return Err(io::Error::other("Invalid cache directory"));
        }
    }
    Ok(dir.join("launcher-icons.json"))
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut data = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut data).ok()?;
    (data.len() as u64 <= MAX_BYTES).then_some(data)
}

impl Cache {
    pub fn load(icons: &Icons, rebuild: bool) -> Self {
        let Ok(path) = cache_path() else {
            return Self::default();
        };
        Self::load_at(icons, path, rebuild)
    }

    fn load_at(icons: &Icons, path: PathBuf, rebuild: bool) -> Self {
        let Ok(directories) = directories(icons) else {
            return Self::default();
        };
        let previous = read(&path);
        let saved = previous
            .as_deref()
            .filter(|_| !rebuild)
            .and_then(|bytes| serde_json::from_slice::<Saved>(bytes).ok())
            .filter(|cache| cache.version == VERSION && cache.directories == directories)
            .unwrap_or(Saved {
                version: VERSION,
                directories,
                choices: BTreeMap::new(),
            });
        Self {
            path: Some(path),
            previous,
            saved: Some(saved),
            hits: 0,
        }
    }

    pub fn lookup(&mut self, icons: &Icons, value: &str) -> Option<String> {
        let Some(saved) = &mut self.saved else {
            return icons.find(value);
        };
        if let Some(choice) = saved.choices.get(value) {
            if let Some(index) = choice {
                if let Some(path) = icons.candidate(value, *index) {
                    self.hits += 1;
                    return Some(path);
                }
            } else {
                self.hits += 1;
                return None;
            }
        }
        let found = icons.resolve(value);
        saved
            .choices
            .insert(value.to_owned(), found.as_ref().map(|(index, _)| *index));
        found.map(|(_, path)| path)
    }

    pub fn publish(self, icons: &Icons) {
        crate::startup::count("icon_cache_hits", self.hits);
        let (Some(path), Some(saved)) = (self.path, self.saved) else {
            return;
        };
        let Ok(bytes) = serde_json::to_vec(&saved) else {
            return;
        };
        if bytes.len() as u64 > MAX_BYTES || self.previous.as_ref() == Some(&bytes) {
            return;
        }
        // Skip a concurrent writer, a changed source or a newer generation.
        let Ok(lock) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path.with_extension("lock"))
        else {
            return;
        };
        if lock.try_lock().is_err()
            || read(&path) != self.previous
            || directories(icons).ok().as_ref() != Some(&saved.directories)
        {
            return;
        }
        let temp = path.with_extension(format!("tmp-{}", std::process::id()));
        let Ok(mut file) = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
        else {
            return;
        };
        if file
            .write_all(&bytes)
            .and_then(|_| file.sync_all())
            .and_then(|_| fs::rename(&temp, &path))
            .is_err()
        {
            let _ = fs::remove_file(&temp);
        }
    }
}

#[test]
fn cached_choices_revalidate_priority_misses_and_corruption() {
    let root = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("icon-cache-test-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let high = root.join("high");
    let low = root.join("low");
    fs::create_dir(&low).unwrap();
    fs::write(low.join("reader.png"), b"fixture").unwrap();
    let icons = Icons {
        locations: vec![high.clone(), low.clone()],
        probes: None,
    };
    let path = root.join("cache.json");
    let mut cache = Cache::load_at(&icons, path.clone(), false);
    assert_eq!(
        cache.lookup(&icons, "reader").unwrap(),
        low.join("reader.png").to_str().unwrap()
    );
    assert!(cache.lookup(&icons, "missing").is_none());
    cache.publish(&icons);
    let original = path.metadata().unwrap().ino();
    let mut cache = Cache::load_at(&icons, path.clone(), false);
    assert!(cache.lookup(&icons, "reader").is_some());
    assert!(cache.lookup(&icons, "missing").is_none());
    assert_eq!(cache.hits, 2);
    cache.publish(&icons);
    assert_eq!(original, path.metadata().unwrap().ino());
    fs::create_dir(&high).unwrap();
    fs::write(high.join("reader.svg"), b"fixture").unwrap();
    fs::write(high.join("missing.png"), b"fixture").unwrap();
    let mut cache = Cache::load_at(&icons, path.clone(), false);
    assert_eq!(
        cache.lookup(&icons, "reader").unwrap(),
        high.join("reader.svg").to_str().unwrap()
    );
    assert!(cache.lookup(&icons, "missing").is_some());
    assert_eq!(cache.hits, 0);
    cache.publish(&icons);
    for invalid in [b"broken".as_slice(), b"{\"version\":255}"] {
        fs::write(&path, invalid).unwrap();
        let mut cache = Cache::load_at(&icons, path.clone(), false);
        assert!(cache.lookup(&icons, "reader").is_some());
        assert_eq!(cache.hits, 0);
        cache.publish(&icons);
        assert!(serde_json::from_slice::<Saved>(&fs::read(&path).unwrap()).is_ok());
    }
    fs::remove_dir_all(root).unwrap();
}
