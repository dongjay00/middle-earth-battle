//! JNI bridge for the Kotlin shell (apps/android). Every call comes from the one render thread.
use crate::{Host, start};
use jni_sys::{JNIEnv, jbyteArray, jclass, jfloat, jint, jlong, jobject, jstring};
use meb_app::{Screen, battle::Key};
use meb_render::{Gpu, wgpu};
use ndk::native_window::NativeWindow;
use raw_window_handle::{AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::{ffi::CString, time::Instant};

struct Native {
    /// Declared first, so that the surface goes before its window.
    host: Host,
    t0: Instant,
    window: NativeWindow,
}

fn connect(window: &NativeWindow, backends: wgpu::Backends) -> Option<(wgpu::Instance, wgpu::Surface<'static>)> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = backends;
    let instance = wgpu::Instance::new(desc);
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
        raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window.ptr().cast())),
    };
    // SAFETY: the window outlives the surface, both are owned by `Native`
    let surface = unsafe { instance.create_surface_unsafe(target) }.ok()?;
    Some((instance, surface))
}

/// Text crosses over as UTF-8 bytes: Java's own strings encode some characters differently.
unsafe fn text(env: *mut JNIEnv, a: jbyteArray) -> String {
    unsafe {
        let f = **env;
        let mut v = vec![0u8; f.GetArrayLength.map_or(0, |g| g(env, a)) as usize];
        if let Some(get) = f.GetByteArrayRegion { get(env, a, 0, v.len() as jint, v.as_mut_ptr().cast()) }
        String::from_utf8_lossy(&v).into_owned()
    }
}

/// Start the game on a Surface. `begin` is a name as in `start`. Returns a handle for the other calls, or 0.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_create(env: *mut JNIEnv, _: jclass, surface: jobject, w: jint, h: jint, left: jfloat, right: jfloat, saved: jbyteArray, begin: jbyteArray, seed: jint) -> jlong {
    let Some(window) = (unsafe { NativeWindow::from_surface(env.cast(), surface.cast()) }) else { return 0 };
    // One backend at a time: a window accepts a single graphics API, and an instance with both would connect two.
    let gpu = [wgpu::Backends::VULKAN, wgpu::Backends::GL].into_iter().find_map(|backends| {
        let (instance, surface) = connect(&window, backends)?;
        pollster::block_on(Gpu::new(instance, surface, w as u32, h as u32)).ok()
    });
    let Some(gpu) = gpu else { return 0 };
    let screen = Screen { w: w as u32, h: h as u32, left, right, desk: false };
    let host = Host::new(gpu, screen, &unsafe { text(env, saved) }, start(&unsafe { text(env, begin) }), seed as u32);
    Box::into_raw(Box::new(Native { host, t0: Instant::now(), window })) as jlong
}

unsafe fn native<'a>(p: jlong) -> &'a mut Native { unsafe { &mut *(p as *mut Native) } }

/// The Surface was replaced (the app came back from the background): go on with the same game.
/// Returns false if that is not possible.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_attach(env: *mut JNIEnv, _: jclass, p: jlong, surface: jobject, w: jint, h: jint, left: jfloat, right: jfloat) -> u8 {
    let n = unsafe { native(p) };
    let Some(window) = (unsafe { NativeWindow::from_surface(env.cast(), surface.cast()) }) else { return 0 };
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
        raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window.ptr().cast())),
    };
    // SAFETY: as in `connect`
    if !unsafe { n.host.app.gpu().attach(target, w as u32, h as u32) } { return 0 }
    n.window = window;
    n.host.app.resize(Screen { w: w as u32, h: h as u32, left, right, desk: false });
    1
}

/// The Surface is about to go away.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_detach(_: *mut JNIEnv, _: jclass, p: jlong) {
    let n = unsafe { native(p) };
    n.host.app.cancel();
    n.host.app.gpu().detach();
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_frame(_: *mut JNIEnv, _: jclass, p: jlong) {
    let n = unsafe { native(p) };
    let t0 = n.t0;
    n.host.frame(|| t0.elapsed().as_secs_f64() * 1000.0);
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_pointer(_: *mut JNIEnv, _: jclass, p: jlong, kind: jint, x: jfloat, y: jfloat) {
    unsafe { native(p) }.host.pointer(kind as u32, x, y, true);
}

/// The back button.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_back(_: *mut JNIEnv, _: jclass, p: jlong) { unsafe { native(p) }.host.app.key(Key::Escape) }

/// The next request, packed as kind << 24 | which << 16 | volume × 1000, or -1.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_poll(_: *mut JNIEnv, _: jclass, p: jlong) -> jint {
    unsafe { native(p) }.host.poll().map_or(-1, |o| { let (k, w, v) = o.code(); (k << 24 | w << 16 | (v * 1000.0) as u32) as jint })
}

/// What goes with the last request.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_text(env: *mut JNIEnv, _: jclass, p: jlong) -> jbyteArray {
    let t = &unsafe { native(p) }.host.text;
    unsafe {
        let f = **env;
        let a = f.NewByteArray.map_or(std::ptr::null_mut(), |new| new(env, t.len() as jint));
        if !a.is_null() && let Some(set) = f.SetByteArrayRegion { set(env, a, 0, t.len() as jint, t.as_ptr().cast()) }
        a
    }
}

/// The answer to a question (kind 5).
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_answer(env: *mut JNIEnv, _: jclass, p: jlong, a: jbyteArray) { unsafe { native(p).host.app.answer(&text(env, a)) } }

/// What was read from `update::FEED`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_news(env: *mut JNIEnv, _: jclass, p: jlong, feed: jbyteArray) { unsafe { native(p).host.app.news(&text(env, feed)) } }

/// How the update goes, in percent; below zero: it failed.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_progress(_: *mut JNIEnv, _: jclass, p: jlong, percent: jint) { unsafe { native(p) }.host.app.progress(percent) }

/// Frame times since the last report.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_report(env: *mut JNIEnv, _: jclass, p: jlong) -> jstring {
    let s = CString::new(unsafe { native(p) }.host.report()).unwrap_or_default();
    unsafe { (**env).NewStringUTF.map_or(std::ptr::null_mut(), |f| f(env, s.as_ptr())) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_destroy(_: *mut JNIEnv, _: jclass, p: jlong) {
    drop(unsafe { Box::from_raw(p as *mut Native) });
}
