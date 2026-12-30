//! JNI bridge for the Kotlin shell (apps/android). Every call comes from the one render thread.
use crate::Show;
use jni_sys::{JNIEnv, jclass, jfloat, jint, jlong, jobject, jstring};
use meb_render::{Gpu, wgpu};
use ndk::native_window::NativeWindow;
use raw_window_handle::{AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::{ffi::CString, time::Instant};

struct Native {
    show: Show,
    t0: Instant,
    /// Keeps the surface's window alive while the renderer uses it.
    _window: NativeWindow,
}

/// Build the renderer on a Surface. Returns a handle for the other calls, or 0.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_create(env: *mut JNIEnv, _: jclass, surface: jobject, w: jint, h: jint) -> jlong {
    let Some(window) = (unsafe { NativeWindow::from_surface(env.cast(), surface.cast()) }) else { return 0 };
    // One backend at a time: a window accepts a single graphics API, and an instance with both would connect two.
    let gpu = [wgpu::Backends::VULKAN, wgpu::Backends::GL].into_iter().find_map(|backends| {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = backends;
        let instance = wgpu::Instance::new(desc);
        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
            raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window.ptr().cast())),
        };
        // SAFETY: the window outlives the surface, both are owned by `Native`
        let surface = unsafe { instance.create_surface_unsafe(target) }.ok()?;
        pollster::block_on(Gpu::new(instance, surface, w as u32, h as u32)).ok()
    });
    let Some(gpu) = gpu else { return 0 };
    let show = Show::new(gpu, w as u32, h as u32);
    Box::into_raw(Box::new(Native { show, t0: Instant::now(), _window: window })) as jlong
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_frame(_: *mut JNIEnv, _: jclass, p: jlong) {
    let n = unsafe { &mut *(p as *mut Native) };
    let t0 = n.t0;
    let clock = || t0.elapsed().as_secs_f64() * 1000.0;
    n.show.frame(clock(), clock);
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_pointer(_: *mut JNIEnv, _: jclass, p: jlong, kind: jint, x: jfloat, y: jfloat) {
    unsafe { &mut *(p as *mut Native) }.show.pointer(kind as u32, x, y, true);
}

/// Frame times since the last report.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_report(env: *mut JNIEnv, _: jclass, p: jlong) -> jstring {
    let show = &mut unsafe { &mut *(p as *mut Native) }.show;
    let s = CString::new(format!("{} | {} quads | {}", show.adapter(), show.quads(), show.stats.report())).unwrap_or_default();
    show.stats.reset();
    unsafe { (**env).NewStringUTF.map_or(std::ptr::null_mut(), |f| f(env, s.as_ptr())) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_dongjay_meb_Native_destroy(_: *mut JNIEnv, _: jclass, p: jlong) {
    drop(unsafe { Box::from_raw(p as *mut Native) });
}
