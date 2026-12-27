//! Native GIO boundary for the MPRIS worker. GIO owns the signal subscriptions
//! and the per-player property cache. All proxies stay on the worker thread.
use super::{Position, Reading, position::artwork_path};
use libloading::Library;
use std::{
    collections::BTreeMap,
    ffi::{CStr, CString, c_char, c_int, c_uint, c_void},
    ptr,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

type Handle = *mut c_void;
type Str = *const c_char;
type Signal = unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle);
const NO_AUTO_START: c_int = 1;
const PROXY_NO_AUTO_START: c_int = 1 << 2;
const PROXY_GET_INVALIDATED: c_int = 1 << 3;
const MATCH_ARG0_NAMESPACE: c_int = 1 << 1;
const DBUS_PATH: &CStr = c"/org/freedesktop/DBus";
const DBUS: &CStr = c"org.freedesktop.DBus";
const PLAYER_PATH: &CStr = c"/org/mpris/MediaPlayer2";
const PLAYER: &CStr = c"org.mpris.MediaPlayer2.Player";

fn music_candidate(name: &str) -> bool {
    let Some(player) = name.strip_prefix("org.mpris.MediaPlayer2.") else {
        return false;
    };
    // Browser MPRIS names commonly include a per-instance suffix. Exclude
    // them before creating proxies or counting the discovery limit.
    let application = player
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    !application.is_empty()
        && !matches!(
            application.as_str(),
            "firefox"
                | "firefox-esr"
                | "firefox-nightly"
                | "librewolf"
                | "floorp"
                | "zen"
                | "chromium"
                | "chrome"
                | "google-chrome"
                | "brave"
                | "vivaldi"
                | "opera"
                | "microsoft-edge"
                | "edge"
        )
}

fn is_spotify(name: &str) -> bool {
    name.strip_prefix("org.mpris.MediaPlayer2.")
        .is_some_and(|app| {
            app.split('.')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("spotify"))
        })
}

#[test]
fn browser_names_are_excluded_before_discovery() {
    for player in [
        "firefox.instance123",
        "Firefox",
        "firefox-esr",
        "chromium.instance42",
        "brave",
        "google-chrome",
    ] {
        assert!(!music_candidate(&format!(
            "org.mpris.MediaPlayer2.{player}"
        )));
    }
    for player in ["tauon", "spotify", "vlc", "ShellLabFixture"] {
        assert!(music_candidate(&format!("org.mpris.MediaPlayer2.{player}")));
    }
    assert!(!music_candidate("org.freedesktop.DBus"));
}

macro_rules! api {
    ($($field:ident: $symbol:literal => $ty:ty),+ $(,)?) => {
        struct Api {
            _library: Library,
            $($field: $ty,)+
        }
        impl Api {
            fn load() -> Result<Self, libloading::Error> {
                // SAFETY: the signatures below match the installed GLib/GIO C
                // headers. The process-wide API retains the shared library.
                unsafe {
                    let library = Library::new("libgio-2.0.so.0")?;
                    Ok(Self {
                        $($field: *library.get(concat!($symbol, "\0").as_bytes())?,)+
                        _library: library,
                    })
                }
            }
        }
    };
}

api! {
    context_new: "g_main_context_new" => unsafe extern "C" fn() -> Handle,
    context_unref: "g_main_context_unref" => unsafe extern "C" fn(Handle),
    context_push: "g_main_context_push_thread_default" => unsafe extern "C" fn(Handle),
    context_pop: "g_main_context_pop_thread_default" => unsafe extern "C" fn(Handle),
    context_iteration: "g_main_context_iteration" => unsafe extern "C" fn(Handle, c_int) -> c_int,
    context_wakeup: "g_main_context_wakeup" => unsafe extern "C" fn(Handle),
    connect: "g_dbus_connection_new_for_address_sync" => unsafe extern "C" fn(Str, c_int, Handle, Handle, *mut Handle) -> Handle,
    closed: "g_dbus_connection_is_closed" => unsafe extern "C" fn(Handle) -> c_int,
    close: "g_dbus_connection_close_sync" => unsafe extern "C" fn(Handle, Handle, *mut Handle) -> c_int,
    exit_on_close: "g_dbus_connection_set_exit_on_close" => unsafe extern "C" fn(Handle, c_int),
    call: "g_dbus_connection_call_sync" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, c_int, c_int, Handle, *mut Handle) -> Handle,
    subscribe: "g_dbus_connection_signal_subscribe" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Str, c_int, Signal, Handle, Option<unsafe extern "C" fn(Handle)>) -> c_uint,
    unsubscribe: "g_dbus_connection_signal_unsubscribe" => unsafe extern "C" fn(Handle, c_uint),
    proxy_new: "g_dbus_proxy_new_sync" => unsafe extern "C" fn(Handle, c_int, Handle, Str, Str, Str, Handle, *mut Handle) -> Handle,
    owner: "g_dbus_proxy_get_name_owner" => unsafe extern "C" fn(Handle) -> *mut c_char,
    property: "g_dbus_proxy_get_cached_property" => unsafe extern "C" fn(Handle, Str) -> Handle,
    object_unref: "g_object_unref" => unsafe extern "C" fn(Handle),
    free: "g_free" => unsafe extern "C" fn(Handle),
    variant_unref: "g_variant_unref" => unsafe extern "C" fn(Handle),
    variant_is: "g_variant_is_of_type" => unsafe extern "C" fn(Handle, Str) -> c_int,
    variant_string: "g_variant_get_string" => unsafe extern "C" fn(Handle, *mut usize) -> Str,
    variant_bool: "g_variant_get_boolean" => unsafe extern "C" fn(Handle) -> c_int,
    variant_i64: "g_variant_get_int64" => unsafe extern "C" fn(Handle) -> i64,
    variant_u64: "g_variant_get_uint64" => unsafe extern "C" fn(Handle) -> u64,
    object_path: "g_variant_is_object_path" => unsafe extern "C" fn(Str) -> c_int,
    variant_double: "g_variant_get_double" => unsafe extern "C" fn(Handle) -> f64,
    variant_inner: "g_variant_get_variant" => unsafe extern "C" fn(Handle) -> Handle,
    new_string: "g_variant_new_string" => unsafe extern "C" fn(Str) -> Handle,
    new_object_path: "g_variant_new_object_path" => unsafe extern "C" fn(Str) -> Handle,
    new_double: "g_variant_new_double" => unsafe extern "C" fn(f64) -> Handle,
    new_variant: "g_variant_new_variant" => unsafe extern "C" fn(Handle) -> Handle,
    new_i64: "g_variant_new_int64" => unsafe extern "C" fn(i64) -> Handle,
    new_tuple: "g_variant_new_tuple" => unsafe extern "C" fn(*const Handle, usize) -> Handle,
    variant_child: "g_variant_get_child_value" => unsafe extern "C" fn(Handle, usize) -> Handle,
    variant_len: "g_variant_n_children" => unsafe extern "C" fn(Handle) -> usize,
    variant_lookup: "g_variant_lookup_value" => unsafe extern "C" fn(Handle, Str, Str) -> Handle,
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        Api::load()
            .map_err(|e| eprintln!("MPRIS GIO unavailable: {e}"))
            .ok()
    })
    .as_ref()
}

pub(crate) struct Context(Handle);
// SAFETY: GMainContext is explicitly thread-safe. Only the worker acquires and
// iterates it; the GUI may wake it or release its shared ownership.
unsafe impl Send for Context {}
unsafe impl Sync for Context {}

impl Context {
    pub(crate) fn new() -> Option<Self> {
        // SAFETY: creates a new owned context.
        Some(Self(unsafe { (api()?.context_new)() }))
    }

    pub(crate) fn wake(&self) {
        // SAFETY: context lives as long as the Arc that owns it.
        unsafe { (api().unwrap().context_wakeup)(self.0) }
    }

    pub(crate) fn iterate(&self) {
        // SAFETY: only the worker calls iterate, with this context pushed.
        unsafe { (api().unwrap().context_iteration)(self.0, 1) };
    }

    pub(crate) fn drain_pending(&self) {
        // SAFETY: the owning worker still has this context pushed. Bound the
        // nonblocking dispatches so pending sources cannot delay shutdown.
        for _ in 0..32 {
            if unsafe { (api().unwrap().context_iteration)(self.0, 0) } == 0 {
                break;
            }
        }
    }

    pub(crate) fn enter(&self) -> ContextGuard<'_> {
        // SAFETY: the matching guard pops on this same worker thread.
        unsafe { (api().unwrap().context_push)(self.0) };
        ContextGuard(self)
    }
    pub(crate) fn raw(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe { (api().unwrap().context_unref)(self.0) }
    }
}

pub(crate) struct ContextGuard<'a>(&'a Context);
impl Drop for ContextGuard<'_> {
    fn drop(&mut self) {
        unsafe { (api().unwrap().context_pop)(self.0.0) }
    }
}

struct Object(Handle);
impl Object {
    fn from_owned(handle: Handle) -> Option<Self> {
        if handle.is_null() {
            None
        } else {
            Some(Self(handle))
        }
    }
}
impl Drop for Object {
    fn drop(&mut self) {
        unsafe { (api().unwrap().object_unref)(self.0) }
    }
}

/// Each worker owns a fresh, private connection. A lost session bus must not
/// terminate the process or leave a shared, closed GIO singleton behind.
pub(crate) struct SessionConnection(Handle);
impl SessionConnection {
    pub(crate) fn connect() -> Option<Self> {
        let api = api()?;
        let address = CString::new(std::env::var("DBUS_SESSION_BUS_ADDRESS").ok()?).ok()?;
        // AUTHENTICATION_CLIENT | MESSAGE_BUS_CONNECTION. Never auto-start a bus.
        let connection = unsafe {
            (api.connect)(
                address.as_ptr(),
                (1 << 0) | (1 << 3),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if connection.is_null() {
            return None;
        }
        unsafe { (api.exit_on_close)(connection, 0) };
        Some(Self(connection))
    }
    pub(crate) fn raw(&self) -> Handle {
        self.0
    }
    pub(crate) fn closed(&self) -> bool {
        unsafe { (api().unwrap().closed)(self.0) != 0 }
    }
}
impl Drop for SessionConnection {
    fn drop(&mut self) {
        let api = api().unwrap();
        // The worker has removed all registrations and subscriptions. Close
        // the private transport before releasing its owned object reference.
        if !self.closed() {
            unsafe { (api.close)(self.0, ptr::null_mut(), ptr::null_mut()) };
        }
        unsafe { (api.object_unref)(self.0) };
    }
}

struct Variant(Handle);
impl Variant {
    fn from_owned(handle: Handle) -> Option<Self> {
        if handle.is_null() {
            None
        } else {
            Some(Self(handle))
        }
    }
    fn is(&self, signature: &CStr) -> bool {
        unsafe { (api().unwrap().variant_is)(self.0, signature.as_ptr()) != 0 }
    }
    fn string(&self) -> Option<String> {
        if !self.is(c"s") && !self.is(c"o") {
            return None;
        }
        // SAFETY: the type is checked, and the string is copied while the
        // owning variant remains alive.
        Some(
            unsafe { CStr::from_ptr((api().unwrap().variant_string)(self.0, ptr::null_mut())) }
                .to_string_lossy()
                .into_owned(),
        )
    }
    fn boolean(&self) -> bool {
        self.is(c"b") && unsafe { (api().unwrap().variant_bool)(self.0) != 0 }
    }
    fn integer(&self) -> Option<i64> {
        self.is(c"x")
            .then(|| unsafe { (api().unwrap().variant_i64)(self.0) })
    }
    fn double(&self) -> Option<f64> {
        self.is(c"d")
            .then(|| unsafe { (api().unwrap().variant_double)(self.0) })
    }
    fn inner(&self) -> Option<Self> {
        if !self.is(c"v") {
            return None;
        }
        Self::from_owned(unsafe { (api().unwrap().variant_inner)(self.0) })
    }
    fn child(&self, index: usize) -> Option<Self> {
        // Only tuple/array callers use this method.
        if index >= unsafe { (api().unwrap().variant_len)(self.0) } {
            return None;
        }
        Self::from_owned(unsafe { (api().unwrap().variant_child)(self.0, index) })
    }
    fn strings(&self) -> Vec<String> {
        if !self.is(c"as") {
            return Vec::new();
        }
        let count = unsafe { (api().unwrap().variant_len)(self.0) };
        (0..count)
            .filter_map(|index| self.child(index)?.string())
            .collect()
    }
    fn lookup(&self, key: &CStr, signature: &CStr) -> Option<Self> {
        if !self.is(c"a{sv}") {
            return None;
        }
        Self::from_owned(unsafe {
            (api().unwrap().variant_lookup)(self.0, key.as_ptr(), signature.as_ptr())
        })
    }
}
impl Drop for Variant {
    fn drop(&mut self) {
        unsafe { (api().unwrap().variant_unref)(self.0) }
    }
}

struct Proxy(Object, bool);
impl Proxy {
    fn property(&self, key: &CStr) -> Option<Variant> {
        Variant::from_owned(unsafe { (api().unwrap().property)(self.0.0, key.as_ptr()) })
    }
    fn reading(&self) -> Option<Reading> {
        // g_dbus_proxy_get_name_owner returns an owned string.
        let owner = unsafe { (api().unwrap().owner)(self.0.0) };
        if owner.is_null() {
            return None;
        }
        let name = unsafe { CStr::from_ptr(owner) }
            .to_string_lossy()
            .into_owned();
        unsafe { (api().unwrap().free)(owner.cast()) };
        let status = self.property(c"PlaybackStatus")?.string()?;
        let playing = status == "Playing";
        let rate = self
            .property(c"Rate")
            .and_then(|v| v.double())
            .filter(|value| value.is_finite() && *value > 0.)
            .unwrap_or(1.);
        let rate_milli = (rate * 1000.).round().clamp(1., u32::MAX as f64) as u32;
        let flag = |key| self.property(key).is_some_and(|v| v.boolean());
        let control = flag(c"CanControl");
        let metadata = self.property(c"Metadata");
        let track_id = metadata.as_ref().and_then(|m| {
            m.lookup(c"mpris:trackid", c"o")
                .and_then(|v| v.string())
                .or_else(|| {
                    // Spotify sends a string. Check it before constructing SetPosition's
                    // object path, which GLib requires to be valid.
                    let id = m.lookup(c"mpris:trackid", c"s")?.string()?;
                    let path = CString::new(id.as_str()).ok()?;
                    (unsafe { (api()?.object_path)(path.as_ptr()) } != 0).then_some(id)
                })
        });
        let length_us = metadata
            .as_ref()
            .and_then(|m| {
                if let Some(value) = m.lookup(c"mpris:length", c"t") {
                    // The lookup checks the exact type and owns the variant.
                    return Some(unsafe { (api()?.variant_u64)(value.0) });
                }
                u64::try_from(m.lookup(c"mpris:length", c"x")?.integer()?).ok()
            })
            .filter(|value| *value > 0 && *value <= i64::MAX as u64);
        Some(Reading {
            connection_generation: 0,
            owner: name,
            title: metadata
                .as_ref()
                .and_then(|m| m.lookup(c"xesam:title", c"s"))
                .and_then(|v| v.string())
                .unwrap_or_default(),
            artist: metadata
                .as_ref()
                .and_then(|m| m.lookup(c"xesam:artist", c"as"))
                .map(|v| v.strings().join(", "))
                .unwrap_or_default(),
            playing,
            toggle: control && flag(if playing { c"CanPause" } else { c"CanPlay" }),
            next: control && flag(c"CanGoNext"),
            previous: control && flag(c"CanGoPrevious"),
            stopped: status == "Stopped",
            track_id,
            length_us,
            spotify: self.1,
            cover: None,
            artwork: metadata
                .as_ref()
                .and_then(|m| m.lookup(c"mpris:artUrl", c"s"))
                .and_then(|v| v.string())
                .and_then(|uri| {
                    if self.1 && super::spotify::is_cover(&uri) {
                        Some(uri)
                    } else {
                        artwork_path(&uri)
                    }
                }),
            position: None,
            rate_milli,
            can_seek: control && flag(c"CanSeek"),
            volume_percent: control
                .then(|| {
                    self.property(c"Volume")
                        .and_then(|v| v.double())
                        .filter(|v| v.is_finite() && *v >= 0.)
                        .map(|v| (v * 100.).round().min(200.) as u16)
                })
                .flatten(),
            can_quit: false,
        })
    }
}

// The flag is owned by the subscription until its destroy callback runs.
unsafe extern "C" fn owner_changed(
    _: Handle,
    _: Str,
    _: Str,
    _: Str,
    _: Str,
    _: Handle,
    data: Handle,
) {
    unsafe { &*data.cast::<AtomicBool>() }.store(true, Ordering::Relaxed);
}
unsafe extern "C" fn free_flag(data: Handle) {
    drop(unsafe { std::sync::Arc::from_raw(data.cast::<AtomicBool>()) });
}

type SeekSignals = Mutex<BTreeMap<String, Position>>;

unsafe extern "C" fn seeked(
    _: Handle,
    sender: Str,
    _: Str,
    _: Str,
    _: Str,
    parameters: Handle,
    data: Handle,
) {
    // The tuple and sender are borrowed for the signal callback. Copy only the
    // typed microsecond value and the unique owner while both are live.
    let api = api().unwrap();
    if sender.is_null()
        || parameters.is_null()
        || unsafe { (api.variant_is)(parameters, c"(x)".as_ptr()) } == 0
    {
        return;
    }
    let owner = unsafe { CStr::from_ptr(sender) }
        .to_string_lossy()
        .into_owned();
    let Some(position) = Variant::from_owned(unsafe { (api.variant_child)(parameters, 0) })
        .and_then(|v| v.integer())
        .and_then(|v| u64::try_from(v).ok())
    else {
        return;
    };
    let signals = unsafe { &*data.cast::<SeekSignals>() };
    let mut pending = crate::events::lock_exchange(signals);
    if pending.contains_key(&owner) || pending.len() < 16 {
        pending.insert(
            owner,
            Position {
                micros: position,
                sampled_at: Instant::now(),
            },
        );
    }
}

unsafe extern "C" fn free_seek_signals(data: Handle) {
    drop(unsafe { Arc::from_raw(data.cast::<SeekSignals>()) });
}

pub(super) struct Players {
    connection: SessionConnection,
    changed: std::sync::Arc<AtomicBool>,
    subscription: c_uint,
    seek_subscription: c_uint,
    seeks: Arc<SeekSignals>,
    proxies: BTreeMap<String, Proxy>,
}

impl Players {
    pub(super) fn connect() -> Option<Self> {
        let api = api()?;
        let connection = SessionConnection::connect()?;
        let changed = std::sync::Arc::new(AtomicBool::new(true));
        let data = std::sync::Arc::into_raw(changed.clone()).cast_mut().cast();
        // Subscribe before initial discovery. Only MPRIS name changes trigger
        // discovery; proxy property signals maintain the cached readings.
        let subscription = unsafe {
            (api.subscribe)(
                connection.0,
                DBUS.as_ptr(),
                DBUS.as_ptr(),
                c"NameOwnerChanged".as_ptr(),
                DBUS_PATH.as_ptr(),
                c"org.mpris.MediaPlayer2".as_ptr(),
                MATCH_ARG0_NAMESPACE,
                owner_changed,
                data,
                Some(free_flag),
            )
        };
        let seeks = Arc::new(SeekSignals::default());
        let seek_data = Arc::into_raw(seeks.clone()).cast_mut().cast();
        let seek_subscription = unsafe {
            (api.subscribe)(
                connection.0,
                ptr::null(),
                PLAYER.as_ptr(),
                c"Seeked".as_ptr(),
                PLAYER_PATH.as_ptr(),
                ptr::null(),
                0,
                seeked,
                seek_data,
                Some(free_seek_signals),
            )
        };
        Some(Self {
            connection,
            changed,
            subscription,
            seek_subscription,
            seeks,
            proxies: BTreeMap::new(),
        })
    }

    fn call(
        &self,
        destination: &CStr,
        path: &CStr,
        interface: &CStr,
        method: &CStr,
    ) -> Option<Variant> {
        self.call_with(destination, path, interface, method, ptr::null_mut())
    }

    fn call_with(
        &self,
        destination: &CStr,
        path: &CStr,
        interface: &CStr,
        method: &CStr,
        parameters: Handle,
    ) -> Option<Variant> {
        // GIO consumes the floating tuple reference, including its children.
        Variant::from_owned(unsafe {
            (api().unwrap().call)(
                self.connection.0,
                destination.as_ptr(),
                path.as_ptr(),
                interface.as_ptr(),
                method.as_ptr(),
                parameters,
                ptr::null_mut(),
                NO_AUTO_START,
                1000,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        })
    }

    pub(super) fn closed(&self) -> bool {
        self.connection.closed()
    }

    pub(super) fn refresh_names(&mut self) {
        if !self.changed.swap(false, Ordering::Relaxed) {
            return;
        }
        let Some(result) = self.call(DBUS, DBUS_PATH, DBUS, c"ListNames") else {
            return;
        };
        if !result.is(c"(as)") {
            return;
        }
        let mut names = result.child(0).map(|v| v.strings()).unwrap_or_default();
        names.retain(|name| music_candidate(name));
        names.sort_unstable();
        names.truncate(8);
        self.proxies.retain(|name, _| names.contains(name));
        for name in names {
            if self.proxies.contains_key(&name) {
                continue;
            }
            let Ok(c_name) = CString::new(name.as_str()) else {
                continue;
            };
            // GIO loads the properties once and subscribes to changes. It also
            // fetches invalidated properties on demand. No service activation.
            let proxy = Object::from_owned(unsafe {
                (api().unwrap().proxy_new)(
                    self.connection.0,
                    PROXY_NO_AUTO_START | PROXY_GET_INVALIDATED,
                    ptr::null_mut(),
                    c_name.as_ptr(),
                    PLAYER_PATH.as_ptr(),
                    PLAYER.as_ptr(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            });
            if let Some(proxy) = proxy {
                let spotify = is_spotify(&name);
                self.proxies.insert(name, Proxy(proxy, spotify));
            }
        }
    }

    fn read_position(&self, owner: &str) -> Option<Position> {
        let owner = CString::new(owner).ok()?;
        // SAFETY: both strings are constants. g_variant_new_tuple sinks the
        // floating child references and the call consumes the floating tuple.
        let parameters = unsafe {
            let api = api().unwrap();
            let children = [
                (api.new_string)(PLAYER.as_ptr()),
                (api.new_string)(c"Position".as_ptr()),
            ];
            (api.new_tuple)(children.as_ptr(), children.len())
        };
        let reply = self.call_with(
            &owner,
            PLAYER_PATH,
            c"org.freedesktop.DBus.Properties",
            c"Get",
            parameters,
        )?;
        if !reply.is(c"(v)") {
            return None;
        }
        let micros = u64::try_from(reply.child(0)?.inner()?.integer()?).ok()?;
        Some(Position {
            micros,
            sampled_at: Instant::now(),
        })
    }

    pub(super) fn reading(&self, previous: &Reading, refresh_position: bool) -> Reading {
        let readings: Vec<_> = self
            .proxies
            .iter()
            .filter_map(|(name, proxy)| {
                proxy.reading().map(|mut reading| {
                    reading.can_quit = name == "org.mpris.MediaPlayer2.ShellLab";
                    (name, reading)
                })
            })
            .filter(|(_, reading)| !reading.stopped)
            .collect();
        // Keep the displayed player if it is still playing, and when all
        // players are paused. A newly playing player takes precedence.
        let mut selected = readings
            .iter()
            .find(|(_, r)| r.playing && r.spotify)
            .or_else(|| {
                readings
                    .iter()
                    .find(|(_, r)| r.playing && r.owner == previous.owner)
            })
            .or_else(|| readings.iter().find(|(_, r)| r.playing))
            .or_else(|| readings.iter().find(|(_, r)| r.owner == previous.owner))
            .or_else(|| readings.first())
            .map(|(_, reading)| reading.clone())
            .unwrap_or_default();
        let mut seeks = crate::events::lock_exchange(&self.seeks);
        let seek = seeks.remove(&selected.owner);
        seeks.clear();
        drop(seeks);
        if selected.owner.is_empty() {
            return selected;
        }
        let same_track = selected.same_track(previous);
        let changed = !same_track
            || selected.playing != previous.playing
            || selected.stopped != previous.stopped
            || selected.rate_milli != previous.rate_milli;
        selected.position = if refresh_position || changed {
            // Position is sampled only on an event or explicit panel open.
            // The MPRIS interface does not emit periodic position changes.
            self.read_position(&selected.owner).or_else(|| {
                if same_track {
                    seek.or_else(|| {
                        previous.position_at(Instant::now()).map(|micros| Position {
                            micros,
                            sampled_at: Instant::now(),
                        })
                    })
                } else {
                    None
                }
            })
        } else {
            seek.or(previous.position)
        };
        selected
    }

    pub(super) fn notify_spotify(&self, reading: &Reading) {
        if crate::notifications::send_spotify_notice(&self.connection, reading).is_err() {
            eprintln!("Spotify notification unavailable");
        }
    }

    #[cfg(test)]
    pub(super) fn fixture_name(&self, owner: &str, method: &CStr) {
        let owner = CString::new(owner).unwrap();
        assert!(
            self.call(&owner, PLAYER_PATH, c"org.shelllab.Fixture", method)
                .is_some()
        );
    }

    /// Return true when an explicit, successful seek warrants a position read.
    pub(super) fn control(&self, reading: &Reading, action: crate::state::Action) -> bool {
        use crate::state::Action;
        let Ok(owner) = CString::new(reading.owner.as_str()) else {
            return false;
        };
        if let Action::MediaVolume(percent) = action {
            if !self
                .proxies
                .values()
                .filter_map(Proxy::reading)
                .any(|current| current.owner == reading.owner && current.volume_percent.is_some())
            {
                return false;
            }
            let parameters = unsafe {
                let api = api().unwrap();
                let children = [
                    (api.new_string)(PLAYER.as_ptr()),
                    (api.new_string)(c"Volume".as_ptr()),
                    (api.new_variant)((api.new_double)(f64::from(percent.min(100)) / 100.)),
                ];
                (api.new_tuple)(children.as_ptr(), children.len())
            };
            if self
                .call_with(
                    &owner,
                    PLAYER_PATH,
                    c"org.freedesktop.DBus.Properties",
                    c"Set",
                    parameters,
                )
                .is_none()
            {
                eprintln!("MPRIS volume control failed");
            }
            return false;
        }
        if action == Action::MediaQuit {
            if reading.can_quit
                && self
                    .proxies
                    .get("org.mpris.MediaPlayer2.ShellLab")
                    .and_then(Proxy::reading)
                    .is_some_and(|current| current.owner == reading.owner)
                && self
                    .call(&owner, PLAYER_PATH, c"org.mpris.MediaPlayer2", c"Quit")
                    .is_none()
            {
                eprintln!("MPRIS quit failed");
            }
            return false;
        }
        if let Action::Seek(value) = action {
            // A queued drag or key action must still refer to the current track.
            let Some(current) = self
                .proxies
                .values()
                .filter_map(Proxy::reading)
                .find(|current| current.same_track(reading))
            else {
                return false;
            };
            if !current.can_seek || !reading.seekable() || current.length_us != reading.length_us {
                return false;
            }
            let (Some(track_id), Some(micros)) =
                (reading.track_id.as_deref(), reading.seek_position(value))
            else {
                return false;
            };
            let (Ok(track_id), Ok(micros)) = (CString::new(track_id), i64::try_from(micros)) else {
                return false;
            };
            // SAFETY: the current proxy validated the matching object path.
            // The tuple consumes its floating children.
            let parameters = unsafe {
                let api = api().unwrap();
                let children = [
                    (api.new_object_path)(track_id.as_ptr()),
                    (api.new_i64)(micros),
                ];
                (api.new_tuple)(children.as_ptr(), children.len())
            };
            let success = self
                .call_with(&owner, PLAYER_PATH, PLAYER, c"SetPosition", parameters)
                .is_some();
            if !success {
                eprintln!("MPRIS SetPosition failed");
            }
            return success;
        }
        let method = match action {
            Action::Media if reading.toggle => c"PlayPause",
            Action::Track(-1) if reading.previous => c"Previous",
            Action::Track(1) if reading.next => c"Next",
            _ => return false,
        };
        // Address the unique owner from the displayed reading.
        if self.call(&owner, PLAYER_PATH, PLAYER, method).is_none() {
            eprintln!("MPRIS {} failed", method.to_string_lossy());
        }
        false
    }
}

impl Drop for Players {
    fn drop(&mut self) {
        // Unsubscribe while the connection and worker context are still live.
        unsafe {
            (api().unwrap().unsubscribe)(self.connection.0, self.subscription);
            (api().unwrap().unsubscribe)(self.connection.0, self.seek_subscription);
        };
        self.proxies.clear();
    }
}
