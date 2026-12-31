//! How evenly frames come.
#[derive(Default)]
pub struct Pace { last: Option<f64>, gaps: Vec<f32>, work: Vec<f32> }

impl Pace {
    /// When a frame began, and when its work was handed to the GPU (waiting for the screen included), in milliseconds.
    pub fn push(&mut self, start: f64, end: f64) {
        if let Some(l) = self.last.replace(start) { self.gaps.push((start - l) as f32) }
        self.work.push((end - start) as f32);
        if self.gaps.len() > 100_000 { self.gaps.clear(); self.work.clear() }
    }
    /// A summary of the frames since the last one.
    pub fn take(&mut self) -> String {
        let mut g = std::mem::take(&mut self.gaps);
        let mut w = std::mem::take(&mut self.work);
        if g.is_empty() { return "no frames".into() }
        g.sort_by(f32::total_cmp);
        w.sort_by(f32::total_cmp);
        let at = |v: &[f32], q: f32| v[((v.len() - 1) as f32 * q) as usize];
        let fps = 1000.0 * g.len() as f32 / g.iter().sum::<f32>();
        format!("{} frames, {fps:.1} fps, gap p50 {:.1} p99 {:.1} max {:.1} ms, frame p50 {:.2} p99 {:.2} max {:.2} ms", g.len(), at(&g, 0.5), at(&g, 0.99), at(&g, 1.0), at(&w, 0.5), at(&w, 0.99), at(&w, 1.0))
    }
}
