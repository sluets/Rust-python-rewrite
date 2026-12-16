//! All EGL handles stay on the event thread. Windows retain the display.
//! The platform drops each Window before destroying its wl_surface.
use std::{
    ffi::{CString, c_char, c_void},
    ptr::null_mut,
    rc::Rc,
};
use wayland_client::{Connection, Proxy, protocol::wl_surface::WlSurface};
type Ptr = *mut c_void;
#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetDisplay(native: Ptr) -> Ptr;
    fn eglGetPlatformDisplay(platform: u32, native: Ptr, attributes: *const isize) -> Ptr;
    fn eglInitialize(d: Ptr, major: *mut i32, minor: *mut i32) -> u32;
    fn eglBindAPI(api: u32) -> u32;
    fn eglChooseConfig(
        d: Ptr,
        attrs: *const i32,
        config: *mut Ptr,
        count: i32,
        num: *mut i32,
    ) -> u32;
    fn eglCreateContext(d: Ptr, config: Ptr, shared: Ptr, attrs: *const i32) -> Ptr;
    fn eglCreateWindowSurface(d: Ptr, config: Ptr, window: Ptr, attrs: *const i32) -> Ptr;
    fn eglMakeCurrent(d: Ptr, draw: Ptr, read: Ptr, context: Ptr) -> u32;
    fn eglSwapInterval(d: Ptr, interval: i32) -> u32;
    fn eglSwapBuffers(d: Ptr, s: Ptr) -> u32;
    fn eglDestroySurface(d: Ptr, s: Ptr) -> u32;
    fn eglDestroyContext(d: Ptr, c: Ptr) -> u32;
    fn eglTerminate(d: Ptr) -> u32;
    fn eglGetError() -> u32;
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
    #[cfg(test)]
    fn eglCreatePbufferSurface(d: Ptr, config: Ptr, attrs: *const i32) -> Ptr;
}
#[link(name = "wayland-egl")]
unsafe extern "C" {
    fn wl_egl_window_create(surface: Ptr, w: i32, h: i32) -> Ptr;
    fn wl_egl_window_resize(win: Ptr, w: i32, h: i32, x: i32, y: i32);
    fn wl_egl_window_destroy(win: Ptr);
}
fn check(ok: bool, step: &str) {
    if !ok {
        panic!("{step} failed (EGL 0x{:x})", unsafe { eglGetError() })
    }
}
pub struct Display {
    d: Ptr,
    config: Ptr,
    context: Ptr,
    _connection: Option<Connection>,
}
impl Display {
    pub fn new(conn: Option<Connection>) -> Rc<Self> {
        // EGL_WINDOW_BIT for Wayland or EGL_PBUFFER_BIT for the offscreen test.
        let native = conn
            .as_ref()
            .map_or(null_mut(), |c| c.backend().display_ptr().cast());
        let attrs = [
            0x3033,
            if conn.is_some() { 4 } else { 1 },
            0x3040,
            0x40,
            0x3024,
            8,
            0x3023,
            8,
            0x3022,
            8,
            0x3021,
            8,
            0x3038,
        ];
        unsafe {
            let d = if conn.is_some() {
                // EGL_PLATFORM_WAYLAND_KHR
                eglGetPlatformDisplay(0x31d8, native, std::ptr::null())
            } else {
                eglGetDisplay(native)
            };
            check(
                !d.is_null() && eglInitialize(d, null_mut(), null_mut()) != 0,
                "initialize display",
            );
            check(eglBindAPI(0x30a0) != 0, "bind GLES");
            let mut config = null_mut();
            let mut n = 0;
            check(
                eglChooseConfig(d, attrs.as_ptr(), &mut config, 1, &mut n) != 0 && n == 1,
                "choose ES3 RGBA8",
            );
            let context = eglCreateContext(d, config, null_mut(), [0x3098, 3, 0x3038].as_ptr());
            check(!context.is_null(), "create context");
            Rc::new(Self {
                d,
                config,
                context,
                _connection: conn,
            })
        }
    }
    pub fn window(self: &Rc<Self>, surface: &WlSurface, w: i32, h: i32) -> Window {
        unsafe {
            let win = wl_egl_window_create(surface.id().as_ptr().cast(), w, h);
            check(!win.is_null(), "create native window");
            let s = eglCreateWindowSurface(self.d, self.config, win, std::ptr::null());
            check(!s.is_null(), "create EGL surface");
            Window {
                display: self.clone(),
                win,
                s,
                interval_set: false,
                size: (w, h),
            }
        }
    }
    #[cfg(test)]
    pub fn offscreen(self: &Rc<Self>) -> Window {
        let s = unsafe {
            eglCreatePbufferSurface(
                self.d,
                self.config,
                [0x3057, 1440, 0x3056, 700, 0x3038].as_ptr(),
            )
        };
        check(!s.is_null(), "pbuffer");
        Window {
            display: self.clone(),
            win: null_mut(),
            s,
            interval_set: false,
            size: (1440, 700),
        }
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            eglDestroyContext(self.d, self.context);
            eglTerminate(self.d);
        }
    }
}
pub struct Window {
    display: Rc<Display>,
    win: Ptr,
    s: Ptr,
    interval_set: bool,
    size: (i32, i32),
}
impl Window {
    pub fn current(&mut self, w: i32, h: i32) {
        unsafe {
            if self.size != (w, h) && !self.win.is_null() {
                wl_egl_window_resize(self.win, w, h, 0, 0);
                self.size = (w, h)
            }
            let d = &self.display;
            check(
                eglMakeCurrent(d.d, self.s, self.s, d.context) != 0,
                "make current",
            );
            // The event loop owns frame pacing. Avoid a second implicit
            // wait for a hidden window inside the Wayland EGL driver.
            // SAFETY: d and the window surface are current on this thread.
            if !self.win.is_null() && !self.interval_set {
                self.interval_set = true;
                if eglSwapInterval(d.d, 0) == 0 {
                    eprintln!("EGL swap interval unchanged (0x{:x})", eglGetError());
                }
            }
        }
    }
    pub fn swap(&self) {
        unsafe { check(eglSwapBuffers(self.display.d, self.s) != 0, "swap") }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let d = self.display.d;
            eglMakeCurrent(d, null_mut(), null_mut(), null_mut());
            eglDestroySurface(d, self.s);
            if !self.win.is_null() {
                wl_egl_window_destroy(self.win)
            }
        }
    }
}
pub fn load(name: &str) -> *const c_void {
    unsafe { eglGetProcAddress(CString::new(name).unwrap().as_ptr()) }
}
