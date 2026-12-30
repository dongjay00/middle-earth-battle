//! Desktop shell. `--bench` runs for ten seconds, prints frame times and quits.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn main() {}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() {
    desktop::run()
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod desktop {
    use meb_render::{Gpu, wgpu};
    use meb_spike::Show;
    use std::{sync::Arc, time::Instant};
    use winit::{
        application::ApplicationHandler,
        dpi::LogicalSize,
        event::{ElementState, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        window::{Window, WindowId},
    };

    struct App { t0: Instant, win: Option<Arc<Window>>, show: Option<Show>, at: (f32, f32), bench: bool, warm: bool, ready: f64 }

    pub fn run() {
        let bench = std::env::args().any(|a| a == "--bench");
        let mut app = App { t0: Instant::now(), win: None, show: None, at: (0.0, 0.0), bench, warm: false, ready: 0.0 };
        EventLoop::new().unwrap().run_app(&mut app).unwrap();
    }

    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.win.is_some() { return }
            let attrs = Window::default_attributes().with_title("가운데땅 전투 2.0 렌더러 시험").with_inner_size(LogicalSize::new(1440, 810));
            let win = Arc::new(el.create_window(attrs).unwrap());
            let size = win.inner_size();
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
            let surface = instance.create_surface(win.clone()).unwrap();
            let gpu = pollster::block_on(Gpu::new(instance, surface, size.width, size.height)).unwrap();
            let t = Instant::now();
            let show = Show::new(gpu, size.width, size.height);
            println!("{} | {}x{} | bake {} ms, {} atlas layers", show.adapter(), size.width, size.height, t.elapsed().as_millis(), show.layers);
            self.ready = self.t0.elapsed().as_secs_f64();
            self.show = Some(show);
            win.request_redraw();
            self.win = Some(win);
        }

        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
            let (Some(show), Some(win)) = (&mut self.show, &self.win) else { return };
            match ev {
                WindowEvent::CloseRequested => el.exit(),
                WindowEvent::Resized(s) if s != win.inner_size() || s.width > 0 && self.warm => show.resize(s.width, s.height),
                WindowEvent::CursorMoved { position: p, .. } => {
                    self.at = (p.x as f32, p.y as f32);
                    show.pointer(1, self.at.0, self.at.1, false);
                }
                WindowEvent::MouseInput { state, .. } => show.pointer(if state == ElementState::Pressed { 0 } else { 2 }, self.at.0, self.at.1, false),
                WindowEvent::RedrawRequested => {
                    let t0 = self.t0;
                    let clock = || t0.elapsed().as_secs_f64() * 1000.0;
                    show.frame(clock(), clock);
                    let ran = clock() / 1000.0 - self.ready;
                    if !self.warm && ran > 1.5 { self.warm = true; show.stats.reset() }
                    if self.bench && ran > 11.5 {
                        println!("{} | {} quads", show.stats.report(), show.quads());
                        el.exit();
                    }
                    win.request_redraw();
                }
                _ => {}
            }
        }
    }
}
