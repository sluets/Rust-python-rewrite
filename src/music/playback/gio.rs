//! GIO owns the MPRIS registration and asynchronous subprocess completion.
//! All handles and callbacks remain on the playback worker's main context.
use super::*;
use crate::media::gio::SessionConnection;
use libloading::Library;
use std::{
    ffi::{CStr, CString, OsString, c_char, c_int, c_void},
    os::unix::ffi::OsStrExt,
    ptr,
    sync::OnceLock,
};
type Handle = *mut c_void;
type Str = *const c_char;
type Method = unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, Handle);
type Get = unsafe extern "C" fn(Handle, Str, Str, Str, Str, *mut Handle, Handle) -> Handle;
type Set = unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, *mut Handle, Handle) -> c_int;
#[repr(C)]
struct VTable {
    method: Option<Method>,
    get: Option<Get>,
    set: Option<Set>,
    padding: [Handle; 8],
}
const NAME: &CStr = c"org.mpris.MediaPlayer2.ShellLab";
const ROOT: &CStr = c"org.mpris.MediaPlayer2";
const PLAYER: &CStr = c"org.mpris.MediaPlayer2.Player";
const PATH: &CStr = c"/org/mpris/MediaPlayer2";
const XML: &CStr = c"<node>
<interface name='org.mpris.MediaPlayer2'>
<method name='Raise'/><method name='Quit'/>
<property name='CanQuit' type='b' access='read'/>
<property name='CanRaise' type='b' access='read'/>
<property name='HasTrackList' type='b' access='read'/>
<property name='Identity' type='s' access='read'/>
<property name='SupportedUriSchemes' type='as' access='read'/>
<property name='SupportedMimeTypes' type='as' access='read'/>
</interface>
<interface name='org.mpris.MediaPlayer2.Player'>
<method name='Next'/><method name='Previous'/><method name='Pause'/><method name='PlayPause'/><method name='Stop'/><method name='Play'/>
<method name='Seek'><arg type='x' direction='in'/></method>
<method name='SetPosition'><arg type='o' direction='in'/><arg type='x' direction='in'/></method>
<method name='OpenUri'><arg type='s' direction='in'/></method>
<signal name='Seeked'><arg type='x'/></signal>
<property name='PlaybackStatus' type='s' access='read'/>
<property name='Rate' type='d' access='readwrite'/>
<property name='Shuffle' type='b' access='readwrite'/>
<property name='LoopStatus' type='s' access='readwrite'/>
<property name='Metadata' type='a{sv}' access='read'/>
<property name='Volume' type='d' access='readwrite'/>
<property name='Position' type='x' access='read'/>
<property name='MinimumRate' type='d' access='read'/>
<property name='MaximumRate' type='d' access='read'/>
<property name='CanGoNext' type='b' access='read'/>
<property name='CanGoPrevious' type='b' access='read'/>
<property name='CanPlay' type='b' access='read'/>
<property name='CanPause' type='b' access='read'/>
<property name='CanSeek' type='b' access='read'/>
<property name='CanControl' type='b' access='read'/>
</interface></node>";

macro_rules! bindings {
    ($($field:ident: $symbol:literal => $ty:ty),+ $(,)?) => {
        struct Api { _library: Library, $($field: $ty,)+ }
        impl Api {
            fn load() -> Result<Self, libloading::Error> {
                // SAFETY: signatures match the installed GLib/GIO headers.
                // Retain the shared library with each function pointer.
                unsafe {
                    let library = Library::new("libgio-2.0.so.0")?;
                    Ok(Self { $($field: *library.get(concat!($symbol, "\0").as_bytes())?,)+ _library: library })
                }
            }
        }
    };
}
bindings! {
    node: "g_dbus_node_info_new_for_xml" => unsafe extern "C" fn(Str, *mut Handle) -> Handle,
    interface: "g_dbus_node_info_lookup_interface" => unsafe extern "C" fn(Handle, Str) -> Handle,
    node_unref: "g_dbus_node_info_unref" => unsafe extern "C" fn(Handle),
    register: "g_dbus_connection_register_object" => unsafe extern "C" fn(Handle, Str, Handle, *const VTable, Handle, Option<unsafe extern "C" fn(Handle)>, *mut Handle) -> u32,
    unregister: "g_dbus_connection_unregister_object" => unsafe extern "C" fn(Handle, u32) -> c_int,
    call: "g_dbus_connection_call_sync" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, Handle, c_int, c_int, Handle, *mut Handle) -> Handle,
    emit: "g_dbus_connection_emit_signal" => unsafe extern "C" fn(Handle, Str, Str, Str, Str, Handle, *mut Handle) -> c_int,
    reply: "g_dbus_method_invocation_return_value" => unsafe extern "C" fn(Handle, Handle),
    error: "g_dbus_method_invocation_return_dbus_error" => unsafe extern "C" fn(Handle, Str, Str),
    child: "g_variant_get_child_value" => unsafe extern "C" fn(Handle, usize) -> Handle,
    unref: "g_variant_unref" => unsafe extern "C" fn(Handle),
    get_string: "g_variant_get_string" => unsafe extern "C" fn(Handle, *mut usize) -> Str,
    get_i64: "g_variant_get_int64" => unsafe extern "C" fn(Handle) -> i64,
    get_uint: "g_variant_get_uint32" => unsafe extern "C" fn(Handle) -> u32,
    get_bool: "g_variant_get_boolean" => unsafe extern "C" fn(Handle) -> c_int,
    get_double: "g_variant_get_double" => unsafe extern "C" fn(Handle) -> f64,
    new_string: "g_variant_new_string" => unsafe extern "C" fn(Str) -> Handle,
    new_path: "g_variant_new_object_path" => unsafe extern "C" fn(Str) -> Handle,
    new_bool: "g_variant_new_boolean" => unsafe extern "C" fn(c_int) -> Handle,
    new_i64: "g_variant_new_int64" => unsafe extern "C" fn(i64) -> Handle,
    new_uint: "g_variant_new_uint32" => unsafe extern "C" fn(u32) -> Handle,
    new_double: "g_variant_new_double" => unsafe extern "C" fn(f64) -> Handle,
    new_variant: "g_variant_new_variant" => unsafe extern "C" fn(Handle) -> Handle,
    new_entry: "g_variant_new_dict_entry" => unsafe extern "C" fn(Handle, Handle) -> Handle,
    new_tuple: "g_variant_new_tuple" => unsafe extern "C" fn(*const Handle, usize) -> Handle,
    new_array: "g_variant_new_array" => unsafe extern "C" fn(Handle, *const Handle, usize) -> Handle,
    new_strv: "g_variant_new_strv" => unsafe extern "C" fn(*const Str, isize) -> Handle,
    type_new: "g_variant_type_new" => unsafe extern "C" fn(Str) -> Handle,
    type_free: "g_variant_type_free" => unsafe extern "C" fn(Handle),
    object_unref: "g_object_unref" => unsafe extern "C" fn(Handle),
    launcher_new: "g_subprocess_launcher_new" => unsafe extern "C" fn(c_int) -> Handle,
    launcher_child_setup: "g_subprocess_launcher_set_child_setup" => unsafe extern "C" fn(Handle, Option<unsafe extern "C" fn(Handle)>, Handle, Option<unsafe extern "C" fn(Handle)>),
    launcher_spawn: "g_subprocess_launcher_spawnv" => unsafe extern "C" fn(Handle, *const Str, *mut Handle) -> Handle,
    wait_async: "g_subprocess_wait_async" => unsafe extern "C" fn(Handle, Handle, Option<unsafe extern "C" fn(Handle, Handle, Handle)>, Handle),
    wait_finish: "g_subprocess_wait_finish" => unsafe extern "C" fn(Handle, Handle, *mut Handle) -> c_int,
    wait: "g_subprocess_wait" => unsafe extern "C" fn(Handle, Handle, *mut Handle) -> c_int,
    identifier: "g_subprocess_get_identifier" => unsafe extern "C" fn(Handle) -> Str,
    successful: "g_subprocess_get_successful" => unsafe extern "C" fn(Handle) -> c_int,
    force_exit: "g_subprocess_force_exit" => unsafe extern "C" fn(Handle),
    timeout: "g_timeout_source_new" => unsafe extern "C" fn(u32) -> Handle,
    source_callback: "g_source_set_callback" => unsafe extern "C" fn(Handle, Option<unsafe extern "C" fn(Handle) -> c_int>, Handle, Option<unsafe extern "C" fn(Handle)>),
    source_attach: "g_source_attach" => unsafe extern "C" fn(Handle, Handle) -> u32,
    source_destroy: "g_source_destroy" => unsafe extern "C" fn(Handle),
    source_unref: "g_source_unref" => unsafe extern "C" fn(Handle),
    iterate: "g_main_context_iteration" => unsafe extern "C" fn(Handle, c_int) -> c_int,
}
fn api() -> &'static Api {
    static API: OnceLock<Api> = OnceLock::new();
    API.get_or_init(|| Api::load().expect("installed GIO playback API"))
}
fn text(value: &str) -> CString {
    CString::new(value.replace('\0', "")).expect("NUL removed")
}
fn string(value: &str) -> Handle {
    unsafe { (api().new_string)(text(value).as_ptr()) }
}
fn boolean(value: bool) -> Handle {
    unsafe { (api().new_bool)(value.into()) }
}
fn integer(value: u64) -> Handle {
    unsafe { (api().new_i64)(value.min(i64::MAX as u64) as i64) }
}
fn double(value: f64) -> Handle {
    unsafe { (api().new_double)(value) }
}
fn strings(values: &[&str]) -> Handle {
    let values: Vec<_> = values.iter().map(|value| text(value)).collect();
    let pointers: Vec<_> = values.iter().map(|value| value.as_ptr()).collect();
    unsafe { (api().new_strv)(pointers.as_ptr(), pointers.len() as isize) }
}
fn tuple(values: &[Handle]) -> Handle {
    unsafe { (api().new_tuple)(values.as_ptr(), values.len()) }
}
fn dictionary(values: &[(&str, Handle)]) -> Handle {
    // GVariant constructors sink the floating child references.
    let entries: Vec<_> = values
        .iter()
        .map(|(key, value)| unsafe { (api().new_entry)(string(key), (api().new_variant)(*value)) })
        .collect();
    unsafe {
        let kind = (api().type_new)(c"{sv}".as_ptr());
        let array = (api().new_array)(kind, entries.as_ptr(), entries.len());
        (api().type_free)(kind);
        array
    }
}
fn file_uri(path: &Path) -> String {
    use std::fmt::Write as _;
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(byte) {
            uri.push(*byte as char);
        } else {
            let _ = write!(&mut uri, "%{byte:02X}");
        }
    }
    uri
}
fn metadata(s: &Snapshot) -> Handle {
    let Some(track) = &s.track else {
        return dictionary(&[]);
    };
    let mut entries = vec![
        ("mpris:trackid", unsafe {
            (api().new_path)(text(&s.object_path()).as_ptr())
        }),
        ("xesam:title", string(&track.title)),
        ("xesam:artist", strings(&[&track.artist])),
        ("xesam:album", string(&track.album)),
        ("xesam:url", string(&file_uri(&track.path))),
    ];
    if let Some(length) = track.length {
        entries.push(("mpris:length", integer(length)));
    }
    if let Some(path) = &s.artwork {
        entries.push(("mpris:artUrl", string(&file_uri(path))));
    }
    dictionary(&entries)
}
fn property(s: &Snapshot, interface: &CStr, name: &CStr) -> Handle {
    if interface == ROOT {
        return match name.to_bytes() {
            b"CanQuit" => boolean(true),
            b"CanRaise" | b"HasTrackList" => boolean(false),
            b"Identity" => string("Shell Lab Music"),
            b"SupportedUriSchemes" | b"SupportedMimeTypes" => strings(&[]),
            _ => ptr::null_mut(),
        };
    }
    match name.to_bytes() {
        b"PlaybackStatus" => string(match s.status {
            Status::Playing => "Playing",
            Status::Paused => "Paused",
            Status::Stopped => "Stopped",
        }),
        b"Metadata" => metadata(s),
        b"Rate" | b"MinimumRate" | b"MaximumRate" => double(1.),
        b"Volume" => double(s.volume),
        b"Position" => integer(s.position_at(Instant::now())),
        b"Shuffle" => boolean(s.shuffle),
        b"LoopStatus" => string(if s.repeat { "Track" } else { "None" }),
        b"CanControl" => boolean(true),
        b"CanPlay" | b"CanPause" => boolean(s.track.is_some()),
        b"CanGoNext" => boolean(s.next),
        b"CanGoPrevious" => boolean(s.previous),
        b"CanSeek" => boolean(
            s.track.as_ref().is_some_and(|t| t.length.is_some()) && s.status != Status::Stopped,
        ),
        _ => ptr::null_mut(),
    }
}
struct Data {
    state: Snapshot,
    commands: Vec<Command>,
}
unsafe extern "C" fn get(
    _: Handle,
    _: Str,
    _: Str,
    interface: Str,
    name: Str,
    _: *mut Handle,
    data: Handle,
) -> Handle {
    // SAFETY: GDBus invokes this callback on the worker context with its
    // registered Data and borrowed, NUL-terminated interface/property names.
    let data = unsafe { &*data.cast::<Data>() };
    property(&data.state, unsafe { CStr::from_ptr(interface) }, unsafe {
        CStr::from_ptr(name)
    })
}
unsafe extern "C" fn set(
    _: Handle,
    _: Str,
    _: Str,
    _: Str,
    name: Str,
    value: Handle,
    _: *mut Handle,
    data: Handle,
) -> c_int {
    let data = unsafe { &mut *data.cast::<Data>() };
    let command = match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"Volume" => {
            let value = unsafe { (api().get_double)(value) };
            if !(0. ..=2.).contains(&value) {
                return 0;
            }
            Command::Volume(value)
        }
        b"Shuffle" => Command::Shuffle(unsafe { (api().get_bool)(value) } != 0),
        b"LoopStatus" => {
            let value = unsafe { CStr::from_ptr((api().get_string)(value, ptr::null_mut())) };
            match value.to_bytes() {
                b"Track" => Command::Repeat(true),
                b"None" => Command::Repeat(false),
                _ => return 0,
            }
        }
        b"Rate" => return (unsafe { (api().get_double)(value) } == 1.).into(),
        _ => return 0,
    };
    data.commands.push(command);
    1
}
unsafe extern "C" fn method(
    _: Handle,
    _: Str,
    _: Str,
    _: Str,
    name: Str,
    params: Handle,
    invocation: Handle,
    data: Handle,
) {
    let data = unsafe { &mut *data.cast::<Data>() };
    let command = match unsafe { CStr::from_ptr(name) }.to_bytes() {
        b"Play" => Command::Play,
        b"Pause" => Command::Pause,
        b"PlayPause" => Command::Toggle,
        b"Stop" => Command::Stop,
        b"Next" => Command::Next,
        b"Previous" => Command::Previous,
        b"Quit" => Command::Quit,
        b"Seek" => unsafe {
            let offset = (api().child)(params, 0);
            let value = (api().get_i64)(offset);
            (api().unref)(offset);
            Command::Seek(value)
        },
        b"SetPosition" => unsafe {
            let track = (api().child)(params, 0);
            let position = (api().child)(params, 1);
            let id = CStr::from_ptr((api().get_string)(track, ptr::null_mut()))
                .to_string_lossy()
                .into_owned();
            let value = (api().get_i64)(position);
            (api().unref)(track);
            (api().unref)(position);
            Command::SetPosition(id, value)
        },
        _ => {
            unsafe {
                (api().error)(
                    invocation,
                    c"org.freedesktop.DBus.Error.NotSupported".as_ptr(),
                    c"Unsupported music operation".as_ptr(),
                )
            };
            return;
        }
    };
    data.commands.push(command);
    unsafe { (api().reply)(invocation, ptr::null_mut()) };
}
fn bus_name(connection: Handle, acquire: bool) -> bool {
    let parameters = if acquire {
        tuple(&[string(NAME.to_str().unwrap()), unsafe {
            (api().new_uint)(4)
        }])
    } else {
        tuple(&[string(NAME.to_str().unwrap())])
    };
    unsafe {
        let reply = (api().call)(
            connection,
            c"org.freedesktop.DBus".as_ptr(),
            c"/org/freedesktop/DBus".as_ptr(),
            c"org.freedesktop.DBus".as_ptr(),
            if acquire {
                c"RequestName"
            } else {
                c"ReleaseName"
            }
            .as_ptr(),
            parameters,
            ptr::null_mut(),
            1,
            1000,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        if reply.is_null() {
            return false;
        }
        let result = (api().child)(reply, 0);
        let success = (api().get_uint)(result) == 1;
        (api().unref)(result);
        (api().unref)(reply);
        success
    }
}
pub(super) struct Server {
    session: SessionConnection,
    data: Box<Data>,
    node: Handle,
    registrations: Vec<u32>,
    owned: bool,
}
impl Server {
    pub fn connect(state: &Snapshot) -> Option<Self> {
        let session = SessionConnection::connect()?;
        let node = unsafe { (api().node)(XML.as_ptr(), ptr::null_mut()) };
        if node.is_null() {
            return None;
        }
        let mut server = Self {
            session,
            data: Box::new(Data {
                state: state.clone(),
                commands: Vec::new(),
            }),
            node,
            registrations: Vec::new(),
            owned: false,
        };
        static VTABLE: VTable = VTable {
            method: Some(method),
            get: Some(get),
            set: Some(set),
            padding: [ptr::null_mut(); 8],
        };
        // SAFETY: immutable vtable; used only by the worker. Data remains
        // boxed and registrations are removed before it or the node is freed.
        for interface in [ROOT, PLAYER] {
            let id = unsafe {
                (api().register)(
                    server.session.raw(),
                    PATH.as_ptr(),
                    (api().interface)(node, interface.as_ptr()),
                    &VTABLE,
                    (&mut *server.data as *mut Data).cast(),
                    None,
                    ptr::null_mut(),
                )
            };
            if id == 0 {
                return None;
            }
            server.registrations.push(id);
        }
        server.owned = bus_name(server.session.raw(), true);
        if !server.owned {
            return None;
        }
        eprintln!("Music MPRIS service ready");
        Some(server)
    }
    pub fn closed(&self) -> bool {
        self.session.closed()
    }
    pub fn commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.data.commands)
    }
    fn emit(&self, interface: &CStr, signal: &CStr, values: &[Handle]) {
        unsafe {
            (api().emit)(
                self.session.raw(),
                ptr::null(),
                PATH.as_ptr(),
                interface.as_ptr(),
                signal.as_ptr(),
                tuple(values),
                ptr::null_mut(),
            )
        };
    }
    pub(super) fn notify_track(&self, track: &Track, artwork: Option<&Path>) {
        let artist = if track.artist.is_empty() {
            "Shell Lab Music"
        } else {
            &track.artist
        };
        let title = if track.title.is_empty() {
            "Unknown track"
        } else {
            &track.title
        };
        let artwork = artwork.map(file_uri);
        if let Err(error) = crate::notifications::send_music_notice(
            &self.session,
            artist,
            title,
            artwork.as_deref(),
        ) {
            eprintln!("Music notification delivery: {error}");
        }
    }
    pub fn update(&mut self, state: &Snapshot, seeked: bool) {
        self.data.state = state.clone();
        let names = [
            "PlaybackStatus",
            "Metadata",
            "Shuffle",
            "LoopStatus",
            "Volume",
            "CanPlay",
            "CanPause",
            "CanGoNext",
            "CanGoPrevious",
            "CanSeek",
        ];
        let changed: Vec<_> = names
            .iter()
            .map(|name| (*name, property(state, PLAYER, &text(name))))
            .collect();
        self.emit(
            c"org.freedesktop.DBus.Properties",
            c"PropertiesChanged",
            &[
                string(PLAYER.to_str().unwrap()),
                dictionary(&changed),
                strings(&[]),
            ],
        );
        if seeked {
            self.emit(
                PLAYER,
                c"Seeked",
                &[integer(state.position_at(Instant::now()))],
            );
        }
    }
}
// SAFETY: VTable holds immutable function pointers and null padding only.
unsafe impl Sync for VTable {}
impl Drop for Server {
    fn drop(&mut self) {
        if self.owned && !self.session.closed() {
            bus_name(self.session.raw(), false);
        }
        unsafe {
            for id in self.registrations.drain(..) {
                (api().unregister)(self.session.raw(), id);
            }
            (api().node_unref)(self.node);
        }
    }
}

struct Completion {
    events: mpsc::Sender<Event>,
    kind: ChildKind,
    serial: u64,
}
unsafe extern "C" fn completed(source: Handle, result: Handle, data: Handle) {
    // SAFETY: one async completion owns this box; GIO retains source until
    // completion. The command runs on the same GMainContext as the server.
    let completion = unsafe { Box::from_raw(data.cast::<Completion>()) };
    let success = unsafe {
        (api().wait_finish)(source, result, ptr::null_mut()) != 0 && (api().successful)(source) != 0
    };
    let _ = completion
        .events
        .send(Event::Finished(completion.kind, completion.serial, success));
}
// Linux sends SIGKILL to each helper if its spawning thread exits, including
// abrupt termination of the entire player. This runs after fork, before exec:
// use only the inherited parent PID and async-signal-safe system calls.
unsafe extern "C" fn stop_on_parent_death(data: Handle) {
    let parent = unsafe { *data.cast::<libc::pid_t>() };
    if unsafe {
        libc::prctl(
            libc::PR_SET_PDEATHSIG,
            libc::SIGKILL as libc::c_ulong,
            0 as libc::c_ulong,
            0 as libc::c_ulong,
            0 as libc::c_ulong,
        ) != 0
            || libc::getppid() != parent
    } {
        // The parent might already have died between fork and prctl.
        unsafe { libc::_exit(127) };
    }
}

pub(super) struct Child(Handle);
impl Child {
    pub fn pid(&self) -> Option<u32> {
        let identifier = unsafe { (api().identifier)(self.0) };
        if identifier.is_null() {
            return None;
        }
        unsafe { CStr::from_ptr(identifier) }
            .to_str()
            .ok()?
            .parse()
            .ok()
    }
    pub fn spawn(
        args: Vec<OsString>,
        kind: ChildKind,
        serial: u64,
        events: mpsc::Sender<Event>,
        quiet: bool,
    ) -> io::Result<Self> {
        let args = args
            .iter()
            .map(|arg| CString::new(arg.as_bytes()).map_err(io::Error::other))
            .collect::<io::Result<Vec<_>>>()?;
        let pointers: Vec<_> = args
            .iter()
            .map(|arg| arg.as_ptr())
            .chain(std::iter::once(ptr::null()))
            .collect();
        // STDOUT_SILENCE; artwork without an embedded image is ordinary.
        let flags = (1 << 3) | if quiet { 1 << 5 } else { 0 };
        let mut parent = unsafe { libc::getpid() };
        // SAFETY: spawnv is synchronous. The callback reads the inherited
        // stack value before exec and the launcher is released before return.
        let child = unsafe {
            let launcher = (api().launcher_new)(flags);
            if launcher.is_null() {
                return Err(io::Error::other("Could not create audio helper launcher"));
            }
            (api().launcher_child_setup)(
                launcher,
                Some(stop_on_parent_death),
                (&mut parent as *mut libc::pid_t).cast(),
                None,
            );
            let child = (api().launcher_spawn)(launcher, pointers.as_ptr(), ptr::null_mut());
            (api().object_unref)(launcher);
            child
        };
        if child.is_null() {
            return Err(io::Error::other("Could not spawn audio helper"));
        }
        let completion = Box::new(Completion {
            events,
            kind,
            serial,
        });
        unsafe {
            (api().wait_async)(
                child,
                ptr::null_mut(),
                Some(completed),
                Box::into_raw(completion).cast(),
            );
        }
        Ok(Self(child))
    }
}
impl Drop for Child {
    fn drop(&mut self) {
        // force_exit is safe after process exit. Wait reaps the child before a
        // replacement audio stream is opened, and async completion is stale.
        unsafe {
            (api().force_exit)(self.0);
            (api().wait)(self.0, ptr::null_mut(), ptr::null_mut());
            (api().object_unref)(self.0);
        }
    }
}
unsafe extern "C" fn timeout(_: Handle) -> c_int {
    0
}
pub(super) fn wait(context: &Context, deadline: Option<Instant>) {
    let Some(deadline) = deadline else {
        context.iterate();
        return;
    };
    let milliseconds = deadline
        .saturating_duration_since(Instant::now())
        .as_millis()
        .min(u32::MAX as u128) as u32;
    unsafe {
        let source = (api().timeout)(milliseconds.max(1));
        (api().source_callback)(source, Some(timeout), ptr::null_mut(), None);
        (api().source_attach)(source, context.raw());
        context.iterate();
        (api().source_destroy)(source);
        (api().source_unref)(source);
    }
}
pub(super) fn drain(context: &Context) {
    unsafe { while (api().iterate)(context.raw(), 0) != 0 {} }
}

#[test]
fn helper_exits_with_killed_parent() {
    use std::{
        io::{BufRead, BufReader},
        os::fd::{AsRawFd, FromRawFd, OwnedFd},
        process::{Command, Stdio},
    };

    const CHILD_TEST: &str = "SHELL_LAB_TEST_PARENT_DEATH";
    if std::env::var_os(CHILD_TEST).is_some() {
        let context = Context::new().unwrap();
        let _guard = context.enter();
        let (events, _incoming) = mpsc::channel();
        let helper = Child::spawn(
            vec!["sleep".into(), "10".into()],
            ChildKind::Audio,
            1,
            events,
            false,
        )
        .unwrap();
        println!("helper-pid={}", helper.pid().unwrap());
        // The outer test kills this process before the helper can finish.
        std::thread::sleep(Duration::from_secs(10));
        return;
    }

    for signal in [libc::SIGTERM, libc::SIGKILL] {
        let mut parent = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "music::playback::gio::helper_exits_with_killed_parent",
                "--nocapture",
            ])
            .env(CHILD_TEST, "1")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = BufReader::new(parent.stdout.take().unwrap());
        let pid = stdout
            .lines()
            .find_map(|line| {
                let line = line.ok()?;
                // Serial libtest output prefixes the child's line with the test name.
                line.split_once("helper-pid=")?.1.trim().parse::<u32>().ok()
            })
            .expect("helper PID from subprocess");
        // A pidfd keeps the exact helper identity even if its PID is reused.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        assert!(fd >= 0, "open helper pidfd: {}", io::Error::last_os_error());
        let helper = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        assert_eq!(unsafe { libc::kill(parent.id() as libc::pid_t, signal) }, 0);
        assert!(!parent.wait().unwrap().success());
        let mut poll = libc::pollfd {
            fd: helper.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let result = unsafe { libc::poll(&mut poll, 1, 2000) };
        if result != 1 {
            // Clean up only the helper belonging to this fixture.
            unsafe {
                libc::syscall(
                    libc::SYS_pidfd_send_signal,
                    helper.as_raw_fd(),
                    libc::SIGKILL,
                    ptr::null::<libc::siginfo_t>(),
                    0,
                );
            }
        }
        assert_eq!(result, 1, "helper survived parent signal {signal}");
        assert_ne!(poll.revents & libc::POLLIN, 0);
        println!("Helper {pid} exited after parent signal {signal}");
    }
}
