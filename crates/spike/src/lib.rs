//! Renderer test shared by the desktop, web and Android shells.
mod cards;
pub mod scene;
pub mod stats;

use meb_render::{Atlas, Frame, Gpu};
use scene::{H, Scene};
use stats::Stats;

pub struct Show {
    gpu: Gpu,
    scene: Scene,
    frame: Frame,
    pub stats: Stats,
    px: f32,
    last: f64,
    pub layers: u32,
}

impl Show {
    /// `w`, `h` are physical pixels.
    pub fn new(mut gpu: Gpu, w: u32, h: u32) -> Self {
        let px = h as f32 / H;
        let mut atlas = Atlas::default();
        let scene = Scene::new(w as f32 / px, px, &mut atlas);
        gpu.upload(&mut atlas);
        Show { gpu, scene, frame: Frame::default(), stats: Stats::default(), px, last: 0.0, layers: atlas.layer_count() }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 { return }
        self.gpu.resize(w, h);
        self.px = h as f32 / H;
        let mut atlas = Atlas::default();
        self.scene = Scene::new(w as f32 / self.px, self.px, &mut atlas);
        self.gpu.upload(&mut atlas);
    }

    /// Draw the frame for time `now` (ms). `clock` reads the same clock, to time the CPU work.
    pub fn frame(&mut self, now: f64, clock: impl Fn() -> f64) {
        let Some(target) = self.gpu.acquire() else { return };
        let start = clock();
        let dt = if self.last == 0.0 { 0.0 } else { (now - self.last).max(0.0) };
        self.last = now;
        self.scene.update((dt as f32 / 1000.0).min(0.1));
        self.scene.draw(&mut self.frame, self.stats.label());
        self.gpu.render(target, &self.frame, (self.scene.w, H));
        if dt > 0.0 {
            self.stats.push(dt as f32, (clock() - start) as f32);
        }
    }

    pub fn pointer(&mut self, kind: u32, x: f32, y: f32, touch: bool) {
        let (x, y) = (x / self.px, y / self.px);
        match kind { 0 => self.scene.press(x, y), 1 => self.scene.moved(x, y), _ => self.scene.release(touch) }
    }

    pub fn quads(&self) -> usize { self.frame.quads.len() }
    pub fn adapter(&self) -> &str { &self.gpu.adapter }
    pub fn gpu(&mut self) -> &mut Gpu { &mut self.gpu }
}

#[cfg(target_os = "android")]
mod android;
#[cfg(target_arch = "wasm32")]
mod web;
