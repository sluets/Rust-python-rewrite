/* Test-only EGL fault injection. Forward every non-injected call to the real
 * installed library. The error belongs to the calling thread, just like EGL. */
#define _GNU_SOURCE
#define WL_EGL_PLATFORM
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <wayland-egl.h>
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static _Thread_local EGLint injected_error = EGL_SUCCESS;
static _Thread_local unsigned injections;
static _Thread_local EGLSurface first_drawn_surface;
static _Thread_local EGLSurface second_drawn_surface;

static int fail(const char *operation) {
    const char *target = getenv("SHELL_LAB_EGL_FAULT");
    if (!target || strcmp(target, operation) || (injections && !getenv("SHELL_LAB_EGL_REPEAT")))
        return 0;
    const char *code = getenv("SHELL_LAB_EGL_CODE");
    injected_error = code ? strtol(code, NULL, 0) : EGL_BAD_SURFACE;
    injections++;
    fprintf(stderr, "fixture: injected %s 0x%04x\n", operation, injected_error);
    return 1;
}

#define REAL(name) ((__typeof__(&name))dlsym(RTLD_NEXT, #name))

EGLint eglGetError(void) {
    if (injected_error != EGL_SUCCESS) {
        EGLint error = injected_error;
        injected_error = EGL_SUCCESS;
        return error;
    }
    return REAL(eglGetError)();
}

EGLBoolean eglInitialize(EGLDisplay display, EGLint *major, EGLint *minor) {
    if (fail("initialize"))
        return EGL_FALSE;
    return REAL(eglInitialize)(display, major, minor);
}

EGLContext eglCreateContext(EGLDisplay display, EGLConfig config, EGLContext share,
                            const EGLint *attributes) {
    if (fail("context"))
        return EGL_NO_CONTEXT;
    return REAL(eglCreateContext)(display, config, share, attributes);
}

EGLSurface eglCreateWindowSurface(EGLDisplay display, EGLConfig config,
                                EGLNativeWindowType window, const EGLint *attributes) {
    if (fail("surface"))
        return EGL_NO_SURFACE;
    return REAL(eglCreateWindowSurface)(display, config, window, attributes);
}

EGLBoolean eglMakeCurrent(EGLDisplay display, EGLSurface draw, EGLSurface read,
                         EGLContext context) {
    if (context != EGL_NO_CONTEXT && draw != EGL_NO_SURFACE && fail("current"))
        return EGL_FALSE;
    return REAL(eglMakeCurrent)(display, draw, read, context);
}

EGLBoolean eglSwapBuffers(EGLDisplay display, EGLSurface surface) {
    if (getenv("SHELL_LAB_EGL_TWO_SURFACES") && second_drawn_surface == EGL_NO_SURFACE) {
        EGLBoolean result = REAL(eglSwapBuffers)(display, surface);
        if (result == EGL_TRUE) {
            if (first_drawn_surface == EGL_NO_SURFACE)
                first_drawn_surface = surface;
            else if (first_drawn_surface != surface)
                second_drawn_surface = surface;
        }
        return result;
    }
    if (fail("swap"))
        return EGL_FALSE;
    return REAL(eglSwapBuffers)(display, surface);
}

EGLBoolean eglTerminate(EGLDisplay display) {
    EGLBoolean result = REAL(eglTerminate)(display);
    fprintf(stderr, "fixture: terminated display (%u)\n", result);
    return result;
}

void wl_egl_window_destroy(struct wl_egl_window *window) {
    REAL(wl_egl_window_destroy)(window);
    fprintf(stderr, "fixture: destroyed native window\n");
}

static GLuint fail_program(void) {
    fprintf(stderr, "fixture: injected GL program allocation failure\n");
    return 0;
}

__eglMustCastToProperFunctionPointerType eglGetProcAddress(const char *name) {
    const char *target = getenv("SHELL_LAB_EGL_FAULT");
    if (target && !strcmp(target, "program") && !strcmp(name, "glCreateProgram"))
        return (__eglMustCastToProperFunctionPointerType)fail_program;
    return REAL(eglGetProcAddress)(name);
}
