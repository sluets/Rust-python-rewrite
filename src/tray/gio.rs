//! GDBus StatusNotifierWatcher, host and item/DBusMenu client boundary.
//! All registrations, variant references and callbacks belong to one worker.
use super::*;
use crate::{
    desktop::icons::Icons,
    images::{Pixels, Source},
    media::gio::{Context, SessionConnection},
};
use libloading::Library;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{CStr, CString, c_char, c_int, c_void},
    path::Path,
    ptr,
    sync::OnceLock,
};

type Handle = *mut c_void;
type Str = *const c_char;
type Method = unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, Handle);
type Property = unsafe extern "C" fn(Handle, Str, Str, Str, Str, *mut Handle, Handle) -> Handle;
type Signal = unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle);
#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: Str,
}
const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const ITEM: &str = "org.kde.StatusNotifierItem";
const ITEM_PATH: &str = "/StatusNotifierItem";
const MENU: &str = "com.canonical.dbusmenu";
const DBUS: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const XML: &CStr = c"<node><interface name='org.kde.StatusNotifierWatcher'>
<method name='RegisterStatusNotifierItem'><arg type='s' direction='in'/></method>
<method name='RegisterStatusNotifierHost'><arg type='s' direction='in'/></method>
<property name='RegisteredStatusNotifierItems' type='as' access='read'/>
<property name='IsStatusNotifierHostRegistered' type='b' access='read'/>
<property name='ProtocolVersion' type='i' access='read'/>
<signal name='StatusNotifierItemRegistered'><arg type='s'/></signal>
<signal name='StatusNotifierItemUnregistered'><arg type='s'/></signal>
<signal name='StatusNotifierHostRegistered'/><signal name='StatusNotifierHostUnregistered'/>
</interface></node>";

#[repr(C)]
struct VTable {
    method: Option<Method>,
    property: Option<Property>,
    set_property: Handle,
    padding: [Handle; 8],
}
macro_rules! api {
    ($($field:ident: $symbol:literal => $ty:ty),+ $(,)?) => {
        struct Api { _library: Library, $($field: $ty,)+ }
        impl Api {
            fn load() -> Result<Self, libloading::Error> {
                // SAFETY: system GLib/GIO ABI; function pointers are retained
                // with the process-lifetime library and used on the worker.
                unsafe {
                    let library = Library::new("libgio-2.0.so.0")?;
                    Ok(Self { $($field: *library.get(concat!($symbol, "\0").as_bytes())?,)+ _library: library })
                }
            }
        }
    };
}
api! {
    unique: "g_dbus_connection_get_unique_name" => unsafe extern "C" fn(Handle) -> Str,
    node: "g_dbus_node_info_new_for_xml" => unsafe extern "C" fn(Str, *mut Handle) -> Handle,
    interface: "g_dbus_node_info_lookup_interface" => unsafe extern "C" fn(Handle, Str) -> Handle,
    node_unref: "g_dbus_node_info_unref" => unsafe extern "C" fn(Handle),
    register: "g_dbus_connection_register_object" => unsafe extern "C" fn(Handle, Str, Handle, *const VTable, Handle, Option<unsafe extern "C" fn(Handle)>, *mut Handle) -> u32,
    unregister: "g_dbus_connection_unregister_object" => unsafe extern "C" fn(Handle, u32) -> c_int,
    subscribe: "g_dbus_connection_signal_subscribe" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Str, c_int, Signal, Handle, Option<unsafe extern "C" fn(Handle)>) -> u32,
    unsubscribe: "g_dbus_connection_signal_unsubscribe" => unsafe extern "C" fn(Handle, u32),
    call: "g_dbus_connection_call_sync" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, c_int, c_int, Handle, *mut Handle) -> Handle,
    emit: "g_dbus_connection_emit_signal" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, *mut Handle) -> c_int,
    reply: "g_dbus_method_invocation_return_value" => unsafe extern "C" fn(Handle, Handle),
    reply_error: "g_dbus_method_invocation_return_dbus_error" => unsafe extern "C" fn(Handle, Str, Str),
    variant_unref: "g_variant_unref" => unsafe extern "C" fn(Handle),
    is_type: "g_variant_is_of_type" => unsafe extern "C" fn(Handle, Str) -> c_int,
    child: "g_variant_get_child_value" => unsafe extern "C" fn(Handle, usize) -> Handle,
    children: "g_variant_n_children" => unsafe extern "C" fn(Handle) -> usize,
    lookup: "g_variant_lookup_value" => unsafe extern "C" fn(Handle, Str, Str) -> Handle,
    string: "g_variant_get_string" => unsafe extern "C" fn(Handle, *mut usize) -> Str,
    uint: "g_variant_get_uint32" => unsafe extern "C" fn(Handle) -> u32,
    int: "g_variant_get_int32" => unsafe extern "C" fn(Handle) -> i32,
    boolean: "g_variant_get_boolean" => unsafe extern "C" fn(Handle) -> c_int,
    inner: "g_variant_get_variant" => unsafe extern "C" fn(Handle) -> Handle,
    fixed_array: "g_variant_get_fixed_array" => unsafe extern "C" fn(Handle, *mut usize, usize) -> Handle,
    new_string: "g_variant_new_string" => unsafe extern "C" fn(Str) -> Handle,
    new_int: "g_variant_new_int32" => unsafe extern "C" fn(i32) -> Handle,
    new_uint: "g_variant_new_uint32" => unsafe extern "C" fn(u32) -> Handle,
    new_bool: "g_variant_new_boolean" => unsafe extern "C" fn(c_int) -> Handle,
    new_tuple: "g_variant_new_tuple" => unsafe extern "C" fn(*const Handle, usize) -> Handle,
    new_strv: "g_variant_new_strv" => unsafe extern "C" fn(*const Str, isize) -> Handle,
    new_variant: "g_variant_new_variant" => unsafe extern "C" fn(Handle) -> Handle,
    new_dict_entry: "g_variant_new_dict_entry" => unsafe extern "C" fn(Handle, Handle) -> Handle,
    new_array: "g_variant_new_array" => unsafe extern "C" fn(Str, *const Handle, usize) -> Handle,
    valid_name: "g_dbus_is_name" => unsafe extern "C" fn(Str) -> c_int,
    valid_path: "g_variant_is_object_path" => unsafe extern "C" fn(Str) -> c_int,
    free_error: "g_error_free" => unsafe extern "C" fn(*mut GError),
}
fn api() -> &'static Api {
    static API: OnceLock<Api> = OnceLock::new();
    API.get_or_init(|| Api::load().expect("system GIO StatusNotifier API"))
}
fn cstr(value: &str) -> CString {
    CString::new(value).expect("D-Bus strings have no interior NUL")
}
fn text(value: Str) -> String {
    if value.is_null() {
        return String::new();
    }
    // SAFETY: strings are borrowed for the enclosing GIO call/callback.
    unsafe { CStr::from_ptr(value) }
        .to_string_lossy()
        .into_owned()
}
fn string(value: &str) -> Handle {
    unsafe { (api().new_string)(cstr(value).as_ptr()) }
}
fn integer(value: i32) -> Handle {
    unsafe { (api().new_int)(value) }
}
fn uint(value: u32) -> Handle {
    unsafe { (api().new_uint)(value) }
}
fn boolean(value: bool) -> Handle {
    unsafe { (api().new_bool)(i32::from(value)) }
}
fn tuple(values: &[Handle]) -> Handle {
    unsafe { (api().new_tuple)(values.as_ptr(), values.len()) }
}
fn strings(values: impl IntoIterator<Item = String>) -> Handle {
    let strings: Vec<_> = values.into_iter().map(|value| cstr(&value)).collect();
    let pointers: Vec<_> = strings.iter().map(|value| value.as_ptr()).collect();
    unsafe { (api().new_strv)(pointers.as_ptr(), pointers.len() as isize) }
}
struct Variant(Handle);
impl Variant {
    fn owned(value: Handle) -> Option<Self> {
        (!value.is_null()).then(|| Self(value))
    }
    fn is(&self, signature: &CStr) -> bool {
        unsafe { (api().is_type)(self.0, signature.as_ptr()) != 0 }
    }
    fn len(&self) -> usize {
        unsafe { (api().children)(self.0) }
    }
    fn child(&self, index: usize) -> Option<Self> {
        (index < self.len()).then(|| Self(unsafe { (api().child)(self.0, index) }))
    }
    fn inner(&self) -> Option<Self> {
        if self.is(c"v") {
            Self::owned(unsafe { (api().inner)(self.0) })
        } else {
            None
        }
    }
    fn string(&self) -> Option<String> {
        (self.is(c"s") || self.is(c"o"))
            .then(|| text(unsafe { (api().string)(self.0, ptr::null_mut()) }))
    }
    fn uint(&self) -> Option<u32> {
        self.is(c"u").then(|| unsafe { (api().uint)(self.0) })
    }
    fn int(&self) -> Option<i32> {
        self.is(c"i").then(|| unsafe { (api().int)(self.0) })
    }
    fn boolean(&self) -> Option<bool> {
        self.is(c"b")
            .then(|| unsafe { (api().boolean)(self.0) != 0 })
    }
    fn lookup(&self, key: &CStr, signature: &CStr) -> Option<Self> {
        Self::owned(unsafe { (api().lookup)(self.0, key.as_ptr(), signature.as_ptr()) })
    }
    fn property_string(&self, key: &CStr) -> String {
        self.lookup(key, c"s")
            .and_then(|v| v.string())
            .unwrap_or_default()
    }
    fn property_bool(&self, key: &CStr, default: bool) -> bool {
        self.lookup(key, c"b")
            .and_then(|v| v.boolean())
            .unwrap_or(default)
    }
    fn bytes(&self) -> Option<&[u8]> {
        if !self.is(c"ay") {
            return None;
        }
        let mut len = 0;
        let data = unsafe { (api().fixed_array)(self.0, &mut len, 1) };
        if data.is_null() || len == 0 || len > 4 * 1024 * 1024 {
            return None;
        }
        // The fixed array is borrowed for the lifetime of this owning variant.
        Some(unsafe { std::slice::from_raw_parts(data.cast(), len) })
    }
}
impl Drop for Variant {
    fn drop(&mut self) {
        unsafe { (api().variant_unref)(self.0) }
    }
}

fn call(
    connection: Handle,
    service: &str,
    path: &str,
    interface: &str,
    method: &str,
    args: &[Handle],
) -> Option<Variant> {
    // All floating argument references are consumed by the tuple and call.
    let mut error: *mut GError = ptr::null_mut();
    let response = Variant::owned(unsafe {
        (api().call)(
            connection,
            cstr(service).as_ptr(),
            cstr(path).as_ptr(),
            cstr(interface).as_ptr(),
            cstr(method).as_ptr(),
            tuple(args),
            ptr::null_mut(),
            1,
            800,
            ptr::null_mut(),
            (&mut error as *mut *mut GError).cast(),
        )
    });
    if !error.is_null() {
        if std::env::var_os("SHELL_LAB_TRACE").is_some() {
            eprintln!(
                "StatusNotifier {method} ({service} {path}): {}",
                text(unsafe { (*error).message })
            );
        }
        unsafe { (api().free_error)(error) };
    }
    response
}
fn owner(connection: Handle, service: &str) -> Option<String> {
    if unsafe { (api().valid_name)(cstr(service).as_ptr()) } == 0 {
        return None;
    }
    call(
        connection,
        DBUS,
        DBUS_PATH,
        DBUS,
        "GetNameOwner",
        &[string(service)],
    )?
    .child(0)?
    .string()
}
fn request_name(connection: Handle, name: &str) -> bool {
    call(
        connection,
        DBUS,
        DBUS_PATH,
        DBUS,
        "RequestName",
        &[string(name), uint(4)],
    )
    .and_then(|reply| reply.child(0)?.uint())
    .is_some_and(|result| result == 1 || result == 4)
}
fn release_name(connection: Handle, name: &str) {
    call(
        connection,
        DBUS,
        DBUS_PATH,
        DBUS,
        "ReleaseName",
        &[string(name)],
    );
}
fn item_address(value: &str, sender: &str) -> Option<(String, String)> {
    if value.starts_with('/') {
        return (unsafe { (api().valid_path)(cstr(value).as_ptr()) } != 0 && !sender.is_empty())
            .then(|| (sender.into(), value.into()));
    }
    let (service, path) = value
        .split_once('/')
        .map_or((value, ITEM_PATH.to_string()), |(service, path)| {
            (service, format!("/{path}"))
        });
    (unsafe {
        (api().valid_name)(cstr(service).as_ptr()) != 0
            && (api().valid_path)(cstr(&path).as_ptr()) != 0
    })
    .then(|| (service.into(), path))
}
fn pixmap(properties: &Variant, key: &CStr) -> Option<Source> {
    let array = properties.lookup(key, c"a(iiay)")?;
    pixmap_array(&array)
}
fn pixmap_array(array: &Variant) -> Option<Source> {
    if !array.is(c"a(iiay)") {
        return None;
    }
    let mut best = None;
    for index in 0..array.len().min(32) {
        let entry = array.child(index)?;
        let width = entry.child(0)?.int()?;
        let height = entry.child(1)?.int()?;
        if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
            continue;
        }
        let size = width.max(height);
        let score = if size >= 48 { size - 48 } else { 10000 - size };
        if best.is_none_or(|(previous, _)| score < previous) {
            let data = entry.child(2)?;
            if data
                .bytes()
                .is_some_and(|bytes| bytes.len() == width as usize * height as usize * 4)
            {
                best = Some((score, index));
            }
        }
    }
    let entry = array.child(best?.1)?;
    let data = entry.child(2)?;
    Pixels::from_tray_pixmap(
        entry.child(0)?.int()?,
        entry.child(1)?.int()?,
        data.bytes()?,
    )
    .map(|pixels| Source::Pixels(Arc::new(pixels)))
}
fn named_icon(icons: &Icons, properties: &Variant, key: &CStr) -> Option<Source> {
    icon_named(
        icons,
        &properties.property_string(key),
        &properties.property_string(c"IconThemePath"),
    )
}
fn icon_named(icons: &Icons, name: &str, theme_path: &str) -> Option<Source> {
    if name.is_empty() {
        return None;
    }
    if Path::new(theme_path).is_absolute() && !name.contains('/') {
        for suffix in ["", ".png", ".svg", ".webp"] {
            let path = Path::new(theme_path).join(format!("{name}{suffix}"));
            if let Some(path) = path.to_str().and_then(|path| icons.find(path)) {
                return Some(Source::File(path));
            }
        }
    }
    icons.find(name).map(Source::File)
}

/// Tooltips may contain a small XHTML subset. Render bounded plain text and
/// never load links or embedded images from the markup.
fn tooltip_text(input: &str) -> String {
    let mut output = String::new();
    let limit = input
        .char_indices()
        .nth(4096)
        .map_or(input.len(), |(index, _)| index);
    let mut rest = &input[..limit];
    while !rest.is_empty() && output.chars().count() < 512 {
        if let Some(tag) = rest.strip_prefix('<').and_then(|text| text.split_once('>')) {
            if matches!(
                tag.0.trim().to_ascii_lowercase().as_str(),
                "br" | "br/" | "br /"
            ) {
                output.push('\n');
            }
            rest = tag.1;
        } else {
            let ch = rest.chars().next().unwrap();
            if !ch.is_control() || ch == '\n' {
                output.push(ch);
            }
            rest = &rest[ch.len_utf8()..];
        }
    }
    output
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .trim()
        .to_owned()
}
fn tooltip(icons: &Icons, properties: &Variant) -> Option<Tooltip> {
    let value = properties.lookup(c"ToolTip", c"(sa(iiay)ss)")?;
    let title = tooltip_text(&value.child(2)?.string()?);
    let body = tooltip_text(&value.child(3)?.string()?);
    if title.is_empty() && body.is_empty() {
        return None;
    }
    let icon = icon_named(
        icons,
        &value.child(0)?.string()?,
        &properties.property_string(c"IconThemePath"),
    )
    .or_else(|| pixmap_array(&value.child(1)?));
    Some(Tooltip { title, body, icon })
}

struct Registered {
    service: String,
    owner: String,
    path: String,
    id: u64,
    dirty: bool,
    icon_dirty: bool,
    item: Option<Item>,
    menu_path: Option<String>,
    menu_only: bool,
}
impl Registered {
    fn name(&self) -> String {
        format!("{}{}", self.service, self.path)
    }
}
struct OpenMenu {
    item: u64,
    parents: Vec<i32>,
    view: Menu,
}
struct Host {
    connection: Handle,
    unique: String,
    host_name: String,
    watcher_owner: Option<String>,
    own_watcher: bool,
    watcher_dirty: bool,
    discovery_dirty: bool,
    changed: bool,
    menu_dirty: bool,
    next_id: u64,
    next_menu: u64,
    context_ack: Option<u64>,
    entries: Vec<Registered>,
    hosts: BTreeMap<String, String>,
    icons: Icons,
    menu: Option<OpenMenu>,
}
impl Host {
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            items: self
                .entries
                .iter()
                .filter_map(|entry| entry.item.clone())
                .collect(),
            menu: self.menu.as_ref().map(|menu| menu.view.clone()),
            context_ack: self.context_ack,
        }
    }
    fn emit(&self, interface: &str, signal: &str, args: &[Handle]) {
        unsafe {
            (api().emit)(
                self.connection,
                ptr::null(),
                cstr(WATCHER_PATH).as_ptr(),
                cstr(interface).as_ptr(),
                cstr(signal).as_ptr(),
                tuple(args),
                ptr::null_mut(),
            );
        }
    }
    fn names(&self) -> Handle {
        strings(self.entries.iter().map(Registered::name))
    }
    fn items_changed(&self) {
        // In addition to watcher lifecycle signals, refresh the standard cached property.
        let dict = unsafe {
            (api().new_dict_entry)(
                string("RegisteredStatusNotifierItems"),
                (api().new_variant)(self.names()),
            )
        };
        let array = unsafe { (api().new_array)(c"{sv}".as_ptr(), [dict].as_ptr(), 1) };
        self.emit(
            PROPERTIES,
            "PropertiesChanged",
            &[string(WATCHER), array, strings([])],
        );
    }
    fn add(&mut self, service: String, owner: String, path: String) -> bool {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.owner == owner && entry.path == path)
        {
            entry.dirty |= entry.item.is_none();
            return true;
        }
        if self.entries.len() >= 64 || !path.starts_with('/') {
            return false;
        }
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let entry = Registered {
            service,
            owner,
            path,
            id: self.next_id,
            dirty: true,
            icon_dirty: true,
            item: None,
            menu_path: None,
            menu_only: false,
        };
        let name = entry.name();
        self.entries.push(entry);
        if self.own_watcher {
            self.emit(WATCHER, "StatusNotifierItemRegistered", &[string(&name)]);
            self.items_changed();
        }
        self.changed = true;
        true
    }
    fn remove_where(&mut self, remove: impl Fn(&Registered) -> bool) {
        let names: Vec<_> = self
            .entries
            .iter()
            .filter(|entry| remove(entry))
            .map(Registered::name)
            .collect();
        if names.is_empty() {
            return;
        }
        self.entries.retain(|entry| !remove(entry));
        if self
            .menu
            .as_ref()
            .is_some_and(|menu| !self.entries.iter().any(|entry| entry.id == menu.item))
        {
            self.menu = None;
        }
        if self.own_watcher {
            for name in names {
                self.emit(WATCHER, "StatusNotifierItemUnregistered", &[string(&name)]);
            }
            self.items_changed();
        }
        self.changed = true;
    }
    fn ensure_watcher(&mut self) {
        self.watcher_dirty = false;
        let old = self.watcher_owner.clone();
        let mut current = owner(self.connection, WATCHER);
        if current.is_none() && request_name(self.connection, WATCHER) {
            current = Some(self.unique.clone());
        }
        if current == old && current.is_some() {
            return;
        }
        self.own_watcher = current.as_ref() == Some(&self.unique);
        self.watcher_owner = current;
        self.entries.clear();
        self.menu = None;
        self.changed = true;
        if self.own_watcher {
            eprintln!("StatusNotifier watcher owned by Shell Lab");
            self.emit(WATCHER, "StatusNotifierHostRegistered", &[]);
        } else if let Some(watcher) = &self.watcher_owner {
            eprintln!("StatusNotifier host attached to existing watcher");
            call(
                self.connection,
                watcher,
                WATCHER_PATH,
                WATCHER,
                "RegisterStatusNotifierHost",
                &[string(&self.host_name)],
            );
            self.discovery_dirty = true;
        }
    }
    fn discover(&mut self) {
        self.discovery_dirty = false;
        if self.own_watcher {
            return;
        }
        let Some(watcher) = self.watcher_owner.as_ref() else {
            return;
        };
        let Some(array) = call(
            self.connection,
            watcher,
            WATCHER_PATH,
            PROPERTIES,
            "Get",
            &[string(WATCHER), string("RegisteredStatusNotifierItems")],
        )
        .and_then(|v| v.child(0)?.inner()) else {
            return;
        };
        if !array.is(c"as") {
            return;
        }
        let names: BTreeSet<_> = (0..array.len().min(64))
            .filter_map(|index| array.child(index)?.string())
            .collect();
        let addresses: Vec<_> = names
            .iter()
            .filter_map(|name| {
                let (service, path) = item_address(name, "")?;
                let owner = self
                    .entries
                    .iter()
                    .find(|entry| entry.service == service && entry.path == path)
                    .map(|entry| entry.owner.clone())
                    .or_else(|| owner(self.connection, &service))?;
                Some((service, owner, path))
            })
            .collect();
        self.remove_where(|entry| {
            !addresses.iter().any(|(service, owner, path)| {
                entry.service == *service && entry.owner == *owner && entry.path == *path
            })
        });
        for (service, owner, path) in addresses {
            self.add(service, owner, path);
        }
    }
    fn refresh_items(&mut self) {
        for entry in &mut self.entries {
            if !entry.dirty {
                continue;
            }
            entry.dirty = false;
            let icon_dirty = std::mem::take(&mut entry.icon_dirty);
            let Some(properties) = call(
                self.connection,
                &entry.owner,
                &entry.path,
                PROPERTIES,
                "GetAll",
                &[string(ITEM)],
            )
            .and_then(|reply| reply.child(0)) else {
                continue;
            };
            if !properties.is(c"a{sv}") {
                continue;
            }
            let status = properties.property_string(c"Status");
            let attention = status == "NeedsAttention";
            let icon = (if attention {
                named_icon(&self.icons, &properties, c"AttentionIconName")
                    .or_else(|| pixmap(&properties, c"AttentionIconPixmap"))
            } else {
                None
            })
            .or_else(|| named_icon(&self.icons, &properties, c"IconName"))
            .or_else(|| pixmap(&properties, c"IconPixmap"));
            let overlay = named_icon(&self.icons, &properties, c"OverlayIconName")
                .or_else(|| pixmap(&properties, c"OverlayIconPixmap"));
            let tooltip = tooltip(&self.icons, &properties);
            let app_id = properties.property_string(c"Id");
            let title = properties.property_string(c"Title");
            let title = if title.is_empty() {
                app_id.clone()
            } else {
                title
            };
            let title = if title.is_empty() {
                entry.service.clone()
            } else {
                title
            };
            let menu_path = properties
                .lookup(c"Menu", c"o")
                .and_then(|v| v.string())
                .filter(|path| path != "/" && path != "/NO_DBUSMENU");
            if entry.menu_path != menu_path
                && self.menu.as_ref().is_some_and(|menu| menu.item == entry.id)
            {
                self.menu_dirty = true;
            }
            entry.menu_path = menu_path;
            entry.menu_only = properties.property_bool(c"ItemIsMenu", false);
            let revision = entry.item.as_ref().map_or(1, |item| {
                let tip_icon = tooltip.as_ref().and_then(|tip| tip.icon.as_ref());
                if item.icon != icon
                    || item.overlay != overlay
                    || item.tooltip.as_ref().and_then(|tip| tip.icon.as_ref()) != tip_icon
                    || icon_dirty
                        && (matches!(icon, Some(Source::File(_)))
                            || matches!(overlay, Some(Source::File(_)))
                            || matches!(tip_icon, Some(Source::File(_))))
                {
                    item.icon_revision.wrapping_add(1)
                } else {
                    item.icon_revision
                }
            });
            let item = Item {
                id: entry.id,
                app_id,
                title,
                icon,
                overlay,
                tooltip,
                icon_revision: revision,
                attention,
                passive: status == "Passive",
            };
            if entry.item.as_ref() != Some(&item) {
                entry.item = Some(item);
                self.changed = true;
            }
        }
        if self.menu.as_ref().is_some_and(|menu| {
            !self.entries.iter().any(|entry| {
                entry.id == menu.item && entry.item.as_ref().is_some_and(|item| !item.passive)
            })
        }) {
            self.close_menu();
        }
    }
    fn menu_call(&self, id: u64, method: &str, args: &[Handle]) -> Option<Variant> {
        let Some((entry, path)) = self
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .and_then(|entry| Some((entry, entry.menu_path.as_ref()?)))
        else {
            // These floating references would normally be consumed by call().
            for arg in args {
                unsafe { (api().variant_unref)(*arg) };
            }
            return None;
        };
        call(self.connection, &entry.owner, path, MENU, method, args)
    }
    fn fetch_menu(&mut self, item: u64, parents: Vec<i32>, about_to_show: bool) -> bool {
        let parent = *parents.last().unwrap_or(&0);
        if about_to_show {
            self.menu_call(item, "AboutToShow", &[integer(parent)]);
        }
        let Some(layout) = self
            .menu_call(
                item,
                "GetLayout",
                &[integer(parent), integer(1), strings([])],
            )
            .and_then(|reply| reply.child(1))
        else {
            return false;
        };
        if !layout.is(c"(ia{sv}av)") {
            return false;
        }
        let Some(children) = layout.child(2).filter(|value| value.is(c"av")) else {
            return false;
        };
        let rows = (0..children.len().min(128))
            .filter_map(|index| {
                let node = children.child(index)?.inner()?;
                if !node.is(c"(ia{sv}av)") {
                    return None;
                }
                let id = node.child(0)?.int()?;
                let props = node.child(1)?;
                if !props.property_bool(c"visible", true) {
                    return None;
                }
                let toggle = props
                    .lookup(c"toggle-state", c"i")
                    .and_then(|value| value.int())
                    .map(|state| state == 1);
                Some(MenuRow {
                    id,
                    label: strip_mnemonic(&props.property_string(c"label")),
                    enabled: props.property_bool(c"enabled", true),
                    separator: props.property_string(c"type") == "separator",
                    submenu: props.property_string(c"children-display") == "submenu",
                    toggle,
                })
            })
            .collect();
        if self.menu.as_ref().is_some_and(|menu| {
            menu.item == item && menu.parents == parents && menu.view.rows == rows
        }) {
            return true;
        }
        self.next_menu = self.next_menu.wrapping_add(1).max(1);
        self.menu = Some(OpenMenu {
            item,
            view: Menu {
                item,
                generation: self.next_menu,
                nested: parents.len() > 1,
                rows,
            },
            parents,
        });
        self.changed = true;
        true
    }
    fn close_menu(&mut self) {
        if self.menu.take().is_some() {
            self.changed = true;
        }
    }
    fn intent(&mut self, intent: Intent) {
        match intent {
            Intent::DirectContext(id, request) => {
                self.context_ack = Some(request);
                self.changed = true;
                self.intent(Intent::Context(id));
            }
            Intent::MenuClose => self.close_menu(),
            Intent::MenuBack(generation) => {
                if let Some(menu) = &self.menu
                    && menu.view.generation == generation
                {
                    let item = menu.item;
                    let mut parents = menu.parents.clone();
                    if parents.len() > 1 {
                        parents.pop();
                        self.fetch_menu(item, parents, true);
                    } else {
                        self.close_menu();
                    }
                }
            }
            Intent::MenuRow(generation, id) => {
                if let Some(menu) = &self.menu
                    && menu.view.generation == generation
                    && let Some(row) = menu
                        .view
                        .rows
                        .iter()
                        .find(|row| row.id == id && row.enabled && !row.separator)
                {
                    let item = menu.item;
                    if row.submenu {
                        let mut parents = menu.parents.clone();
                        parents.push(id);
                        self.fetch_menu(item, parents, true);
                    } else {
                        let data = unsafe { (api().new_variant)(integer(0)) };
                        self.menu_call(
                            item,
                            "Event",
                            &[integer(id), string("clicked"), data, uint(0)],
                        );
                        self.close_menu();
                    }
                }
            }
            Intent::Activate(id)
            | Intent::Context(id)
            | Intent::Secondary(id)
            | Intent::Scroll(id, _) => {
                let Some(entry) = self.entries.iter().find(|entry| entry.id == id) else {
                    return;
                };
                let open_menu = matches!(intent, Intent::Context(_))
                    || matches!(intent, Intent::Activate(_)) && entry.menu_only;
                let menu_available = entry.menu_path.is_some();
                let owner = entry.owner.clone();
                let path = entry.path.clone();
                if open_menu && menu_available && self.fetch_menu(id, vec![0], true) {
                    return;
                }
                self.close_menu();
                if let Intent::Scroll(_, delta) = intent {
                    call(
                        self.connection,
                        &owner,
                        &path,
                        ITEM,
                        "Scroll",
                        &[integer(delta), string("vertical")],
                    );
                } else {
                    let (x, y) = crate::hyprland::cursor_position().unwrap_or((0, 0));
                    let method = if open_menu {
                        "ContextMenu"
                    } else if matches!(intent, Intent::Secondary(_)) {
                        "SecondaryActivate"
                    } else {
                        "Activate"
                    };
                    call(
                        self.connection,
                        &owner,
                        &path,
                        ITEM,
                        method,
                        &[integer(x), integer(y)],
                    );
                }
            }
        }
    }
    fn refresh_menu(&mut self) {
        if !self.menu_dirty {
            return;
        }
        self.menu_dirty = false;
        if let Some(menu) = &self.menu {
            let (item, parents) = (menu.item, menu.parents.clone());
            if !self.fetch_menu(item, parents, false) {
                self.close_menu();
            }
        }
    }
}
fn strip_mnemonic(label: &str) -> String {
    let mut chars = label.chars().peekable();
    let mut result = String::new();
    while let Some(character) = chars.next() {
        if character == '_' && chars.peek() != Some(&'_') {
            continue;
        }
        if character == '_' {
            chars.next();
        }
        result.push(character);
    }
    result
}

unsafe extern "C" fn watcher_method(
    _: Handle,
    sender: Str,
    _: Str,
    _: Str,
    method: Str,
    params: Handle,
    invocation: Handle,
    data: Handle,
) {
    // All GDBus callbacks are dispatched on this worker context, with callback
    // data remaining valid until object unregistration and signal unsubscribe.
    let host = unsafe { &mut *data.cast::<Host>() };
    let params = std::mem::ManuallyDrop::new(Variant(params));
    let sender = text(sender);
    let value = params.child(0).and_then(|v| v.string()).unwrap_or_default();
    let success = host.own_watcher
        && match text(method).as_str() {
            "RegisterStatusNotifierItem" => {
                if let Some((service, path)) = item_address(&value, &sender)
                    && let Some(owner) = owner(host.connection, &service)
                    && owner == sender
                {
                    host.add(service, owner, path)
                } else {
                    false
                }
            }
            "RegisterStatusNotifierHost" => {
                if let Some(owner) = owner(host.connection, &value)
                    && owner == sender
                {
                    if host.hosts.insert(value, owner).is_none() {
                        host.emit(WATCHER, "StatusNotifierHostRegistered", &[]);
                    }
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
    unsafe {
        if success {
            (api().reply)(invocation, tuple(&[]));
        } else {
            (api().reply_error)(
                invocation,
                c"org.freedesktop.DBus.Error.InvalidArgs".as_ptr(),
                c"Invalid StatusNotifier registration".as_ptr(),
            );
        }
    }
}
unsafe extern "C" fn watcher_property(
    _: Handle,
    _: Str,
    _: Str,
    _: Str,
    property: Str,
    _: *mut Handle,
    data: Handle,
) -> Handle {
    let host = unsafe { &*data.cast::<Host>() };
    match text(property).as_str() {
        "RegisteredStatusNotifierItems" => host.names(),
        "IsStatusNotifierHostRegistered" => boolean(host.own_watcher),
        "ProtocolVersion" => integer(0),
        _ => ptr::null_mut(),
    }
}
unsafe extern "C" fn signal(
    _: Handle,
    sender: Str,
    path: Str,
    interface: Str,
    member: Str,
    params: Handle,
    data: Handle,
) {
    let host = unsafe { &mut *data.cast::<Host>() };
    let (sender, path, interface, member) =
        (text(sender), text(path), text(interface), text(member));
    let params = std::mem::ManuallyDrop::new(Variant(params));
    match (interface.as_str(), member.as_str()) {
        (DBUS, "NameOwnerChanged") => {
            let name = params.child(0).and_then(|v| v.string()).unwrap_or_default();
            let old = params.child(1).and_then(|v| v.string()).unwrap_or_default();
            let new = params.child(2).and_then(|v| v.string()).unwrap_or_default();
            if name == WATCHER {
                host.watcher_dirty = true;
            }
            if !old.is_empty() && old != new {
                host.remove_where(|entry| entry.service == name || entry.owner == name);
                let previous = host.hosts.len();
                host.hosts
                    .retain(|service, owner| service != &name && owner != &name);
                if host.own_watcher && previous != host.hosts.len() {
                    host.emit(WATCHER, "StatusNotifierHostUnregistered", &[]);
                }
            }
        }
        (WATCHER, "StatusNotifierItemRegistered" | "StatusNotifierItemUnregistered")
            if !host.own_watcher && host.watcher_owner.as_ref() == Some(&sender) =>
        {
            host.discovery_dirty = true
        }
        (ITEM, _) | (PROPERTIES, "PropertiesChanged") => {
            let relevant = interface == ITEM
                || params.child(0).and_then(|v| v.string()).as_deref() == Some(ITEM);
            if relevant {
                for entry in &mut host.entries {
                    if entry.owner == sender && entry.path == path {
                        entry.dirty = true;
                        entry.icon_dirty |= matches!(
                            member.as_str(),
                            "NewIcon"
                                | "NewAttentionIcon"
                                | "NewOverlayIcon"
                                | "NewToolTip"
                                | "PropertiesChanged"
                        );
                    }
                }
            }
        }
        (MENU, "LayoutUpdated" | "ItemsPropertiesUpdated") => {
            if let Some(menu) = &host.menu
                && host.entries.iter().any(|entry| {
                    entry.id == menu.item
                        && entry.owner == sender
                        && entry.menu_path.as_ref() == Some(&path)
                })
            {
                host.menu_dirty = true;
            }
        }
        _ => (),
    }
}

pub(super) fn serve(
    context: Arc<Context>,
    shared: &Shared,
    mut wake: UnixStream,
    intents: mpsc::Receiver<Intent>,
) {
    let _guard = context.enter();
    let mut ids = (0, 0);
    let mut unavailable = false;
    while !shared.stopped.load(Ordering::Acquire) {
        if let Some(session) = SessionConnection::connect() {
            serve_connection(&context, shared, &mut wake, &intents, &session, &mut ids);
            // A rejected host name exits before the first blocking iteration.
            // Dispatch deferred GIO cleanup after removing all subscriptions
            // and closing the connection, before parking for another retry.
            drop(session);
            context.drain_pending();
            if shared.stopped.load(Ordering::Acquire) {
                break;
            }
            publish(shared, &mut wake, Snapshot::default());
            unavailable = false;
        }
        if !unavailable {
            eprintln!("StatusNotifier session bus unavailable; retrying");
            unavailable = true;
        }
        for _ in intents.try_iter() {}
        std::thread::park_timeout(std::time::Duration::from_secs(1));
    }
}

fn serve_connection(
    context: &Context,
    shared: &Shared,
    wake: &mut UnixStream,
    intents: &mpsc::Receiver<Intent>,
    session: &SessionConnection,
    ids: &mut (u64, u64),
) {
    let connection = session.raw();
    let unique = text(unsafe { (api().unique)(connection) });
    let host_name = format!("org.kde.StatusNotifierHost-{}", std::process::id());
    let node = unsafe { (api().node)(XML.as_ptr(), ptr::null_mut()) };
    if node.is_null() {
        eprintln!("StatusNotifier introspection invalid");
        return;
    }
    let mut host = Host {
        connection,
        unique,
        host_name,
        watcher_owner: None,
        own_watcher: false,
        watcher_dirty: true,
        discovery_dirty: false,
        changed: false,
        menu_dirty: false,
        next_id: ids.0,
        next_menu: ids.1,
        context_ack: None,
        entries: Vec::new(),
        hosts: BTreeMap::new(),
        icons: Icons::open(),
        menu: None,
    };
    let data = (&mut host as *mut Host).cast();
    let vtable = VTable {
        method: Some(watcher_method),
        property: Some(watcher_property),
        set_property: ptr::null_mut(),
        padding: [ptr::null_mut(); 8],
    };
    let registration = unsafe {
        (api().register)(
            connection,
            cstr(WATCHER_PATH).as_ptr(),
            (api().interface)(node, cstr(WATCHER).as_ptr()),
            &vtable,
            data,
            None,
            ptr::null_mut(),
        )
    };
    // Subscribe before initial watcher ownership/discovery. The filters keep
    // unrelated session signals outside the tray worker.
    let subscriptions: Vec<_> = [
        (c"org.freedesktop.DBus", Some(c"NameOwnerChanged"), None),
        (c"org.kde.StatusNotifierWatcher", None, None),
        (c"org.kde.StatusNotifierItem", None, None),
        (
            c"org.freedesktop.DBus.Properties",
            Some(c"PropertiesChanged"),
            Some(c"org.kde.StatusNotifierItem"),
        ),
        (c"com.canonical.dbusmenu", None, None),
    ]
    .into_iter()
    .map(|(interface, member, arg0)| unsafe {
        (api().subscribe)(
            connection,
            ptr::null(),
            interface.as_ptr(),
            member.map_or(ptr::null(), CStr::as_ptr),
            ptr::null(),
            arg0.map_or(ptr::null(), CStr::as_ptr),
            0,
            signal,
            data,
            None,
        )
    })
    .collect();
    if registration != 0 && request_name(connection, &host.host_name) {
        while !shared.stopped.load(Ordering::Acquire) && !session.closed() {
            if host.watcher_dirty {
                host.ensure_watcher();
            }
            if host.discovery_dirty {
                host.discover();
            }
            host.refresh_items();
            host.refresh_menu();
            if session.closed() {
                break;
            }
            for intent in intents.try_iter() {
                host.intent(intent);
            }
            if std::mem::take(&mut host.changed) {
                publish(shared, wake, host.snapshot());
            }
            context.iterate();
        }
        if !session.closed() {
            if host.own_watcher {
                release_name(connection, WATCHER);
            }
            release_name(connection, &host.host_name);
        }
    } else {
        eprintln!("Could not register StatusNotifier host");
    }
    unsafe {
        for subscription in subscriptions {
            (api().unsubscribe)(connection, subscription);
        }
        if registration != 0 {
            (api().unregister)(connection, registration);
        }
        (api().node_unref)(node);
    }
    *ids = (host.next_id, host.next_menu);
}
