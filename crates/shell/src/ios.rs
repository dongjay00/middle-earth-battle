//! C interface for the Swift shell (apps/ios/MiddleEarthBattle/meb.h). Every call comes from the main thread.
use crate::{Host, start};
use meb_app::Screen;
use meb_render::{Gpu, wgpu};
use std::{ffi::{CStr, c_char, c_void}, time::Instant};

pub struct Native { host: Host, t0: Instant }

/// Start the game on a CAMetalLayer, which must outlive the returned handle. Null if there is no GPU device.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_create(layer: *mut c_void, w: u32, h: u32, left: f32, right: f32, saved: *const c_char, begin: *const c_char, seed: u32) -> *mut Native {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    // SAFETY: the caller keeps the layer alive until meb_destroy
    let surface = unsafe { instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer)) }.map_err(|e| e.to_string());
    match surface.and_then(|s| pollster::block_on(Gpu::new(instance, s, w, h))) {
        Ok(gpu) => {
            let [saved, begin] = [saved, begin].map(|s| unsafe { CStr::from_ptr(s) }.to_str().unwrap_or_default());
            Box::into_raw(Box::new(Native { host: Host::new(gpu, Screen { w, h, left, right, desk: false }, saved, start(begin), seed), t0: Instant::now() }))
        }
        Err(e) => { eprintln!("meb: {e}"); std::ptr::null_mut() }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_resize(p: *mut Native, w: u32, h: u32, left: f32, right: f32) { unsafe { &mut *p }.host.app.resize(Screen { w, h, left, right, desk: false }) }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_frame(p: *mut Native) {
    let n = unsafe { &mut *p };
    let t0 = n.t0;
    n.host.frame(|| t0.elapsed().as_secs_f64() * 1000.0);
}

/// `kind`: 0 down, 1 move, 2 up, 3 cancelled. Coordinates are physical pixels.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_pointer(p: *mut Native, kind: u32, x: f32, y: f32) { unsafe { &mut *p }.host.pointer(kind, x, y, true) }

/// The next request (see `Out::code`); false if there is none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_poll(p: *mut Native, kind: *mut u32, which: *mut u32, volume: *mut f32) -> bool {
    let Some(o) = unsafe { &mut *p }.host.poll() else { return false };
    unsafe { (*kind, *which, *volume) = o.code() }
    true
}

/// What goes with the last request, as UTF-8; valid until the next `meb_poll`. Writes its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_text(p: *mut Native, len: *mut usize) -> *const u8 {
    let t = &unsafe { &*p }.host.text;
    unsafe { *len = t.len() }
    t.as_ptr()
}

/// The answer to a question (kind 5).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_answer(p: *mut Native, text: *const c_char) { unsafe { (*p).host.app.answer(&CStr::from_ptr(text).to_string_lossy()) } }

/// What was read from `update::FEED`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_news(p: *mut Native, feed: *const c_char) { unsafe { (*p).host.app.news(&CStr::from_ptr(feed).to_string_lossy()) } }

/// Write the frame times since the last report into `buf` as a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_report(p: *mut Native, buf: *mut c_char, len: usize) {
    if len == 0 { return }
    let s = unsafe { &mut *p }.host.report();
    let n = s.len().min(len - 1);
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr(), buf.cast(), n);
        *buf.add(n) = 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn meb_destroy(p: *mut Native) { drop(unsafe { Box::from_raw(p) }) }
