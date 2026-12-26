//! Resolve desktop entry icons through XDG icon themes and pixmaps.
use std::{
    cell::Cell,
    collections::HashSet,
    env, fs,
    path::{Component, Path, PathBuf},
};

mod cache;
const EXTENSIONS: [&str; 5] = ["svg", "png", "webp", "jpg", "jpeg"];

pub(crate) struct Icons {
    locations: Vec<PathBuf>,
    probes: Option<Cell<usize>>,
}

impl Icons {
    pub fn open() -> Self {
        let theme = env::var("SHELL_LAB_ICON_THEME").unwrap_or_else(|_| "hicolor".into());
        Self::themed(&theme, &[])
    }

    pub fn themed(theme: &str, preferred: &[&str]) -> Self {
        let home = env::var_os("HOME").map(PathBuf::from);
        let local = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| home.as_ref().map(|home| home.join(".local/share")));
        let system = env::var_os("XDG_DATA_DIRS")
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        let data: Vec<_> = local
            .into_iter()
            .chain(env::split_paths(&system).filter(|path| path.is_absolute()))
            .collect();
        let roots: Vec<_> = home
            .into_iter()
            .map(|home| home.join(".icons"))
            .chain(data.iter().map(|path| path.join("icons")))
            .collect();
        let mut icons = Self {
            locations: Vec::new(),
            probes: crate::startup::enabled().then(Cell::default),
        };
        let mut seen = HashSet::new();
        icons.add_theme(&roots, theme, preferred, &mut seen);
        icons.add_theme(&roots, "hicolor", preferred, &mut seen);
        icons.locations.extend(roots);
        icons
            .locations
            .extend(data.iter().map(|path| path.join("pixmaps")));
        icons
    }

    fn add_theme(
        &mut self,
        roots: &[PathBuf],
        theme: &str,
        preferred: &[&str],
        seen: &mut HashSet<String>,
    ) {
        if !plain_name(theme) || seen.len() >= 16 || !seen.insert(theme.into()) {
            return;
        }
        let mut inherited = Vec::new();
        for root in roots {
            let theme_dir = root.join(theme);
            self.locations
                .extend(preferred.iter().map(|path| theme_dir.join(path)));
            for relative in [
                "48x48/apps",
                "scalable/apps",
                "32x32/apps",
                "64x64/apps",
                "256x256/apps",
            ] {
                self.locations.push(theme_dir.join(relative));
            }
            let index = theme_dir.join("index.theme");
            self.record_probe();
            if !index
                .metadata()
                .is_ok_and(|metadata| metadata.is_file() && metadata.len() <= 1_048_576)
            {
                continue;
            }
            let Ok(config) = fs::read_to_string(index) else {
                continue;
            };
            let (directories, parents) = theme_header(&config);
            for directory in directories {
                let path = Path::new(directory);
                if !directory.is_empty()
                    && path
                        .components()
                        .all(|part| matches!(part, Component::Normal(_)))
                {
                    self.locations.push(theme_dir.join(path));
                }
            }
            inherited.extend(parents.into_iter().map(str::to_owned));
        }
        for parent in inherited {
            self.add_theme(roots, &parent, preferred, seen);
        }
    }

    fn record_probe(&self) {
        if let Some(probes) = &self.probes {
            probes.set(probes.get() + 1);
        }
    }

    pub(super) fn report_probes(&self) {
        if let Some(probes) = &self.probes {
            crate::startup::count("icon_filesystem_probes", probes.get());
            crate::startup::count("icon_search_locations", self.locations.len());
        }
    }

    pub fn find(&self, value: &str) -> Option<String> {
        let path = Path::new(value);
        if path.is_absolute() {
            return supported(path)
                .then_some(path)
                .filter(|path| {
                    self.record_probe();
                    path.is_file()
                })
                .and_then(Path::to_str)
                .map(str::to_owned);
        }
        if !plain_name(value) {
            return None;
        }
        self.resolve(value).map(|(_, path)| path)
    }

    fn resolve(&self, value: &str) -> Option<((usize, usize), String)> {
        let extensions = if supported(Path::new(value)) {
            1
        } else {
            EXTENSIONS.len()
        };
        for location in 0..self.locations.len() {
            for extension in 0..extensions {
                let choice = (location, extension);
                if let Some(path) = self.candidate(value, choice) {
                    return Some((choice, path));
                }
            }
        }
        None
    }

    fn candidate(&self, value: &str, (location, extension): (usize, usize)) -> Option<String> {
        let directory = self.locations.get(location)?;
        let suffix = EXTENSIONS.get(extension)?;
        let candidate = if supported(Path::new(value)) {
            directory.join(value)
        } else {
            directory.join(format!("{value}.{suffix}"))
        };
        self.record_probe();
        candidate
            .is_file()
            .then_some(candidate.as_path())?
            .to_str()
            .map(str::to_owned)
    }

    pub(super) fn catalog_icons(
        &self,
        entries: &[super::Entry],
        rebuild: bool,
    ) -> Vec<Option<String>> {
        let mut cache = cache::Cache::load(self, rebuild);
        let icons = entries
            .iter()
            .map(|entry| {
                let value = entry.icon.as_deref()?;
                if entry.builtin.is_some() {
                    Some(value.to_owned())
                } else if !plain_name(value) {
                    self.find(value)
                } else {
                    cache.lookup(self, value)
                }
            })
            .collect();
        cache.publish(self);
        icons
    }
}

fn theme_header(text: &str) -> (Vec<&str>, Vec<&str>) {
    let mut inside = false;
    let mut directories = Vec::new();
    let mut parents = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[Icon Theme]";
        } else if inside && let Some((key, value)) = line.split_once('=') {
            let values = value
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty());
            match key.trim() {
                "Directories" | "ScaledDirectories" => directories.extend(values),
                "Inherits" => parents.extend(values),
                _ => (),
            }
        }
    }
    (directories, parents)
}

fn supported(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|value| value.to_str()),
        Some("svg" | "png" | "webp" | "jpg" | "jpeg")
    )
}

fn plain_name(name: &str) -> bool {
    Path::new(name).file_name().and_then(|name| name.to_str()) == Some(name) && !name.is_empty()
}

#[test]
fn icon_theme_paths_keep_header_entries_and_reject_traversal() {
    assert!(plain_name("org.example.Reader"));
    assert!(!plain_name("../escape"));
    assert!(!plain_name("/etc/passwd"));
    let (sizes, parents) = theme_header(
        "[Icon Theme]\nDirectories=48x48/apps\nInherits=other,hicolor\n[48x48/apps]\nInherits=ignored\n",
    );
    assert_eq!(sizes, ["48x48/apps"]);
    assert_eq!(parents, ["other", "hicolor"]);
}
