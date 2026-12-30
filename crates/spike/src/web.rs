//! Browser shell: JavaScript owns the canvas, the clock and pointer events (see web/index.html).
use crate::Show;
use meb_render::{Gpu, wgpu};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn now() -> f64;
}

#[wasm_bindgen]
pub struct WebShow(Show);

#[wasm_bindgen]
impl WebShow {
    /// `webgl` forces the WebGL 2 path that browsers without WebGPU take.
    pub async fn create(canvas: web_sys::HtmlCanvasElement, webgl: bool) -> Result<WebShow, JsValue> {
        console_error_panic_hook::set_once();
        let (w, h) = (canvas.width(), canvas.height());
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = if webgl { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL };
        let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| e.to_string())?;
        Ok(WebShow(Show::new(Gpu::new(instance, surface, w, h).await?, w, h)))
    }
    pub fn frame(&mut self, t: f64) { self.0.frame(t, now) }
    pub fn resize(&mut self, w: u32, h: u32) { self.0.resize(w, h) }
    pub fn pointer(&mut self, kind: u32, x: f32, y: f32, touch: bool) { self.0.pointer(kind, x, y, touch) }
    pub fn reset(&mut self) { self.0.stats.reset() }
    pub fn report(&self) -> String { format!("{} | {} quads | {} layers | {}", self.0.adapter(), self.0.quads(), self.0.layers, self.0.stats.report()) }
}
