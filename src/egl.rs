//! All EGL handles stay on the event thread. Windows retain the display.
//! The platform drops each Window before destroying its wl_surface.
use std::{
    ffi::{CString, c_char, c_void},
    fmt,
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
    fn eglGetCurrentSurface(which: i32) -> Ptr;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    Surface,
    Context,
    Fatal,
}

pub struct Error {
    step: &'static str,
    code: Option<u32>,
    recovery: Recovery,
}
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self} ({:?})", self.recovery)
    }
}
impl Error {
    fn egl(step: &'static str) -> Self {
        let code = unsafe { eglGetError() };
        let recovery = match code {
            0x3003 | 0x300b | 0x300d => Recovery::Surface, // BAD_ALLOC, BAD_NATIVE_WINDOW, BAD_SURFACE
            0x3001 | 0x3006 | 0x3007 | 0x3008 | 0x300e => Recovery::Context,
            _ => Recovery::Fatal,
        };
        Self {
            step,
            code: Some(code),
            recovery,
        }
    }
    pub fn recovery(&self) -> Recovery {
        self.recovery
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed", self.step)?;
        if let Some(code) = self.code {
            write!(f, " (EGL 0x{code:04x})")?;
        }
        Ok(())
    }
}
impl std::error::Error for Error {}

fn check(ok: bool, step: &'static str) -> Result<(), Error> {
    if ok { Ok(()) } else { Err(Error::egl(step)) }
}

fn startup_check(ok: bool, step: &'static str) -> Result<(), Error> {
    check(ok, step).map_err(|mut error| {
        // There is no usable context or surface to repair yet.
        error.recovery = Recovery::Fatal;
        error
    })
}
pub struct Display {
    d: Ptr,
    config: Ptr,
    context: Ptr,
    _connection: Option<Connection>,
}
impl Display {
    pub fn new(conn: Option<Connection>) -> Result<Rc<Self>, Error> {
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
            startup_check(!d.is_null(), "get display")?;
            startup_check(
                eglInitialize(d, null_mut(), null_mut()) != 0,
                "initialize display",
            )?;
            // Own initialization immediately so a later failure terminates it.
            let mut display = Self {
                d,
                config: null_mut(),
                context: null_mut(),
                _connection: conn,
            };
            startup_check(eglBindAPI(0x30a0) != 0, "bind GLES")?;
            let mut n = 0;
            startup_check(
                eglChooseConfig(d, attrs.as_ptr(), &mut display.config, 1, &mut n) != 0,
                "choose ES3 RGBA8",
            )?;
            if n != 1 || display.config.is_null() {
                return Err(Error {
                    step: "find ES3 RGBA8 config",
                    code: None,
                    recovery: Recovery::Fatal,
                });
            }
            display.context =
                eglCreateContext(d, display.config, null_mut(), [0x3098, 3, 0x3038].as_ptr());
            startup_check(!display.context.is_null(), "create context")?;
            Ok(Rc::new(display))
        }
    }
    pub fn window(self: &Rc<Self>, surface: &WlSurface, w: i32, h: i32) -> Result<Window, Error> {
        unsafe {
            let win = wl_egl_window_create(surface.id().as_ptr().cast(), w, h);
            if win.is_null() {
                return Err(Error {
                    step: "create Wayland EGL window",
                    code: None,
                    recovery: Recovery::Surface,
                });
            }
            let s = eglCreateWindowSurface(self.d, self.config, win, std::ptr::null());
            if let Err(error) = check(!s.is_null(), "create EGL surface") {
                wl_egl_window_destroy(win);
                return Err(error);
            }
            Ok(Window {
                display: self.clone(),
                win,
                s,
                interval_set: false,
                size: (w, h),
            })
        }
    }
    #[cfg(test)]
    pub fn offscreen(self: &Rc<Self>) -> Result<Window, Error> {
        let s = unsafe {
            eglCreatePbufferSurface(
                self.d,
                self.config,
                [0x3057, 1440, 0x3056, 700, 0x3038].as_ptr(),
            )
        };
        check(!s.is_null(), "pbuffer")?;
        Ok(Window {
            display: self.clone(),
            win: null_mut(),
            s,
            interval_set: false,
            size: (1440, 700),
        })
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            if !self.context.is_null() {
                eglDestroyContext(self.d, self.context);
            }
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
    pub fn current(&mut self, w: i32, h: i32) -> Result<(), Error> {
        unsafe {
            if self.size != (w, h) && !self.win.is_null() {
                wl_egl_window_resize(self.win, w, h, 0, 0);
                self.size = (w, h)
            }
            let d = &self.display;
            check(
                eglMakeCurrent(d.d, self.s, self.s, d.context) != 0,
                "make current",
            )?;
            // The event loop owns frame pacing. Avoid a second implicit
            // wait for a hidden window inside the Wayland EGL driver.
            // SAFETY: d and the window surface are current on this thread.
            if !self.win.is_null() && !self.interval_set {
                self.interval_set = true;
                if eglSwapInterval(d.d, 0) == 0 {
                    let error = Error::egl("set swap interval");
                    if error.recovery() != Recovery::Fatal {
                        return Err(error);
                    }
                    eprintln!("{error}; swap interval unchanged");
                }
            }
            Ok(())
        }
    }
    pub fn swap(&self) -> Result<(), Error> {
        unsafe { check(eglSwapBuffers(self.display.d, self.s) != 0, "swap") }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let d = self.display.d;
            // Only unbind our own surface. Other windows share the context.
            if eglGetCurrentSurface(0x3059) == self.s || eglGetCurrentSurface(0x305a) == self.s {
                eglMakeCurrent(d, null_mut(), null_mut(), null_mut());
            }
            // Cleanup after a lost context is best-effort. No GL calls follow
            // destruction of the context that owned those resources.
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
