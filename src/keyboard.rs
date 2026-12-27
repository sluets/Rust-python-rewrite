//! Linux Wayland XKB boundary. All native objects stay on the event thread.
//! State retains the keymap, which retains its context. Drop releases the final ref.
use crate::input::Key;
use std::{
    ffi::{c_char, c_int, c_void},
    fs::File,
    os::fd::OwnedFd,
    os::unix::fs::FileExt,
    ptr::NonNull,
    time::{Duration, Instant},
};

type Handle = *mut c_void;
#[link(name = "libxkbcommon.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn xkb_context_new(flags: c_int) -> Handle;
    fn xkb_context_unref(ctx: Handle);
    fn xkb_keymap_new_from_string(
        ctx: Handle,
        text: *const c_char,
        format: c_int,
        flags: c_int,
    ) -> Handle;
    fn xkb_keymap_unref(map: Handle);
    fn xkb_keymap_key_repeats(map: Handle, key: u32) -> c_int;
    fn xkb_state_new(map: Handle) -> Handle;
    fn xkb_state_unref(state: Handle);
    fn xkb_state_get_keymap(state: Handle) -> Handle;
    fn xkb_state_update_mask(
        state: Handle,
        pressed: u32,
        latched: u32,
        locked: u32,
        base: u32,
        latch: u32,
        group: u32,
    ) -> u32;
    fn xkb_state_key_get_one_sym(state: Handle, key: u32) -> u32;
    fn xkb_state_key_get_utf32(state: Handle, key: u32) -> u32;
    fn xkb_state_mod_name_is_active(state: Handle, name: *const c_char, component: c_int) -> c_int;
}
struct State(NonNull<c_void>);
impl Drop for State {
    fn drop(&mut self) {
        // SAFETY: this unique owner holds the successful xkb_state_new reference.
        unsafe { xkb_state_unref(self.0.as_ptr()) }
    }
}
impl State {
    fn modifier_active(&self, name: &std::ffi::CStr) -> bool {
        // SAFETY: this state is live and the modifier name is NUL-terminated.
        unsafe { xkb_state_mod_name_is_active(self.0.as_ptr(), name.as_ptr(), 8) > 0 }
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let text = std::ffi::CStr::from_bytes_with_nul(bytes).ok()?;
        // SAFETY: valid terminated buffer remains live for parsing XKB text v1.
        // Check each allocation before use and release temporary references.
        unsafe {
            let ctx = NonNull::new(xkb_context_new(0))?;
            let map = xkb_keymap_new_from_string(ctx.as_ptr(), text.as_ptr(), 1, 0);
            xkb_context_unref(ctx.as_ptr());
            let map = NonNull::new(map)?;
            let state = xkb_state_new(map.as_ptr());
            xkb_keymap_unref(map.as_ptr());
            NonNull::new(state).map(Self)
        }
    }
    fn translate(&self, code: u32) -> Option<(Key, bool)> {
        use Key::*;
        let code = code.checked_add(8)?;
        let state = self.0.as_ptr();
        // SAFETY: borrowed keymap remains valid while state is live. Names are static C strings.
        unsafe {
            let sym = xkb_state_key_get_one_sym(state, code);
            let active = |name: &std::ffi::CStr| self.modifier_active(name);
            if active(c"Mod1") || active(c"Mod4") {
                return None;
            }
            if active(c"Control") {
                return match sym {
                    65 | 97 => Some((SelectAll, false)),
                    67 | 99 => Some((Copy, false)),
                    86 | 118 => Some((Paste, false)),
                    85 | 117 => Some((Clear, false)),
                    68 | 100 => Some((FavoriteApp, false)),
                    72 | 104 if active(c"Shift") => Some((ToggleHiddenApps, false)),
                    72 | 104 => Some((HideApp, false)),
                    0xff0d | 0xff8d | 0xfe34 => Some((ControlEnter, false)),
                    _ => None,
                };
            }
            let key = match sym {
                0xff09 | 0xfe20 => Tab(sym == 0xfe20 || active(c"Shift")),
                0xff1b => Escape,
                0xff0d | 0xff8d | 0xfe34 => Enter,
                0xff08 => Backspace,
                0xffff | 0xff9f => Delete,
                0xff51 | 0xff96 => Left,
                0xff53 | 0xff98 => Right,
                0xff52 | 0xff97 => Up,
                0xff54 | 0xff99 => Down,
                0xff50 | 0xff95 => Home,
                0xff57 | 0xff9c => End,
                0xff55 | 0xff9a => PageUp,
                0xff56 | 0xff9b => PageDown,
                _ => Text(
                    char::from_u32(xkb_state_key_get_utf32(state, code))
                        .filter(|c| !c.is_control())?,
                ),
            };
            let repeat = !matches!(key, Escape | Enter | Tab(_))
                && xkb_keymap_key_repeats(xkb_state_get_keymap(state), code) > 0;
            Some((key, repeat))
        }
    }
}

#[derive(Default)]
pub struct Keyboard {
    state: Option<State>,
    rate: u32,
    delay: u32,
    repeat: Option<(u32, Instant)>,
}
impl Keyboard {
    pub fn window_click_modifiers(&self) -> (bool, bool) {
        self.state.as_ref().map_or((false, false), |state| {
            (
                state.modifier_active(c"Control"),
                state.modifier_active(c"Shift"),
            )
        })
    }

    pub fn keymap(&mut self, fd: OwnedFd, size: u32) {
        self.cancel();
        self.state = None;
        if !(1..=16 * 1024 * 1024).contains(&size) {
            return;
        }
        let mut bytes = vec![0; size as usize];
        if File::from(fd).read_exact_at(&mut bytes, 0).is_ok() {
            self.state = State::parse(&bytes)
        }
        if self.state.is_none() {
            eprintln!("Unable to read compositor XKB keymap")
        }
    }
    pub fn modifiers(&self, pressed: u32, latched: u32, locked: u32, group: u32) {
        if let Some(state) = &self.state {
            // SAFETY: event dispatch is single-threaded and owns the live state.
            unsafe {
                xkb_state_update_mask(state.0.as_ptr(), pressed, latched, locked, 0, 0, group);
            }
        }
    }
    pub fn settings(&mut self, rate: i32, delay: i32) {
        self.cancel();
        self.rate = rate.clamp(0, 200) as u32;
        self.delay = delay.clamp(0, 60000) as u32;
    }
    pub fn cancel(&mut self) {
        self.repeat = None;
    }
    pub fn deadline(&self) -> Option<Instant> {
        self.repeat.map(|(_, time)| time)
    }
    pub fn release(&mut self, code: u32) {
        if self.repeat.is_some_and(|(held, _)| held == code) {
            self.cancel()
        }
    }
    pub fn press(&mut self, code: u32) -> Option<Key> {
        let (key, repeats) = self.state.as_ref()?.translate(code)?;
        self.cancel();
        if repeats && self.rate > 0 {
            self.repeat = Some((
                code,
                Instant::now() + Duration::from_millis(self.delay.into()),
            ))
        }
        Some(key)
    }
    pub fn due(&mut self) -> Option<Key> {
        let (code, deadline) = self.repeat?;
        let now = Instant::now();
        if now < deadline {
            return None;
        }
        self.cancel();
        let (key, true) = self.state.as_ref()?.translate(code)? else {
            return None;
        };
        self.repeat = Some((code, now + Duration::from_secs_f64(1. / self.rate as f64)));
        Some(key)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xkb_layout_modifiers_and_release() {
        let text=c"xkb_keymap { xkb_keycodes { include \"evdev+aliases(qwerty)\" }; xkb_types { include \"complete\" }; xkb_compatibility { include \"complete\" }; xkb_symbols { include \"pc+us+inet(evdev)\" }; };";
        // A compositor may pass an fd whose shared offset is at EOF.
        use std::io::Write;
        let mut k = Keyboard::default();
        let path = std::env::temp_dir().join(format!("shell-keymap-{}", std::process::id()));
        let mut file = File::options()
            .create_new(true)
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        std::fs::remove_file(path).unwrap();
        file.write_all(text.to_bytes_with_nul()).unwrap();
        k.keymap(file.into(), text.to_bytes_with_nul().len() as u32);
        k.settings(30, 0);
        assert_eq!(k.press(15), Some(Key::Tab(false)));
        k.modifiers(1, 0, 0, 0);
        assert_eq!(k.press(15), Some(Key::Tab(true)));
        k.modifiers(0, 0, 0, 0);
        assert_eq!(k.press(30), Some(Key::Text('a')));
        k.modifiers(1, 0, 0, 0);
        assert_eq!(k.due(), Some(Key::Text('A')));
        k.release(30);
        assert!(k.deadline().is_none());
        k.modifiers(4, 0, 0, 0);
        assert_eq!(k.press(30), Some(Key::SelectAll));
        assert_eq!(k.press(46), Some(Key::Copy));
        assert_eq!(k.press(47), Some(Key::Paste));
        assert!(k.deadline().is_none());
        k.modifiers(0, 0, 0, 0);
        assert_eq!(k.press(28), Some(Key::Enter));
        assert!(k.deadline().is_none());
        assert_eq!(k.press(108), Some(Key::Down));
        k.cancel();
        assert!(k.due().is_none());
    }
}
