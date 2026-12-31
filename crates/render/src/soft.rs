//! Draws a frame on the CPU. Slow, but needs no GPU or window: for tests and screenshots.
use crate::atlas::{Atlas, LAYER};
use crate::gpu::Frame;
use tiny_skia::Pixmap;

#[derive(Default)]
pub struct Soft { layers: Vec<Vec<u8>> }

impl Soft {
    pub fn upload(&mut self, atlas: &mut Atlas) {
        self.layers.resize_with(atlas.layer_count() as usize, || vec![0; (LAYER * LAYER * 4) as usize]);
        for t in atlas.pending.drain(..) {
            let [x, y, w, _] = t.px.map(|v| v as usize);
            for (r, row) in t.data.chunks_exact(w * 4).enumerate() {
                let at = ((y + r) * LAYER as usize + x) * 4;
                self.layers[t.layer as usize][at..at + w * 4].copy_from_slice(row);
            }
        }
    }

    /// `size` is the design surface, as for `Gpu::render`.
    pub fn render(&self, frame: &Frame, size: (f32, f32), w: u32, h: u32) -> Pixmap {
        let mut out = vec![[0.05f32, 0.035, 0.024]; (w * h) as usize];
        let (kx, ky) = (w as f32 / size.0, h as f32 / size.1);
        for q in &frame.quads {
            let [ax, ay, bx, by] = [q.axes[0] * kx, q.axes[1] * ky, q.axes[2] * kx, q.axes[3] * ky];
            let (ox, oy) = (q.origin[0] * kx, q.origin[1] * ky);
            let det = ax * by - ay * bx;
            if det.abs() < 1e-6 { continue }
            let (xs, ys) = ([ox, ox + ax, ox + bx, ox + ax + bx], [oy, oy + ay, oy + by, oy + ay + by]);
            let span = |v: [f32; 4], n: u32| {
                let (a, b) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &c| (a.min(c), b.max(c)));
                (a.floor().max(0.0) as u32)..(b.ceil().clamp(0.0, n as f32) as u32)
            };
            for y in span(ys, h) {
                for x in span(xs, w) {
                    let (dx, dy) = (x as f32 + 0.5 - ox, y as f32 + 0.5 - oy);
                    let (u, v) = ((dx * by - dy * bx) / det, (dy * ax - dx * ay) / det);
                    if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) { continue }
                    let t = self.sample(q.layer, (q.uv[0] + u * q.uv[2]) * LAYER as f32, (q.uv[1] + v * q.uv[3]) * LAYER as f32);
                    let a = 1.0 - t[3] * q.color[3];
                    let d = &mut out[(y * w + x) as usize];
                    for c in 0..3 { d[c] = d[c] * a + t[c] * q.color[c] }
                }
            }
        }
        let mut p = Pixmap::new(w, h).expect("a size");
        for (d, s) in p.data_mut().chunks_exact_mut(4).zip(&out) {
            for c in 0..3 { d[c] = (s[c].clamp(0.0, 1.0) * 255.0).round() as u8 }
            d[3] = 255;
        }
        p
    }

    fn sample(&self, layer: u32, x: f32, y: f32) -> [f32; 4] {
        let Some(l) = self.layers.get(layer as usize) else { return [0.0; 4] };
        let (x, y) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
        let (x0, y0, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
        let max = LAYER as usize - 1;
        let at = |x: usize, y: usize| { let i = (y.min(max) * LAYER as usize + x.min(max)) * 4; [l[i], l[i + 1], l[i + 2], l[i + 3]].map(|v| v as f32 / 255.0) };
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
        std::array::from_fn(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
    }
}
