//! Native GIO boundary for the MPRIS worker. GIO owns the signal subscriptions
//! and the per-player property cache. All proxies stay on the worker thread.
use super::Reading;
use libloading::Library;
use std::{
    collections::BTreeMap,
    ffi::{CStr, CString, c_char, c_int, c_uint, c_void},
    ptr,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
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

pub(super) struct Context(Handle);
// SAFETY: GMainContext is explicitly thread-safe. Only the worker acquires and
// iterates it; the GUI may wake it or release its shared ownership.
unsafe impl Send for Context {}
unsafe impl Sync for Context {}

impl Context {
    pub(super) fn new() -> Option<Self> {
        // SAFETY: creates a new owned context.
        Some(Self(unsafe { (api()?.context_new)() }))
    }

    pub(super) fn wake(&self) {
        // SAFETY: context lives as long as the Arc that owns it.
        unsafe { (api().unwrap().context_wakeup)(self.0) }
    }

    pub(super) fn iterate(&self) {
        // SAFETY: only the worker calls iterate, with this context pushed.
        unsafe { (api().unwrap().context_iteration)(self.0, 1) };
    }

    pub(super) fn enter(&self) -> ContextGuard<'_> {
        // SAFETY: the matching guard pops on this same worker thread.
        unsafe { (api().unwrap().context_push)(self.0) };
        ContextGuard(self)
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe { (api().unwrap().context_unref)(self.0) }
    }
}

pub(super) struct ContextGuard<'a>(&'a Context);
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
        if !self.is(c"s") {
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

struct Proxy(Object);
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
        let playing = self.property(c"PlaybackStatus")?.string()? == "Playing";
        let flag = |key| self.property(key).is_some_and(|v| v.boolean());
        let control = flag(c"CanControl");
        let metadata = self.property(c"Metadata");
        Some(Reading {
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

pub(super) struct Players {
    connection: Object,
    changed: std::sync::Arc<AtomicBool>,
    subscription: c_uint,
    proxies: BTreeMap<String, Proxy>,
}

impl Players {
    pub(super) fn connect() -> Option<Self> {
        let api = api()?;
        // Use the existing session bus address; never launch a new session bus.
        let address = CString::new(std::env::var("DBUS_SESSION_BUS_ADDRESS").ok()?).ok()?;
        // SAFETY: authenticated client connection to an existing message bus.
        let connection = Object::from_owned(unsafe {
            (api.connect)(
                address.as_ptr(),
                (1 << 0) | (1 << 3),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        })?;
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
        Some(Self {
            connection,
            changed,
            subscription,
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
        Variant::from_owned(unsafe {
            (api().unwrap().call)(
                self.connection.0,
                destination.as_ptr(),
                path.as_ptr(),
                interface.as_ptr(),
                method.as_ptr(),
                ptr::null_mut(),
                ptr::null_mut(),
                NO_AUTO_START,
                1000,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        })
    }

    pub(super) fn closed(&self) -> bool {
        unsafe { (api().unwrap().closed)(self.connection.0) != 0 }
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
        names.retain(|name| name.starts_with("org.mpris.MediaPlayer2."));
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
                self.proxies.insert(name, Proxy(proxy));
            }
        }
    }

    pub(super) fn reading(&self, previous: &Reading) -> Reading {
        let readings: Vec<_> = self.proxies.values().filter_map(Proxy::reading).collect();
        // Keep the displayed player if it is still playing, and when all
        // players are paused. A newly playing player takes precedence.
        readings
            .iter()
            .find(|r| r.playing && r.owner == previous.owner)
            .or_else(|| readings.iter().find(|r| r.playing))
            .or_else(|| readings.iter().find(|r| r.owner == previous.owner))
            .or_else(|| readings.first())
            .cloned()
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub(super) fn fixture_name(&self, owner: &str, method: &CStr) {
        let owner = CString::new(owner).unwrap();
        assert!(
            self.call(&owner, PLAYER_PATH, c"org.shelllab.Fixture", method)
                .is_some()
        );
    }

    pub(super) fn control(&self, reading: &Reading, action: crate::state::Action) {
        use crate::state::Action;
        let method = match action {
            Action::Media if reading.toggle => c"PlayPause",
            Action::Track(-1) if reading.previous => c"Previous",
            Action::Track(1) if reading.next => c"Next",
            _ => return,
        };
        // Address the unique owner from the displayed reading. No action can
        // be accidentally delivered to a replacement player with the same name.
        let Ok(owner) = CString::new(reading.owner.as_str()) else {
            return;
        };
        if self.call(&owner, PLAYER_PATH, PLAYER, method).is_none() {
            eprintln!("MPRIS {} failed", method.to_string_lossy());
        }
    }
}

impl Drop for Players {
    fn drop(&mut self) {
        // Unsubscribe while the connection and worker context are still live.
        unsafe { (api().unwrap().unsubscribe)(self.connection.0, self.subscription) };
        self.proxies.clear();
    }
}
