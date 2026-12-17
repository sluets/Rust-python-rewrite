//! Narrow GIO desktop-app boundary. No GTK types or display connection.
use super::{Entry, display_text};
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    ptr,
    sync::OnceLock,
};

type App = *mut c_void;
type AppString = unsafe extern "C" fn(App) -> *const c_char;
type Unref = unsafe extern "C" fn(App);

#[repr(C)]
struct ListNode {
    data: App,
    next: *mut ListNode,
    prev: *mut ListNode,
}

#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: *mut c_char,
}

struct Api {
    _library: Library,
    all: unsafe extern "C" fn() -> *mut ListNode,
    free_list: unsafe extern "C" fn(*mut ListNode, Option<Unref>),
    unref: Unref,
    desktop_type: unsafe extern "C" fn() -> usize,
    has_type: unsafe extern "C" fn(App, usize) -> c_int,
    should_show: unsafe extern "C" fn(App) -> c_int,
    desktop_boolean: unsafe extern "C" fn(App, *const c_char) -> c_int,
    desktop_string: unsafe extern "C" fn(App, *const c_char) -> *mut c_char,
    free: unsafe extern "C" fn(App),
    id: AppString,
    name: AppString,
    description: AppString,
    filename: AppString,
    command: AppString,
    startup_class: AppString,
    launch: unsafe extern "C" fn(App, *mut ListNode, App, *mut *mut GError) -> c_int,
    launch_uri: unsafe extern "C" fn(*const c_char, App, *mut *mut GError) -> c_int,
    free_error: unsafe extern "C" fn(*mut GError),
    key_file_new: unsafe extern "C" fn() -> App,
    key_file_unref: unsafe extern "C" fn(App),
    key_file_load: unsafe extern "C" fn(App, *const c_char, c_int, *mut *mut GError) -> c_int,
    key_file_string: unsafe extern "C" fn(App, *const c_char, *const c_char, *const c_char),
    key_file_boolean: unsafe extern "C" fn(App, *const c_char, *const c_char, c_int),
    from_key_file: unsafe extern "C" fn(App) -> App,
}

impl Api {
    fn load() -> Result<Self, libloading::Error> {
        // SAFETY: this is the system GIO ABI. Each function pointer's signature
        // matches its C declaration. The library stays loaded with the API.
        unsafe {
            let library = Library::new("libgio-2.0.so.0")?;
            macro_rules! symbol {
                ($name:literal) => {
                    *library.get(concat!($name, "\0").as_bytes())?
                };
            }
            Ok(Self {
                all: symbol!("g_app_info_get_all"),
                free_list: symbol!("g_list_free_full"),
                unref: symbol!("g_object_unref"),
                desktop_type: symbol!("g_desktop_app_info_get_type"),
                has_type: symbol!("g_type_check_instance_is_a"),
                should_show: symbol!("g_app_info_should_show"),
                desktop_boolean: symbol!("g_desktop_app_info_get_boolean"),
                desktop_string: symbol!("g_desktop_app_info_get_string"),
                free: symbol!("g_free"),
                id: symbol!("g_app_info_get_id"),
                name: symbol!("g_app_info_get_display_name"),
                description: symbol!("g_app_info_get_description"),
                filename: symbol!("g_desktop_app_info_get_filename"),
                command: symbol!("g_app_info_get_commandline"),
                startup_class: symbol!("g_desktop_app_info_get_startup_wm_class"),
                launch: symbol!("g_app_info_launch"),
                launch_uri: symbol!("g_app_info_launch_default_for_uri"),
                free_error: symbol!("g_error_free"),
                key_file_new: symbol!("g_key_file_new"),
                key_file_unref: symbol!("g_key_file_unref"),
                key_file_load: symbol!("g_key_file_load_from_file"),
                key_file_string: symbol!("g_key_file_set_string"),
                key_file_boolean: symbol!("g_key_file_set_boolean"),
                from_key_file: symbol!("g_desktop_app_info_new_from_keyfile"),
                _library: library,
            })
        }
    }

    fn list(&self) -> AppList<'_> {
        // SAFETY: GIO transfers the list and an owned reference to each item.
        AppList {
            api: self,
            head: unsafe { (self.all)() },
        }
    }

    fn entry(&self, app: App) -> Option<Entry> {
        // SAFETY: the application is borrowed from a live AppList. GIO's
        // returned C strings are borrowed and copied before that list is freed.
        unsafe {
            if app.is_null()
                || (self.has_type)(app, (self.desktop_type)()) == 0
                || (self.should_show)(app) == 0
            {
                return None;
            }
            let id = CStr::from_ptr(non_null((self.id)(app))?)
                .to_string_lossy()
                .into_owned();
            let name = display_text(&CStr::from_ptr(non_null((self.name)(app))?).to_string_lossy());
            if id.is_empty() || name.is_empty() {
                return None;
            }
            let path = CStr::from_ptr(non_null((self.filename)(app))?)
                .to_bytes()
                .to_vec();
            let command = non_null((self.command)(app))
                .map(|command| CStr::from_ptr(command).to_bytes().to_vec())
                .unwrap_or_default();
            let description = non_null((self.description)(app))
                .map(|description| display_text(&CStr::from_ptr(description).to_string_lossy()))
                .filter(|description| !description.is_empty())
                .unwrap_or_else(|| id.trim_end_matches(".desktop").to_owned());
            let startup_class = non_null((self.startup_class)(app))
                .map(|class| CStr::from_ptr(class).to_string_lossy().into_owned())
                .filter(|class| !class.is_empty());
            let icon = (self.desktop_string)(app, c"Icon".as_ptr());
            let icon = if icon.is_null() {
                None
            } else {
                let owned = CStr::from_ptr(icon).to_string_lossy().into_owned();
                (self.free)(icon.cast());
                Some(owned)
            };
            Some(Entry {
                id,
                name,
                path,
                command,
                detail: description,
                startup_class,
                terminal: (self.desktop_boolean)(app, c"Terminal".as_ptr()) != 0,
                icon,
                bookmark: None,
                builtin: None,
            })
        }
    }
}

fn non_null(pointer: *const c_char) -> Option<*const c_char> {
    (!pointer.is_null()).then_some(pointer)
}

struct AppList<'a> {
    api: &'a Api,
    head: *mut ListNode,
}

impl AppList<'_> {
    fn iter(&self) -> impl Iterator<Item = App> + '_ {
        let mut next = self.head;
        std::iter::from_fn(move || {
            // SAFETY: AppList owns the entire list for this iterator's lifetime.
            let node = unsafe { next.as_ref()? };
            next = node.next;
            Some(node.data)
        })
    }
}

impl Drop for AppList<'_> {
    fn drop(&mut self) {
        // SAFETY: the list and each application reference are released once.
        unsafe { (self.api.free_list)(self.head, Some(self.api.unref)) };
    }
}

fn api() -> io::Result<&'static Api> {
    // GObject types can retain function pointers, so keep GIO loaded for the
    // life of this process once the optional applications mode uses it.
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(|| Api::load().map_err(|error| format!("Desktop catalog unavailable: {error}")))
        .as_ref()
        .map_err(|error| io::Error::other(error.clone()))
}

pub(super) fn entries() -> io::Result<Vec<Entry>> {
    let api = api()?;
    Ok(api.list().iter().filter_map(|app| api.entry(app)).collect())
}

pub(super) fn reuse_open_window(selected: &Entry) -> io::Result<bool> {
    // A terminal entry normally shares Kitty's generic window class.
    if selected.terminal {
        return Ok(false);
    }
    validate_entry(selected)?;
    crate::hyprland::windows::focus_application(&selected.id, selected.startup_class.as_deref())
}

pub(super) fn validate_entry(selected: &Entry) -> io::Result<()> {
    if !entries()?.contains(selected) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Application entry changed or is no longer available",
        ));
    }
    Ok(())
}

pub(super) fn launch(selected: &Entry) -> io::Result<()> {
    let api = api()?;
    let apps = api.list();
    let current = apps
        .iter()
        .find(|&app| api.entry(app).as_ref() == Some(selected))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Application entry changed or is no longer available",
            )
        })?;
    if selected.terminal {
        let kitty = kitty_path().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Kitty is required for this terminal entry",
            )
        })?;
        return launch_terminal(api, selected, &kitty);
    }
    launch_app(api, current)
}

fn launch_app(api: &Api, current: App) -> io::Result<()> {
    let mut error = ptr::null_mut();
    // SAFETY: current is a live desktop-app object, no documents or context are
    // supplied, and GIO transfers an error allocation only on failure.
    unsafe {
        let accepted = (api.launch)(current, ptr::null_mut(), ptr::null_mut(), &mut error);
        if !error.is_null() {
            let message = non_null((*error).message)
                .map(|message| CStr::from_ptr(message).to_string_lossy().into_owned());
            (api.free_error)(error);
            return Err(io::Error::other(
                message.unwrap_or_else(|| "Application launch failed".into()),
            ));
        }
        if accepted == 0 {
            return Err(io::Error::other("Application launch failed"));
        }
    }
    Ok(())
}

pub(super) fn launch_url(url: &str) -> io::Result<()> {
    let uri = CString::new(url).map_err(io::Error::other)?;
    let api = api()?;
    let mut error = ptr::null_mut();
    // SAFETY: URI storage remains live for the call. The launch context is
    // optional and any returned GError must be released by this caller.
    unsafe {
        let accepted = (api.launch_uri)(uri.as_ptr(), ptr::null_mut(), &mut error);
        if !error.is_null() {
            (api.free_error)(error);
        }
        if accepted == 0 {
            return Err(io::Error::other("No browser accepted the URL"));
        }
    }
    eprintln!("Web URL activation accepted");
    Ok(())
}

fn kitty_path() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|directory| directory.is_absolute())
        .find_map(|directory| {
            let kitty = directory.join("kitty");
            let metadata = kitty.metadata().ok()?;
            (metadata.is_file() && metadata.permissions().mode() & 0o111 != 0).then_some(kitty)
        })
}

fn exec_atom(argument: &str) -> String {
    // GIO expands desktop field codes before parsing Exec into an argument
    // vector. Protect a literal percent and quote one argument for that parser.
    format!("'{}'", argument.replace('%', "%%").replace('\'', "'\\''"))
}

fn terminal_exec(kitty: &str, original: &str, desktop_file: &str) -> String {
    let mut command = format!("{} -- ", exec_atom(kitty));
    let mut original = original.chars();
    while let Some(character) = original.next() {
        if character != '%' {
            command.push(character);
            continue;
        }
        match original.next() {
            Some('k') => command.push_str(&exec_atom(desktop_file)),
            Some(field) => {
                command.push('%');
                command.push(field);
            }
            None => command.push('%'),
        }
    }
    command
}

fn launch_terminal(api: &Api, selected: &Entry, kitty: &Path) -> io::Result<()> {
    let desktop = std::str::from_utf8(&selected.path).map_err(io::Error::other)?;
    let original = std::str::from_utf8(&selected.command).map_err(io::Error::other)?;
    let kitty = kitty
        .to_str()
        .ok_or_else(|| io::Error::other("Kitty path is not UTF-8"))?;
    if original.trim().is_empty() {
        return Err(io::Error::other("The terminal entry has no Exec command"));
    }
    let filename = CString::new(desktop).map_err(io::Error::other)?;
    let command =
        CString::new(terminal_exec(kitty, original, desktop)).map_err(io::Error::other)?;
    let group = c"Desktop Entry";
    let mut error = ptr::null_mut();
    // SAFETY: the key file is owned here and each C string stays live for the
    // corresponding call. The new desktop entry owns its copied metadata.
    unsafe {
        let file = (api.key_file_new)();
        if file.is_null() {
            return Err(io::Error::other("Could not allocate a terminal entry"));
        }
        let loaded = (api.key_file_load)(file, filename.as_ptr(), 0, &mut error);
        if loaded == 0 {
            (api.key_file_unref)(file);
            if !error.is_null() {
                (api.free_error)(error);
            }
            return Err(io::Error::other(
                "The terminal desktop entry could not be read",
            ));
        }
        (api.key_file_string)(file, group.as_ptr(), c"Exec".as_ptr(), command.as_ptr());
        (api.key_file_boolean)(file, group.as_ptr(), c"Terminal".as_ptr(), 0);
        (api.key_file_boolean)(file, group.as_ptr(), c"DBusActivatable".as_ptr(), 0);
        let terminal = (api.from_key_file)(file);
        (api.key_file_unref)(file);
        if terminal.is_null() {
            return Err(io::Error::other(
                "The terminal desktop entry could not be prepared",
            ));
        }
        let result = launch_app(api, terminal);
        (api.unref)(terminal);
        result
    }
}

#[test]
fn kitty_wrapper_preserves_gio_field_codes_and_the_original_entry_path() {
    let command = terminal_exec("/usr/bin/kitty", "demo %f %% %k", "/a b/o'k.desktop");
    assert_eq!(
        command,
        "'/usr/bin/kitty' -- demo %f %% '/a b/o'\\''k.desktop'"
    );
}
