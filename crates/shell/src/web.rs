//! For the browser: JavaScript owns the canvas, the clock, the network and sound (see web/index.html).
use crate::{Host, start};
use meb_app::{Screen, assets, battle::Key, out::Sfx};
use meb_render::{Gpu, wgpu};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn now() -> f64;
}

#[wasm_bindgen]
pub fn fonts() -> Vec<String> { assets::FONTS.map(String::from).to_vec() }
#[wasm_bindgen]
pub fn sounds() -> Vec<String> { Sfx::FILES.map(String::from).to_vec() }
/// Hand over a file that was asked for.
#[wasm_bindgen]
pub fn put(path: String, bytes: Vec<u8>) { assets::put(path, bytes) }

#[wasm_bindgen]
pub struct Game(Host);

fn screen(w: u32, h: u32, left: f32, right: f32, desk: bool) -> Screen { Screen { w, h, left, right, desk } }

#[wasm_bindgen]
impl Game {
    /// The fonts must have been put first. `desk`: played with a mouse. `webgl` forces the path that browsers without WebGPU take.
    pub async fn create(canvas: web_sys::HtmlCanvasElement, webgl: bool, saved: String, begin: String, seed: u32, left: f32, right: f32, desk: bool) -> Result<Game, JsValue> {
        console_error_panic_hook::set_once();
        let (w, h) = (canvas.width(), canvas.height());
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = if webgl { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL };
        let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| e.to_string())?;
        Ok(Game(Host::new(Gpu::new(instance, surface, w, h).await?, screen(w, h, left, right, desk), &saved, start(&begin), seed)))
    }
    pub fn frame(&mut self) { self.0.frame(now) }
    pub fn resize(&mut self, w: u32, h: u32, left: f32, right: f32, desk: bool) { self.0.app.resize(screen(w, h, left, right, desk)) }
    pub fn pointer(&mut self, kind: u32, x: f32, y: f32, touch: bool) { self.0.pointer(kind, x, y, touch) }
    pub fn wheel(&mut self, x: f32, y: f32, d: f32) { self.0.app.wheel(x, y, d) }
    /// The answer to a question (kind 5).
    pub fn answer(&mut self, text: &str) { self.0.app.answer(text) }
    /// What goes with the last request: data to save, a link, a question.
    pub fn text(&self) -> String { self.0.text.clone() }
    /// Would a click where the mouse is do something?
    pub fn hot(&self) -> bool { self.0.app.hot() }
    pub fn away(&mut self) { self.0.app.away() }
    pub fn key(&mut self, escape: bool) { self.0.app.key(if escape { Key::Escape } else { Key::Space }) }
    /// Files to fetch and `put` before the next battle can start.
    pub fn missing(&self) -> Vec<String> { self.0.app.missing() }
    /// [kind, which, volume] or nothing: see `Out::code`.
    pub fn poll(&mut self) -> Option<Vec<f32>> { self.0.poll().map(|o| { let (k, w, v) = o.code(); vec![k as f32, w as f32, v] }) }
    pub fn report(&mut self) -> String { self.0.report() }
}
