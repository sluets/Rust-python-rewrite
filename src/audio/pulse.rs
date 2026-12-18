//! Native libpulse ABI boundary. All context calls and callbacks run on the
//! worker thread; the GUI only calls the thread-safe mainloop wake function.
use super::*;
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    ptr,
    sync::OnceLock,
    time::{Duration, Instant},
};

type Handle = *mut c_void;
type Success = unsafe extern "C" fn(Handle, c_int, Handle);
type StateCallback = unsafe extern "C" fn(Handle, Handle);
type Subscribe = unsafe extern "C" fn(Handle, c_int, u32, Handle);
type SinkCallback = unsafe extern "C" fn(Handle, *const SinkInfo, c_int, Handle);
type StreamCallback = unsafe extern "C" fn(Handle, *const SinkInputInfo, c_int, Handle);
type ServerCallback = unsafe extern "C" fn(Handle, *const ServerInfo, Handle);
const CHANNELS: usize = 32;
const NORMAL_VOLUME: u32 = 0x10000;
const READY: c_int = 4;
const FAILED: c_int = 5;
const TERMINATED: c_int = 6;
const SINK_AND_SERVER: c_int = 0x0001 | 0x0080;

// These C-layout prefixes exactly match the installed pulse headers through
// the last field read. libpulse owns the full structures for each callback.
#[repr(C)]
struct SampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}
#[repr(C)]
struct ChannelMap {
    channels: u8,
    map: [c_int; CHANNELS],
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Volume {
    channels: u8,
    values: [u32; CHANNELS],
}
#[repr(C)]
struct SinkInfo {
    name: *const c_char,
    index: u32,
    description: *const c_char,
    spec: SampleSpec,
    map: ChannelMap,
    owner_module: u32,
    volume: Volume,
    mute: c_int,
}
// pa_sink_input_info prefix through volume_writable, matching the
// installed libpulse introspection header. The callback borrows all fields.
#[repr(C)]
struct SinkInputInfo {
    index: u32,
    name: *const c_char,
    owner_module: u32,
    client: u32,
    sink: u32,
    spec: SampleSpec,
    map: ChannelMap,
    volume: Volume,
    buffer_usec: u64,
    sink_usec: u64,
    resample_method: *const c_char,
    driver: *const c_char,
    mute: c_int,
    proplist: Handle,
    corked: c_int,
    has_volume: c_int,
    volume_writable: c_int,
}
#[repr(C)]
struct ServerInfo {
    user_name: *const c_char,
    host_name: *const c_char,
    version: *const c_char,
    server_name: *const c_char,
    spec: SampleSpec,
    default_sink_name: *const c_char,
}
macro_rules! api {
    ($($field:ident: $symbol:literal => $ty:ty),+ $(,)?) => {
        struct Api { _library: Library, $($field: $ty,)+ }
        impl Api {
            fn load() -> Result<Self, libloading::Error> {
                // SAFETY: each signature matches the libpulse C ABI; the
                // process-wide API retains the library with its function pointers.
                unsafe {
                    let library = Library::new("libpulse.so.0")?;
                    Ok(Self { $($field: *library.get(concat!($symbol, "\0").as_bytes())?,)+ _library: library })
                }
            }
        }
    };
}
api! {
    loop_new: "pa_mainloop_new" => unsafe extern "C" fn() -> Handle,
    loop_free: "pa_mainloop_free" => unsafe extern "C" fn(Handle),
    loop_api: "pa_mainloop_get_api" => unsafe extern "C" fn(Handle) -> Handle,
    loop_iterate: "pa_mainloop_iterate" => unsafe extern "C" fn(Handle, c_int, *mut c_int) -> c_int,
    loop_wake: "pa_mainloop_wakeup" => unsafe extern "C" fn(Handle),
    context_new: "pa_context_new" => unsafe extern "C" fn(Handle, *const c_char) -> Handle,
    connect: "pa_context_connect" => unsafe extern "C" fn(Handle, *const c_char, c_int, Handle) -> c_int,
    disconnect: "pa_context_disconnect" => unsafe extern "C" fn(Handle),
    unref: "pa_context_unref" => unsafe extern "C" fn(Handle),
    state: "pa_context_get_state" => unsafe extern "C" fn(Handle) -> c_int,
    state_callback: "pa_context_set_state_callback" => unsafe extern "C" fn(Handle, Option<StateCallback>, Handle),
    subscribe_callback: "pa_context_set_subscribe_callback" => unsafe extern "C" fn(Handle, Option<Subscribe>, Handle),
    subscribe: "pa_context_subscribe" => unsafe extern "C" fn(Handle, c_int, Option<Success>, Handle) -> Handle,
    stream_info: "pa_context_get_sink_input_info_list" => unsafe extern "C" fn(Handle, StreamCallback, Handle) -> Handle,
    set_stream_volume: "pa_context_set_sink_input_volume" => unsafe extern "C" fn(Handle, u32, *const Volume, Option<Success>, Handle) -> Handle,
    property: "pa_proplist_gets" => unsafe extern "C" fn(Handle, *const c_char) -> *const c_char,
    server_info: "pa_context_get_server_info" => unsafe extern "C" fn(Handle, ServerCallback, Handle) -> Handle,
    sink_info: "pa_context_get_sink_info_list" => unsafe extern "C" fn(Handle, SinkCallback, Handle) -> Handle,
    set_volume: "pa_context_set_sink_volume_by_index" => unsafe extern "C" fn(Handle, u32, *const Volume, Option<Success>, Handle) -> Handle,
    set_mute: "pa_context_set_sink_mute_by_index" => unsafe extern "C" fn(Handle, u32, c_int, Option<Success>, Handle) -> Handle,
    set_default: "pa_context_set_default_sink" => unsafe extern "C" fn(Handle, *const c_char, Option<Success>, Handle) -> Handle,
    scale_volume: "pa_cvolume_scale" => unsafe extern "C" fn(*mut Volume, u32) -> *mut Volume,
    operation_unref: "pa_operation_unref" => unsafe extern "C" fn(Handle),
}
fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| Api::load().ok()).as_ref()
}
fn lib() -> &'static Api {
    api().expect("libpulse has been loaded")
}
fn text(value: *const c_char) -> String {
    if value.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned()
    }
}
fn release_operation(operation: Handle) -> bool {
    if operation.is_null() {
        return false;
    }
    // The operation has its own execution reference until completion.
    unsafe {
        (lib().operation_unref)(operation);
    }
    true
}
pub(super) struct Mainloop(Handle);
// SAFETY: the worker exclusively iterates and manages the loop. The GUI uses
// only pa_mainloop_wakeup, documented for threaded systems, and shared ownership.
unsafe impl Send for Mainloop {}
unsafe impl Sync for Mainloop {}
impl Mainloop {
    pub(super) fn new() -> io::Result<Self> {
        let api = api().ok_or_else(|| io::Error::other("libpulse unavailable"))?;
        let handle = unsafe { (api.loop_new)() };
        if handle.is_null() {
            Err(io::Error::other("Could not create PulseAudio mainloop"))
        } else {
            Ok(Self(handle))
        }
    }
    pub(super) fn wake(&self) {
        unsafe {
            (lib().loop_wake)(self.0);
        }
    }
}
impl Drop for Mainloop {
    fn drop(&mut self) {
        unsafe {
            (lib().loop_free)(self.0);
        }
    }
}

#[derive(Default)]
struct State {
    subscribed: bool,
    subscribe_started: bool,
    dirty: bool,
    sink_done: bool,
    server_done: bool,
    refreshing: bool,
    ok: bool,
    default_name: String,
    building: Vec<Output>,
    cached: Snapshot,
    failed: bool,
}
unsafe extern "C" fn state_callback(_: Handle, _: Handle) {}
unsafe extern "C" fn subscribed(_: Handle, success: c_int, data: Handle) {
    let state = unsafe { &mut *data.cast::<State>() };
    state.subscribed = success != 0;
    state.failed = !state.subscribed;
    state.dirty = state.subscribed;
}
unsafe extern "C" fn changed(_: Handle, _: c_int, _: u32, data: Handle) {
    let state = unsafe { &mut *data.cast::<State>() };
    state.dirty = true;
}
unsafe extern "C" fn server_info(_: Handle, info: *const ServerInfo, data: Handle) {
    let state = unsafe { &mut *data.cast::<State>() };
    state.server_done = true;
    if let Some(info) = unsafe { info.as_ref() } {
        state.default_name = text(info.default_sink_name);
    } else {
        state.ok = false;
    }
}
unsafe extern "C" fn sink_info(_: Handle, info: *const SinkInfo, eol: c_int, data: Handle) {
    let state = unsafe { &mut *data.cast::<State>() };
    if eol != 0 {
        state.sink_done = true;
        state.ok &= eol > 0;
        return;
    }
    let Some(info) = (unsafe { info.as_ref() }) else {
        return;
    };
    let channels = usize::from(info.volume.channels).min(CHANNELS);
    if channels == 0 {
        return;
    }
    let values = info.volume.values[..channels].to_vec();
    let peak = values.iter().copied().max().unwrap_or(0);
    state.building.push(Output {
        index: info.index,
        name: text(info.name),
        description: text(info.description),
        volume: ((u64::from(peak) * 100 + u64::from(NORMAL_VOLUME) / 2) / u64::from(NORMAL_VOLUME))
            as u32,
        muted: info.mute != 0,
        channels: values,
    });
}
unsafe extern "C" fn action_done(_: Handle, success: c_int, data: Handle) {
    let state = unsafe { &mut *data.cast::<State>() };
    if success == 0 {
        eprintln!("Audio server rejected control request");
    }
    state.dirty = true;
}
impl State {
    fn begin_refresh(&mut self, context: Handle) {
        self.dirty = false;
        self.refreshing = true;
        self.ok = true;
        self.sink_done = false;
        self.server_done = false;
        self.building.clear();
        self.default_name.clear();
        let data = (self as *mut Self).cast();
        if !release_operation(unsafe { (lib().sink_info)(context, sink_info, data) }) {
            self.ok = false;
            self.sink_done = true;
        }
        if !release_operation(unsafe { (lib().server_info)(context, server_info, data) }) {
            self.ok = false;
            self.server_done = true;
        }
    }
    fn complete(&mut self) -> Option<Snapshot> {
        if !self.refreshing || !self.sink_done || !self.server_done {
            return None;
        }
        self.refreshing = false;
        if !self.ok {
            return None;
        }
        self.building.sort_by(|a, b| {
            a.description
                .cmp(&b.description)
                .then(a.index.cmp(&b.index))
        });
        let default = self
            .building
            .iter()
            .find(|output| output.name == self.default_name)
            .map(|output| output.index);
        let snapshot = Snapshot {
            connected: true,
            outputs: std::mem::take(&mut self.building),
            default,
        };
        if self.cached == snapshot {
            return None;
        }
        self.cached = snapshot.clone();
        Some(snapshot)
    }
    fn control(&mut self, context: Handle, intent: Intent) {
        let data = (self as *mut Self).cast();
        let operation = match intent {
            Intent::Volume(id, percent) if self.cached.default == Some(id) => {
                let Some(output) = self.cached.selected() else {
                    return;
                };
                let mut volume = Volume {
                    channels: output.channels.len() as u8,
                    values: [0; CHANNELS],
                };
                volume.values[..output.channels.len()].copy_from_slice(&output.channels);
                // Scale the channels together, preserving an existing balance.
                let target = u32::from(percent.min(100)) * NORMAL_VOLUME / 100;
                unsafe {
                    (lib().scale_volume)(&mut volume, target);
                    (lib().set_volume)(context, id, &volume, Some(action_done), data)
                }
            }
            Intent::Mute(id, mute) if self.cached.default == Some(id) => unsafe {
                (lib().set_mute)(context, id, i32::from(mute), Some(action_done), data)
            },
            Intent::Select(id) => {
                let Some(output) = self.cached.outputs.iter().find(|output| output.index == id)
                else {
                    return;
                };
                let Ok(name) = CString::new(output.name.as_str()) else {
                    return;
                };
                unsafe { (lib().set_default)(context, name.as_ptr(), Some(action_done), data) }
            }
            _ => return,
        };
        if !release_operation(operation) {
            eprintln!("Could not request audio control");
        }
    }
}

pub(super) fn serve(
    mainloop: Arc<Mainloop>,
    shared: &Shared,
    mut wake: UnixStream,
    intents: mpsc::Receiver<Intent>,
) {
    while !shared.stopped.load(Ordering::Acquire) {
        let mut state = State::default();
        let data = (&mut state as *mut State).cast();
        let context = unsafe {
            (lib().context_new)((lib().loop_api)(mainloop.0), c"Shell Lab volume".as_ptr())
        };
        if context.is_null() {
            break;
        }
        unsafe {
            (lib().state_callback)(context, Some(state_callback), data);
            (lib().subscribe_callback)(context, Some(changed), data);
        }
        // NOAUTOSPAWN: do not start or replace the user's sound server.
        if unsafe { (lib().connect)(context, ptr::null(), 1, ptr::null_mut()) } >= 0 {
            while !shared.stopped.load(Ordering::Acquire) && !state.failed {
                let connection = unsafe { (lib().state)(context) };
                if matches!(connection, FAILED | TERMINATED) {
                    break;
                }
                if connection == READY && !state.subscribe_started {
                    state.subscribe_started = true;
                    // Discovery starts only after the server acknowledges subscription.
                    if !release_operation(unsafe {
                        (lib().subscribe)(context, SINK_AND_SERVER, Some(subscribed), data)
                    }) {
                        break;
                    }
                }
                if let Some(snapshot) = state.complete() {
                    publish(shared, &mut wake, snapshot);
                }
                if state.subscribed && state.dirty && !state.refreshing {
                    state.begin_refresh(context);
                }
                for intent in intents.try_iter() {
                    if state.subscribed {
                        state.control(context, intent);
                    }
                }
                if unsafe { (lib().loop_iterate)(mainloop.0, 1, ptr::null_mut()) } < 0 {
                    break;
                }
            }
        }
        // No callbacks may outlive the stack-owned State.
        unsafe {
            (lib().state_callback)(context, None, ptr::null_mut());
            (lib().subscribe_callback)(context, None, ptr::null_mut());
            (lib().disconnect)(context);
            (lib().unref)(context);
        }
        if shared.stopped.load(Ordering::Acquire) {
            break;
        }
        publish(shared, &mut wake, Snapshot::default());
        // Retry a failed connection, never poll a healthy audio server.
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[derive(Default)]
struct StreamState {
    target: Option<StreamTarget>,
    subscribed: bool,
    subscribe_started: bool,
    refreshing: bool,
    done: bool,
    dirty: bool,
    apply: bool,
    setting: bool,
    report_actual: bool,
    found: Option<(u32, Volume)>,
    last: Option<(u32, u16)>,
    startup_until: Option<Instant>,
    failed: bool,
}
unsafe extern "C" fn stream_subscribed(_: Handle, success: c_int, data: Handle) {
    let state = unsafe { &mut *data.cast::<StreamState>() };
    state.subscribed = success != 0;
    state.failed = !state.subscribed;
    state.dirty = true;
}
unsafe extern "C" fn stream_changed(_: Handle, _: c_int, index: u32, data: Handle) {
    let state = unsafe { &mut *data.cast::<StreamState>() };
    if state.target.is_some() && state.last.is_none_or(|(own, _)| own == index) {
        state.dirty = true;
    }
}
unsafe extern "C" fn stream_info(_: Handle, info: *const SinkInputInfo, eol: c_int, data: Handle) {
    let state = unsafe { &mut *data.cast::<StreamState>() };
    if eol != 0 {
        state.done = true;
        if eol < 0 {
            state.found = None;
        }
        return;
    }
    let Some(info) = (unsafe { info.as_ref() }) else {
        return;
    };
    let Some(target) = state.target else {
        return;
    };
    if info.proplist.is_null()
        || info.has_volume == 0
        || info.volume_writable == 0
        || !(1..=CHANNELS).contains(&usize::from(info.volume.channels))
    {
        return;
    }
    let pid = text(unsafe { (lib().property)(info.proplist, c"application.process.id".as_ptr()) });
    let name = text(unsafe { (lib().property)(info.proplist, c"application.name".as_ptr()) });
    if pid.parse::<u32>().ok() == Some(target.pid) && name == "Shell Lab Music" {
        state.found = Some((info.index, info.volume));
    }
}
unsafe extern "C" fn stream_action_done(_: Handle, success: c_int, data: Handle) {
    let state = unsafe { &mut *data.cast::<StreamState>() };
    state.setting = false;
    if success == 0 {
        eprintln!("Music stream volume control was rejected");
        state.report_actual = true;
    }
    state.dirty = true;
}
impl StreamState {
    fn update_target(&mut self, target: Option<StreamTarget>) {
        if self.target == target {
            return;
        }
        let same_stream = self
            .target
            .zip(target)
            .is_some_and(|(old, new)| old.pid == new.pid && old.generation == new.generation);
        self.target = target;
        if !same_stream {
            self.last = None;
            self.startup_until = None;
        }
        self.found = None;
        self.apply = target.is_some();
        self.dirty = target.is_some();
    }
    fn refresh(&mut self, context: Handle) {
        self.dirty = false;
        self.refreshing = true;
        self.done = false;
        self.found = None;
        if !release_operation(unsafe {
            (lib().stream_info)(context, stream_info, (self as *mut Self).cast())
        }) {
            self.done = true;
        }
    }
    fn complete(&mut self, context: Handle, report: &impl Fn(StreamTarget, u16)) {
        if !self.refreshing || !self.done {
            return;
        }
        self.refreshing = false;
        // If the requested FFmpeg stream changed during discovery, discard
        // the result and let the next refresh resolve the current identity.
        if self.dirty {
            return;
        }
        let (Some(target), Some((index, mut volume))) = (self.target, self.found.take()) else {
            self.last = None;
            self.startup_until = None;
            return;
        };
        let peak = volume.values[..usize::from(volume.channels)]
            .iter()
            .copied()
            .max()
            .unwrap_or(0);
        let percent = ((u64::from(peak) * 100 + u64::from(NORMAL_VOLUME) / 2)
            / u64::from(NORMAL_VOLUME))
        .min(200) as u16;
        let new_stream = self.last.is_none_or(|(old, _)| old != index);
        // PipeWire may publish the stream before its session manager has
        // restored the mixer state. Keep applying the chosen volume during
        // that short initialization window. Subsequent mixer events are
        // external edits and update the player. No timer or polling is needed.
        let now = Instant::now();
        if new_stream {
            self.startup_until = Some(now + Duration::from_millis(300));
        }
        let initializing = self.startup_until.is_some_and(|until| now < until);
        if !initializing || self.report_actual {
            self.startup_until = None;
        }
        if (self.apply || new_stream || (initializing && !self.report_actual))
            && percent != target.percent
        {
            let value = u32::from(target.percent.min(200)) * NORMAL_VOLUME / 100;
            unsafe {
                (lib().scale_volume)(&mut volume, value);
            }
            self.apply = false;
            self.last = Some((index, percent));
            if release_operation(unsafe {
                (lib().set_stream_volume)(
                    context,
                    index,
                    &volume,
                    Some(stream_action_done),
                    (self as *mut Self).cast(),
                )
            }) {
                self.setting = true;
                return;
            }
            self.report_actual = true;
            eprintln!("Could not set music stream volume");
        }
        self.apply = false;
        if self.last != Some((index, percent)) || new_stream || self.report_actual {
            self.report_actual = false;
            self.last = Some((index, percent));
            report(target, percent);
        }
    }
}

pub(super) fn serve_stream(
    mainloop: Arc<Mainloop>,
    shared: &StreamShared,
    report: impl Fn(StreamTarget, u16),
) {
    while !shared.stopped.load(Ordering::Acquire) {
        let mut state = StreamState::default();
        let data = (&mut state as *mut StreamState).cast();
        let context = unsafe {
            (lib().context_new)(
                (lib().loop_api)(mainloop.0),
                c"Shell Lab music volume".as_ptr(),
            )
        };
        if context.is_null() {
            break;
        }
        unsafe {
            (lib().state_callback)(context, Some(state_callback), data);
            (lib().subscribe_callback)(context, Some(stream_changed), data);
        }
        // Subscribe to sink-input events before discovery. The server is never
        // polled while healthy; only target changes or events mark state dirty.
        if unsafe { (lib().connect)(context, ptr::null(), 1, ptr::null_mut()) } >= 0 {
            while !shared.stopped.load(Ordering::Acquire) && !state.failed {
                let connection = unsafe { (lib().state)(context) };
                if matches!(connection, FAILED | TERMINATED) {
                    break;
                }
                if connection == READY && !state.subscribe_started {
                    state.subscribe_started = true;
                    if !release_operation(unsafe {
                        (lib().subscribe)(context, 0x0004, Some(stream_subscribed), data)
                    }) {
                        break;
                    }
                }
                state.update_target(*crate::events::lock_exchange(&shared.target));
                state.complete(context, &report);
                if state.subscribed
                    && state.dirty
                    && !state.refreshing
                    && !state.setting
                    && state.target.is_some()
                {
                    state.refresh(context);
                }
                if unsafe { (lib().loop_iterate)(mainloop.0, 1, ptr::null_mut()) } < 0 {
                    break;
                }
            }
        }
        unsafe {
            (lib().state_callback)(context, None, ptr::null_mut());
            (lib().subscribe_callback)(context, None, ptr::null_mut());
            (lib().disconnect)(context);
            (lib().unref)(context);
        }
        if !shared.stopped.load(Ordering::Acquire) {
            std::thread::park_timeout(Duration::from_secs(1));
        }
    }
}
