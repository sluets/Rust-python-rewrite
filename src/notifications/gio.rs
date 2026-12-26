//! Audited GDBus boundary. The worker owns the connection, object registration,
//! callback data and GLib sources; only context wakeups cross threads.
use super::*;
use crate::desktop::icons::Icons;
pub(super) use crate::media::gio::Context;
use crate::media::gio::SessionConnection;
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    ptr,
    sync::OnceLock,
};

type Handle = *mut c_void;
type Str = *const c_char;
type Method = unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, Handle);
const NAME: &CStr = c"org.freedesktop.Notifications";
const PATH: &CStr = c"/org/freedesktop/Notifications";
const DBUS: &CStr = c"org.freedesktop.DBus";
const DBUS_PATH: &CStr = c"/org/freedesktop/DBus";
const XML: &CStr = c"<node><interface name='org.freedesktop.Notifications'>
<method name='GetCapabilities'><arg type='as' direction='out'/></method>
<method name='Notify'><arg type='s' direction='in'/><arg type='u' direction='in'/><arg type='s' direction='in'/><arg type='s' direction='in'/><arg type='s' direction='in'/><arg type='as' direction='in'/><arg type='a{sv}' direction='in'/><arg type='i' direction='in'/><arg type='u' direction='out'/></method>
<method name='CloseNotification'><arg type='u' direction='in'/></method>
<method name='GetServerInformation'><arg type='s' direction='out'/><arg type='s' direction='out'/><arg type='s' direction='out'/><arg type='s' direction='out'/></method>
<signal name='NotificationClosed'><arg type='u'/><arg type='u'/></signal>
<signal name='ActionInvoked'><arg type='u'/><arg type='s'/></signal>
</interface></node>";

#[repr(C)]
struct VTable {
    method: Option<Method>,
    get_property: Handle,
    set_property: Handle,
    padding: [Handle; 8],
}

macro_rules! api {
    ($($field:ident: $symbol:literal => $ty:ty),+ $(,)?) => {
        struct Api { _library: Library, $($field: $ty,)+ }
        impl Api {
            fn load() -> Result<Self, libloading::Error> {
                // SAFETY: these signatures match the installed GLib/GIO ABI.
                // The library remains loaded for the process lifetime.
                unsafe {
                    let library = Library::new("libgio-2.0.so.0")?;
                    Ok(Self { $($field: *library.get(concat!($symbol, "\0").as_bytes())?,)+ _library: library })
                }
            }
        }
    };
}
api! {
    node: "g_dbus_node_info_new_for_xml" => unsafe extern "C" fn(Str, *mut Handle) -> Handle,
    interface: "g_dbus_node_info_lookup_interface" => unsafe extern "C" fn(Handle, Str) -> Handle,
    node_unref: "g_dbus_node_info_unref" => unsafe extern "C" fn(Handle),
    register: "g_dbus_connection_register_object" => unsafe extern "C" fn(Handle, Str, Handle, *const VTable, Handle, Option<unsafe extern "C" fn(Handle)>, *mut Handle) -> u32,
    unregister: "g_dbus_connection_unregister_object" => unsafe extern "C" fn(Handle, u32) -> c_int,
    call: "g_dbus_connection_call_sync" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, c_int, c_int, Handle, *mut Handle) -> Handle,
    call_async: "g_dbus_connection_call" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, c_int, c_int, Handle, Option<unsafe extern "C" fn(Handle, Handle, Handle)>, Handle),
    call_finish: "g_dbus_connection_call_finish" => unsafe extern "C" fn(Handle, Handle, *mut Handle) -> Handle,
    emit: "g_dbus_connection_emit_signal" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, *mut Handle) -> c_int,
    reply: "g_dbus_method_invocation_return_value" => unsafe extern "C" fn(Handle, Handle),
    reply_error: "g_dbus_method_invocation_return_dbus_error" => unsafe extern "C" fn(Handle, Str, Str),
    variant_unref: "g_variant_unref" => unsafe extern "C" fn(Handle),
    child: "g_variant_get_child_value" => unsafe extern "C" fn(Handle, usize) -> Handle,
    children: "g_variant_n_children" => unsafe extern "C" fn(Handle) -> usize,
    lookup: "g_variant_lookup_value" => unsafe extern "C" fn(Handle, Str, Str) -> Handle,
    string: "g_variant_get_string" => unsafe extern "C" fn(Handle, *mut usize) -> Str,
    uint: "g_variant_get_uint32" => unsafe extern "C" fn(Handle) -> u32,
    int: "g_variant_get_int32" => unsafe extern "C" fn(Handle) -> i32,
    boolean: "g_variant_get_boolean" => unsafe extern "C" fn(Handle) -> c_int,
    byte: "g_variant_get_byte" => unsafe extern "C" fn(Handle) -> u8,
    fixed_array: "g_variant_get_fixed_array" => unsafe extern "C" fn(Handle, *mut usize, usize) -> Handle,
    new_string: "g_variant_new_string" => unsafe extern "C" fn(Str) -> Handle,
    new_uint: "g_variant_new_uint32" => unsafe extern "C" fn(u32) -> Handle,
    new_int: "g_variant_new_int32" => unsafe extern "C" fn(i32) -> Handle,
    new_bool: "g_variant_new_boolean" => unsafe extern "C" fn(c_int) -> Handle,
    new_fixed_array: "g_variant_new_fixed_array" => unsafe extern "C" fn(Str, *const c_void, usize, usize) -> Handle,
    new_array: "g_variant_new_array" => unsafe extern "C" fn(Str, *const Handle, usize) -> Handle,
    new_variant: "g_variant_new_variant" => unsafe extern "C" fn(Handle) -> Handle,
    new_entry: "g_variant_new_dict_entry" => unsafe extern "C" fn(Handle, Handle) -> Handle,
    new_tuple: "g_variant_new_tuple" => unsafe extern "C" fn(*const Handle, usize) -> Handle,
    new_strv: "g_variant_new_strv" => unsafe extern "C" fn(*const Str, isize) -> Handle,
    timeout_source: "g_timeout_source_new" => unsafe extern "C" fn(u32) -> Handle,
    source_callback: "g_source_set_callback" => unsafe extern "C" fn(Handle, Option<unsafe extern "C" fn(Handle) -> c_int>, Handle, Option<unsafe extern "C" fn(Handle)>),
    source_attach: "g_source_attach" => unsafe extern "C" fn(Handle, Handle) -> u32,
    source_destroy: "g_source_destroy" => unsafe extern "C" fn(Handle),
    source_unref: "g_source_unref" => unsafe extern "C" fn(Handle),
}
fn api() -> &'static Api {
    static API: OnceLock<Api> = OnceLock::new();
    API.get_or_init(|| Api::load().expect("system GIO notification API"))
}
struct Variant(Handle);
impl Variant {
    fn owned(handle: Handle) -> Option<Self> {
        (!handle.is_null()).then(|| Self(handle))
    }
    fn child(&self, index: usize) -> Self {
        // All indices used by the server follow the registered method signature.
        Self(unsafe { (api().child)(self.0, index) })
    }
    fn string(&self) -> String {
        // The string's bytes remain valid for the variant lifetime. Cap text
        // before allocating owned data; the interface ensures UTF-8 strings.
        unsafe { CStr::from_ptr((api().string)(self.0, ptr::null_mut())) }
            .to_string_lossy()
            .chars()
            .take(4096)
            .collect()
    }
    fn uint(&self) -> u32 {
        unsafe { (api().uint)(self.0) }
    }
    fn int(&self) -> i32 {
        unsafe { (api().int)(self.0) }
    }
    fn boolean(&self) -> bool {
        unsafe { (api().boolean)(self.0) != 0 }
    }
    fn byte(&self) -> u8 {
        unsafe { (api().byte)(self.0) }
    }
    fn lookup(&self, key: &CStr, signature: &CStr) -> Option<Self> {
        Self::owned(unsafe { (api().lookup)(self.0, key.as_ptr(), signature.as_ptr()) })
    }
    fn raw_icon(&self) -> Option<Icon> {
        let data = self.child(6);
        let mut length = 0;
        let bytes = unsafe { (api().fixed_array)(data.0, &mut length, 1) };
        if bytes.is_null() || length == 0 || length > 16 * 1024 * 1024 {
            return None;
        }
        // The fixed array is borrowed until `data` is dropped.
        let bytes = unsafe { std::slice::from_raw_parts(bytes.cast::<u8>(), length) };
        crate::images::Pixels::from_notification(
            self.child(0).int(),
            self.child(1).int(),
            self.child(2).int(),
            self.child(3).boolean(),
            self.child(4).int(),
            self.child(5).int(),
            bytes,
        )
        .map(|pixels| Icon::Pixels(Arc::new(pixels)))
    }
}
impl Drop for Variant {
    fn drop(&mut self) {
        unsafe { (api().variant_unref)(self.0) }
    }
}

enum Artwork<'a> {
    File(&'a str),
    Pixels(&'a crate::images::Pixels),
}

/// Build the standard Notify message for our own applications.
fn notice_parameters(
    app: &CStr,
    icon: &CStr,
    summary: &str,
    body: &str,
    timeout: i32,
    artwork: Option<Artwork<'_>>,
) -> io::Result<Handle> {
    let summary = CString::new(summary)?;
    let body = CString::new(body)?;
    // GVariant copies each string and the tuple consumes the floating children.
    unsafe {
        let a = api();
        let hints = if let Some(artwork) = artwork {
            let (key, value) = match artwork {
                Artwork::File(path) => {
                    let path = CString::new(path)?;
                    (c"image-path", (a.new_string)(path.as_ptr()))
                }
                Artwork::Pixels(pixels) => {
                    // The renderer holds premultiplied RGBA. Send opaque RGB
                    // to avoid applying alpha twice in the receiving daemon.
                    let rgb: Vec<u8> = pixels
                        .bytes
                        .chunks_exact(4)
                        .flat_map(|px| [px[0], px[1], px[2]])
                        .collect();
                    let fields = [
                        (a.new_int)(pixels.width as i32),
                        (a.new_int)(pixels.height as i32),
                        (a.new_int)(pixels.width as i32 * 3),
                        (a.new_bool)(0),
                        (a.new_int)(8),
                        (a.new_int)(3),
                        (a.new_fixed_array)(c"y".as_ptr(), rgb.as_ptr().cast(), rgb.len(), 1),
                    ];
                    (c"image-data", (a.new_tuple)(fields.as_ptr(), fields.len()))
                }
            };
            let entry = (a.new_entry)((a.new_string)(key.as_ptr()), (a.new_variant)(value));
            (a.new_array)(c"{sv}".as_ptr(), &entry, 1)
        } else {
            (a.new_array)(c"{sv}".as_ptr(), ptr::null(), 0)
        };
        let fields = [
            (a.new_string)(app.as_ptr()),
            (a.new_uint)(0),
            (a.new_string)(icon.as_ptr()),
            (a.new_string)(summary.as_ptr()),
            (a.new_string)(body.as_ptr()),
            (a.new_strv)(ptr::null(), 0),
            hints,
            (a.new_int)(timeout),
        ];
        Ok((a.new_tuple)(fields.as_ptr(), fields.len()))
    }
}

/// Send through the existing notification service on a caller-owned worker.
pub(super) fn send_timer_notice(summary: &str, body: &str) -> io::Result<()> {
    send_worker_notice(c"Shell Lab Timer", c"appointment-soon", summary, body, 0)
}

pub(super) fn send_utility_notice(summary: &str, body: &str) -> io::Result<()> {
    send_worker_notice(c"Shell Lab", c"dialog-error", summary, body, -1)
}

fn send_worker_notice(
    app: &CStr,
    icon: &CStr,
    summary: &str,
    body: &str,
    timeout: i32,
) -> io::Result<()> {
    let session = SessionConnection::connect()
        .ok_or_else(|| io::Error::other("Could not connect to the session bus"))?;
    let parameters = notice_parameters(app, icon, summary, body, timeout, None)?;
    // SAFETY: the connection and variant reply are owned here. The floating
    // tuple is consumed by the synchronous call.
    unsafe {
        let result = Variant::owned((api().call)(
            session.raw(),
            NAME.as_ptr(),
            PATH.as_ptr(),
            NAME.as_ptr(),
            c"Notify".as_ptr(),
            parameters,
            ptr::null_mut(),
            1,
            2000,
            ptr::null_mut(),
            ptr::null_mut(),
        ));
        result
            .map(|_| ())
            .ok_or_else(|| io::Error::other("Notification service did not accept the notice"))
    }
}

unsafe extern "C" fn music_notice_done(source: Handle, result: Handle, _: Handle) {
    // SAFETY: GIO owns the connection and result until this completion.
    let reply = Variant::owned(unsafe { (api().call_finish)(source, result, ptr::null_mut()) });
    if reply.is_none() {
        eprintln!("Music notification delivery: notification service unavailable");
    }
}

/// The playback worker already owns a private GIO connection and context.
/// Send without blocking the audio event loop, using the daemon's default
/// expiration, the current album artwork, and a themed fallback icon.
pub(super) fn send_music_notice(
    session: &SessionConnection,
    artist: &str,
    title: &str,
    artwork: Option<&str>,
) -> io::Result<()> {
    send_track_notice(
        session,
        c"Shell Lab Music",
        artist,
        title,
        artwork.map(Artwork::File),
    )
}

pub(super) fn send_spotify_notice(
    session: &SessionConnection,
    reading: &crate::media::Reading,
) -> io::Result<()> {
    let artwork = reading.cover.as_deref().map(Artwork::Pixels).or_else(|| {
        reading
            .artwork
            .as_deref()
            .filter(|path| path.starts_with('/'))
            .map(Artwork::File)
    });
    send_track_notice(
        session,
        c"Shell Lab Spotify",
        &reading.artist,
        &reading.title,
        artwork,
    )
}

fn send_track_notice(
    session: &SessionConnection,
    app: &CStr,
    artist: &str,
    title: &str,
    artwork: Option<Artwork<'_>>,
) -> io::Result<()> {
    let parameters = notice_parameters(app, c"audio-x-generic", artist, title, -1, artwork)?;
    // SAFETY: GIO retains the connection for the asynchronous call and
    // consumes the floating parameters. No callback data is borrowed.
    unsafe {
        (api().call_async)(
            session.raw(),
            NAME.as_ptr(),
            PATH.as_ptr(),
            NAME.as_ptr(),
            c"Notify".as_ptr(),
            parameters,
            ptr::null_mut(),
            1,
            2000,
            ptr::null_mut(),
            Some(music_notice_done),
            ptr::null_mut(),
        );
    }
    Ok(())
}

struct Server<'a> {
    current: &'a mut Current,
    icons: Icons,
    shared: &'a Shared,
    wake: &'a mut UnixStream,
    connection: Handle,
}
impl Server<'_> {
    fn snapshot(&mut self) {
        if self.current.show_at.is_some() {
            publish(self.shared, self.wake, &None);
        } else {
            publish(self.shared, self.wake, &self.current.notice);
        }
    }
    fn signal_closed(&self, id: u32, reason: u32) {
        // Floating tuples and their children are consumed by GIO.
        unsafe {
            let values = [(api().new_uint)(id), (api().new_uint)(reason)];
            self.emit(c"NotificationClosed", &values);
        }
    }
    fn emit(&self, signal: &CStr, values: &[Handle]) {
        unsafe {
            let parameters = (api().new_tuple)(values.as_ptr(), values.len());
            if (api().emit)(
                self.connection,
                ptr::null(),
                PATH.as_ptr(),
                NAME.as_ptr(),
                signal.as_ptr(),
                parameters,
                ptr::null_mut(),
            ) == 0
            {
                eprintln!("Notification signal could not be sent");
            }
        }
    }
    fn close(&mut self, id: u32, reason: u32) {
        if self.current.close(id) {
            self.signal_closed(id, reason);
            self.snapshot();
        }
    }
    fn expire(&mut self) {
        let now = Instant::now();
        if self
            .current
            .deadline
            .is_some_and(|deadline| deadline <= now)
            && let Some(notice) = &self.current.notice
        {
            self.close(notice.id, 1);
        } else if self.current.show_if_due(now) {
            self.snapshot();
        }
    }
    fn intent(&mut self, intent: Intent) {
        let Some(notice) = &self.current.notice else {
            return;
        };
        let generation = match intent {
            Intent::Dismiss(g) | Intent::Invoke(g, _) => g,
        };
        if notice.generation != generation {
            return;
        }
        let id = notice.id;
        if let Intent::Invoke(_, index) = intent {
            let Some((key, _)) = notice.actions.get(index) else {
                return;
            };
            let Ok(key) = CString::new(key.as_str()) else {
                return;
            };
            unsafe {
                self.emit(
                    c"ActionInvoked",
                    &[(api().new_uint)(id), (api().new_string)(key.as_ptr())],
                );
            }
            if notice.resident {
                return;
            }
        }
        self.close(id, 2);
    }
    fn icon(&self, hints: &Variant, app_icon: String) -> Option<Icon> {
        for key in [c"image-data", c"image_data", c"icon_data"] {
            if let Some(icon) = hints
                .lookup(key, c"(iiibiiay)")
                .and_then(|value| value.raw_icon())
            {
                return Some(icon);
            }
        }
        for name in [c"image-path", c"image_path"]
            .into_iter()
            .filter_map(|key| hints.lookup(key, c"s").map(|v| v.string()))
            .chain([app_icon])
        {
            let path = crate::media::artwork_path(&name).or_else(|| self.icons.find(&name));
            if let Some(path) = path {
                return Some(Icon::File(path));
            }
        }
        None
    }
}

unsafe extern "C" fn method(
    _: Handle,
    _: Str,
    _: Str,
    _: Str,
    method: Str,
    params: Handle,
    invocation: Handle,
    data: Handle,
) {
    // SAFETY: GDBus dispatches on the registration thread's context. The
    // borrowed callback data remains alive until the object is unregistered.
    let server = unsafe { &mut *data.cast::<Server<'_>>() };
    // The incoming parameter tuple is borrowed by the callback, unlike its children.
    let params = std::mem::ManuallyDrop::new(Variant(params));
    server.expire();
    let result = match unsafe { CStr::from_ptr(method) }.to_bytes() {
        b"GetCapabilities" => unsafe {
            let names = [
                c"body".as_ptr(),
                c"icon-static".as_ptr(),
                c"actions".as_ptr(),
            ];
            (api().new_tuple)(
                [(api().new_strv)(names.as_ptr(), names.len() as isize)].as_ptr(),
                1,
            )
        },
        b"GetServerInformation" => unsafe {
            let names = [c"Shell Lab", c"Shell Lab", c"0.2", c"1.3"];
            let values = names.map(|name| (api().new_string)(name.as_ptr()));
            (api().new_tuple)(values.as_ptr(), values.len())
        },
        b"CloseNotification" => {
            let id = params.child(0).uint();
            if server
                .current
                .notice
                .as_ref()
                .is_none_or(|notice| notice.id != id)
            {
                unsafe {
                    (api().reply_error)(
                        invocation,
                        c"org.freedesktop.Notifications.Error.InvalidNotification".as_ptr(),
                        c"".as_ptr(),
                    )
                };
                return;
            }
            server.close(id, 3);
            unsafe { (api().new_tuple)(ptr::null(), 0) }
        }
        b"Notify" => {
            let hints = params.child(6);
            let actions = params.child(5);
            let count = unsafe { (api().children)(actions.0) };
            let actions = (0..(count / 2).min(8))
                .map(|index| {
                    (
                        actions.child(index * 2).string(),
                        actions.child(index * 2 + 1).string(),
                    )
                })
                .collect();
            let incoming = Incoming {
                replaces: params.child(1).uint(),
                app_name: params.child(0).string(),
                summary: params.child(3).string(),
                body: params.child(4).string(),
                icon: server.icon(&hints, params.child(2).string()),
                actions,
                resident: hints.lookup(c"resident", c"b").is_some_and(|v| v.boolean()),
                timeout: if hints
                    .lookup(c"urgency", c"y")
                    .is_some_and(|value| value.byte() == 2)
                {
                    0
                } else {
                    params.child(7).int()
                },
            };
            let (id, superseded) = server.current.notify(incoming, Instant::now());
            if let Some(old) = superseded {
                server.signal_closed(old, 4);
            }
            if superseded != Some(id) {
                server.snapshot();
            }
            unsafe { (api().new_tuple)([(api().new_uint)(id)].as_ptr(), 1) }
        }
        _ => {
            unsafe {
                (api().reply_error)(
                    invocation,
                    c"org.freedesktop.DBus.Error.UnknownMethod".as_ptr(),
                    c"Unknown notification method".as_ptr(),
                )
            };
            return;
        }
    };
    unsafe { (api().reply)(invocation, result) };
}

fn bus_name(connection: Handle, request: bool) -> Option<u32> {
    // RequestName flag 4 is DO_NOT_QUEUE. Never replace an existing daemon.
    let response = unsafe {
        let mut args = vec![(api().new_string)(NAME.as_ptr())];
        if request {
            args.push((api().new_uint)(4));
        }
        (api().call)(
            connection,
            DBUS.as_ptr(),
            DBUS_PATH.as_ptr(),
            DBUS.as_ptr(),
            if request {
                c"RequestName"
            } else {
                c"ReleaseName"
            }
            .as_ptr(),
            (api().new_tuple)(args.as_ptr(), args.len()),
            ptr::null_mut(),
            1,
            2000,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    Variant::owned(response).map(|value| value.child(0).uint())
}

unsafe extern "C" fn timeout(_: Handle) -> c_int {
    0
}

fn wait(context: &Context, deadline: Option<Instant>) {
    // A one-shot GLib source wakes the context at the nearest expiration.
    // Destroy it after any other event, so replacement cannot leave a stale timer.
    let source = deadline.map(|deadline| unsafe {
        let millis = deadline
            .saturating_duration_since(Instant::now())
            .as_millis();
        let source = (api().timeout_source)((millis + 1).min(u32::MAX as u128) as u32);
        (api().source_callback)(source, Some(timeout), ptr::null_mut(), None);
        (api().source_attach)(source, context.raw());
        source
    });
    context.iterate();
    if let Some(source) = source {
        unsafe {
            (api().source_destroy)(source);
            (api().source_unref)(source);
        }
    }
}

pub(super) fn serve(
    context: Arc<Context>,
    shared: &Shared,
    mut wake: UnixStream,
    intents: mpsc::Receiver<Intent>,
    ready: mpsc::SyncSender<io::Result<()>>,
) {
    let _guard = context.enter();
    let mut ready = Some(ready);
    let mut current = Current::default();
    let mut unavailable = false;
    while !shared.stopped.load(Ordering::Acquire) {
        let result = SessionConnection::connect()
            .ok_or_else(|| io::Error::other("Could not connect to the session bus"))
            .and_then(|session| {
                serve_connection(
                    &context,
                    shared,
                    &mut wake,
                    &intents,
                    &mut ready,
                    &mut current,
                    &session,
                )
            });
        if let Some(startup) = ready.take() {
            let _ = startup.send(result);
            return;
        }
        if shared.stopped.load(Ordering::Acquire) {
            break;
        }
        if current.notice.take().is_some() {
            current.deadline = None;
            current.show_at = None;
            publish(shared, &mut wake, &None);
        }
        if !unavailable || result.is_ok() {
            eprintln!(
                "Notification service disconnected; retrying: {}",
                result
                    .err()
                    .map_or_else(|| "session bus closed".into(), |error| error.to_string())
            );
            unavailable = true;
        }
        for _ in intents.try_iter() {}
        std::thread::park_timeout(Duration::from_secs(1));
    }
}

fn serve_connection(
    context: &Context,
    shared: &Shared,
    wake: &mut UnixStream,
    intents: &mpsc::Receiver<Intent>,
    ready: &mut Option<mpsc::SyncSender<io::Result<()>>>,
    current: &mut Current,
    session: &SessionConnection,
) -> io::Result<()> {
    let connection = session.raw();
    let node = unsafe { (api().node)(XML.as_ptr(), ptr::null_mut()) };
    if node.is_null() {
        return Err(io::Error::other("Invalid notification introspection"));
    }
    let mut server = Server {
        current,
        icons: Icons::open(),
        shared,
        wake,
        connection,
    };
    let vtable = VTable {
        method: Some(method),
        get_property: ptr::null_mut(),
        set_property: ptr::null_mut(),
        padding: [ptr::null_mut(); 8],
    };
    let registration = unsafe {
        (api().register)(
            connection,
            PATH.as_ptr(),
            (api().interface)(node, NAME.as_ptr()),
            &vtable,
            (&mut server as *mut Server<'_>).cast(),
            None,
            ptr::null_mut(),
        )
    };
    let owned = registration != 0 && bus_name(connection, true) == Some(1);
    if owned {
        if let Some(startup) = ready.take() {
            let _ = startup.send(Ok(()));
        }
        while !shared.stopped.load(Ordering::Acquire) && !session.closed() {
            server.expire();
            for intent in intents.try_iter() {
                server.intent(intent);
            }
            wait(context, server.current.next_deadline());
        }
        if !session.closed() {
            bus_name(connection, false);
        }
    }
    unsafe {
        if registration != 0 {
            (api().unregister)(connection, registration);
        }
        (api().node_unref)(node);
    }
    if owned {
        Ok(())
    } else {
        Err(io::Error::other(
            "Could not own org.freedesktop.Notifications (another notification daemon may be running)",
        ))
    }
}
