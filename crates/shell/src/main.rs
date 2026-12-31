//! The desktop app.
//!
//! middle-earth-battle [versus | decks | collection | credits | story | tutorial | <chapter>] [--bench] [--update]
//! --bench: print frame times after ten seconds and quit. --update: take a new version without asking.
// no console window beside the game
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn main() {}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn main() { desktop::run() }

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod files;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod sound;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod updater;

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod desktop {
    use crate::{files, sound::Sound, updater::{News, Updater}};
    use meb_app::{Screen, battle::Key, out::Out};
    use meb_render::{Gpu, wgpu};
    use meb_shell::{Host, start};
    use std::{sync::Arc, time::{Instant, SystemTime, UNIX_EPOCH}};
    use winit::{
        application::ApplicationHandler,
        dpi::{LogicalSize, PhysicalSize},
        event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        keyboard::{KeyCode, NamedKey, PhysicalKey, Key as Typed},
        window::{CursorIcon, Fullscreen, Window, WindowId},
    };

    struct Desktop { t0: Instant, win: Option<Arc<Window>>, host: Option<Host>, sound: Sound, updater: Updater, at: (f32, f32), hand: bool, start: String, bench: bool, warm: bool, update: bool,
        /// The deck name being typed.
        naming: Option<String>,
    }

    pub fn run() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut app = Desktop {
            t0: Instant::now(), win: None, host: None, sound: Sound::open(), updater: Updater::look(), at: (0.0, 0.0), hand: false, warm: false, naming: None,
            update: args.iter().any(|a| a == "--update"),
            bench: args.iter().any(|a| a == "--bench"),
            start: args.into_iter().find(|a| !a.starts_with("--")).unwrap_or_default(),
        };
        EventLoop::new().expect("a display").run_app(&mut app).expect("the event loop runs");
    }

    fn screen(s: PhysicalSize<u32>) -> Screen { Screen { w: s.width, h: s.height, left: 0.0, right: 0.0, desk: true } }

    impl ApplicationHandler for Desktop {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.win.is_some() { return }
            let attrs = Window::default_attributes().with_title("가운데땅 전투").with_inner_size(LogicalSize::new(1280, 720)).with_min_inner_size(LogicalSize::new(800, 480));
            let win = Arc::new(el.create_window(attrs).expect("a window"));
            let size = win.inner_size();
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
            let surface = instance.create_surface(win.clone()).expect("a surface");
            let gpu = pollster::block_on(Gpu::new(instance, surface, size.width, size.height)).expect("a GPU");
            let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_millis() as u32);
            self.host = Some(Host::new(gpu, screen(size), &files::load(), start(&self.start), seed));
            win.request_redraw();
            self.win = Some(win);
        }

        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
            let (Some(host), Some(win)) = (&mut self.host, &self.win) else { return };
            let (x, y) = self.at;
            match ev {
                WindowEvent::CloseRequested => el.exit(),
                WindowEvent::Resized(s) => host.app.resize(screen(s)),
                WindowEvent::CursorMoved { position: p, .. } => { self.at = (p.x as f32, p.y as f32); host.pointer(1, self.at.0, self.at.1, false) }
                WindowEvent::CursorLeft { .. } => host.app.away(),
                WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => host.pointer(if state == ElementState::Pressed { 0 } else { 2 }, x, y, false),
                WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Right, .. } => host.pointer(4, x, y, false),
                WindowEvent::Touch(t) => {
                    let kind = match t.phase { TouchPhase::Started => 0, TouchPhase::Moved => 1, TouchPhase::Ended => 2, TouchPhase::Cancelled => 3 };
                    host.pointer(kind, t.location.x as f32, t.location.y as f32, true)
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let (dx, dy) = match delta { MouseScrollDelta::LineDelta(x, y) => (x * 40.0, y * 40.0), MouseScrollDelta::PixelDelta(p) => (p.x as f32, p.y as f32) };
                    host.app.wheel(x, y, -if dy.abs() > dx.abs() { dy } else { dx });
                }
                WindowEvent::Ime(winit::event::Ime::Commit(t)) => if let Some(n) = &mut self.naming { n.push_str(&t); host.app.answer(n) },
                WindowEvent::KeyboardInput { event: e, .. } if e.state == ElementState::Pressed && self.naming.is_some() => {
                    let n = self.naming.as_mut().expect("just seen");
                    match &e.logical_key {
                        Typed::Named(NamedKey::Enter | NamedKey::Escape) => { self.naming = None; win.set_ime_allowed(false); return }
                        Typed::Named(NamedKey::Backspace) => { n.pop(); }
                        Typed::Named(NamedKey::Space) => n.push(' '),
                        Typed::Character(c) => n.push_str(c),
                        _ => return,
                    }
                    host.app.answer(n);
                }
                WindowEvent::KeyboardInput { event: e, .. } if e.state == ElementState::Pressed && !e.repeat => match e.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => host.app.key(Key::Escape),
                    PhysicalKey::Code(KeyCode::Space) => host.app.key(Key::Space),
                    PhysicalKey::Code(KeyCode::F11) => win.set_fullscreen(win.fullscreen().is_none().then_some(Fullscreen::Borderless(None))),
                    _ => {}
                },
                WindowEvent::RedrawRequested => {
                    let t0 = self.t0;
                    host.frame(|| t0.elapsed().as_secs_f64() * 1000.0);
                    if host.app.hot() != self.hand { self.hand = !self.hand; win.set_cursor(if self.hand { CursorIcon::Pointer } else { CursorIcon::Default }) }
                    while let Some(n) = self.updater.poll() {
                        match n { 
                            News::Feed(f) => { host.app.news(&f); if self.update && let Some(r) = host.app.offer().filter(|r| r.installs) { self.updater.fetch(r.clone()) } }
                            News::Progress(100) if self.update => if self.updater.install() { el.exit() },
                            News::Progress(p) => host.app.progress(p),
                        }
                    }
                    while let Some(o) = host.poll() {
                        match o {
                            Out::Save(s) => files::save(&s),
                            Out::Link(u) => files::browse(&u),
                            Out::Update(_) => if let Some(r) = host.app.offer() { self.updater.fetch(r.clone()) },
                            Out::Install => if self.updater.install() { el.exit() },
                            // typed straight into the page: Enter ends it
                            Out::Ask(_) => { self.naming = Some(String::new()); win.set_ime_allowed(true) }
                            Out::Leave => el.exit(),
                            o => self.sound.play(o),
                        }
                    }
                    let ran = t0.elapsed().as_secs_f64();
                    if self.bench && !self.warm && ran > 5.0 { self.warm = true; host.report(); }
                    if self.bench && ran > 15.0 { println!("{}", host.report()); el.exit() }
                    win.request_redraw();
                }
                _ => {}
            }
        }
    }
}
