//! Frame times: a label for the screen, refreshed twice a second, and percentiles for reports.
#[derive(Default)]
pub struct Stats {
    /// (ms since the previous frame, ms of CPU work in this frame)
    frames: Vec<(f32, f32)>,
    window: (f32, f32, u32, f32),
    label: String,
}

impl Stats {
    pub fn push(&mut self, dt: f32, cpu: f32) {
        self.frames.push((dt, cpu));
        let w = &mut self.window;
        *w = (w.0 + dt, w.1 + cpu, w.2 + 1, w.3.max(dt));
        if w.0 > 500.0 {
            let n = w.2 as f32;
            self.label = format!("{:.0} fps  max {:.0} ms  cpu {:.0} us", n * 1000.0 / w.0, w.3, w.1 / n * 1000.0);
            *w = Default::default();
        }
    }
    pub fn label(&self) -> &str { &self.label }
    pub fn reset(&mut self) { self.frames.clear() }

    pub fn report(&self) -> String {
        let sorted = |f: fn(&(f32, f32)) -> f32| { let mut v: Vec<f32> = self.frames.iter().map(f).collect(); v.sort_by(f32::total_cmp); v };
        let (dt, cpu) = (sorted(|f| f.0), sorted(|f| f.1));
        if dt.is_empty() { return "no frames".into() }
        let q = |v: &[f32], p: f32| v[((v.len() - 1) as f32 * p) as usize];
        format!("fps {:.0} | frame p50 {:.1} p95 {:.1} p99 {:.1} max {:.1} ms | over20ms {}/{} | cpu p50 {:.2} p99 {:.2} ms",
            dt.len() as f32 * 1000.0 / dt.iter().sum::<f32>(), q(&dt, 0.5), q(&dt, 0.95), q(&dt, 0.99), q(&dt, 1.0),
            dt.iter().filter(|&&d| d > 20.0).count(), dt.len(), q(&cpu, 0.5), q(&cpu, 0.99))
    }
}
