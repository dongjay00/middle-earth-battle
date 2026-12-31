//! Movement: poses that glide, sparks that fly.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub x: f32, pub y: f32, pub s: f32, pub r: f32, pub o: f32 }
impl Pose {
    pub fn new(x: f32, y: f32, s: f32) -> Self { Pose { x, y, s, r: 0.0, o: 1.0 } }
    pub fn rot(mut self, r: f32) -> Self { self.r = r; self }
    pub fn fade(mut self, o: f32) -> Self { self.o = o; self }
    fn mix(self, b: Pose, k: f32) -> Pose {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Pose { x: m(self.x, b.x), y: m(self.y, b.y), s: m(self.s, b.s), r: m(self.r, b.r), o: m(self.o, b.o) }
    }
}

pub fn clamp01(t: f32) -> f32 { t.clamp(0.0, 1.0) }
/// Fast start, soft landing.
pub fn out(t: f32) -> f32 { 1.0 - (1.0 - clamp01(t)).powi(3) }
pub fn smooth(t: f32) -> f32 { let t = clamp01(t); t * t * (3.0 - 2.0 * t) }
/// 0 → 1 → 0 with quick ends.
pub fn hold(t: f32, len: f32, edge: f32) -> f32 { (t / edge).min((len - t) / edge).clamp(0.0, 1.0) }

#[derive(Clone, Copy, Debug)]
enum Kick { Lunge(f32, f32), Shake }

/// How long the attacker takes to reach its target.
pub const LUNGE_HIT: f32 = 0.27;

/// A piece that glides to wherever it is told to be, and can lunge, shake or pop on the way.
#[derive(Clone, Debug)]
pub struct Mover {
    from: Pose,
    to: Pose,
    t: f32,
    dur: f32,
    kick: Option<(Kick, f32)>,
    pop: f32,
    /// 0 face down, 1 face up.
    pub face: f32,
    pub turn_to: f32,
    /// On its way out: stays put until it is dropped.
    pub fading: bool,
}

impl Mover {
    pub fn new(from: Pose) -> Self { Mover { from, to: from, t: 1.0, dur: 0.001, kick: None, pop: 9.0, face: 1.0, turn_to: 1.0, fading: false } }

    pub fn glide(&mut self, to: Pose, dur: f32, delay: f32) {
        if self.to == to { return }
        (self.from, self.to, self.t, self.dur) = (self.home(), to, -delay, dur);
    }
    pub fn put(&mut self, at: Pose) { (self.from, self.to, self.t) = (at, at, self.dur) }
    pub fn lunge(&mut self, x: f32, y: f32) { self.kick = Some((Kick::Lunge((x - self.to.x) * 0.82, (y - self.to.y) * 0.82), 0.0)) }
    pub fn shake(&mut self) { if self.kick.is_none() { self.kick = Some((Kick::Shake, 0.0)) } }
    pub fn pop(&mut self) { self.pop = 0.0 }
    pub fn lunging(&self) -> bool { matches!(self.kick, Some((Kick::Lunge(..), _))) }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        self.pop += dt;
        self.face += (self.turn_to - self.face).clamp(-dt * 2.4, dt * 2.4);
        if let Some((k, t)) = &mut self.kick {
            *t += dt;
            if *t > match k { Kick::Lunge(..) => 0.55, Kick::Shake => 0.24 } { self.kick = None }
        }
    }

    fn home(&self) -> Pose { self.from.mix(self.to, out(self.t / self.dur)) }

    pub fn pose(&self) -> Pose {
        let mut p = self.home();
        match self.kick {
            Some((Kick::Lunge(dx, dy), t)) => {
                let k = match t {
                    t if t < 0.12 => -0.08 * smooth(t / 0.12),
                    t if t < LUNGE_HIT => -0.08 + 1.08 * ((t - 0.12) / (LUNGE_HIT - 0.12)).powi(2),
                    t => 1.0 - out((t - LUNGE_HIT) / 0.28),
                };
                p.x += dx * k;
                p.y += dy * k;
                p.s *= 1.0 + 0.12 * (t / 0.55 * std::f32::consts::PI).sin();
            }
            Some((Kick::Shake, t)) => p.x += (t * 52.0).sin() * 5.0 * (1.0 - t / 0.24),
            None => {}
        }
        if self.pop < 0.5 { p.s *= 1.0 + 0.18 * (self.pop / 0.1).min(1.0) * (-self.pop * 7.0).exp() * (1.0 + 0.4 * (self.pop * 22.0).cos()) }
        p
    }
}

/// The look of a burst.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spark { Dust, Ember, Gold, Light, Heal, Shadow, Water, Ash, Blood }

impl Spark {
    /// Colour, speed, pull downwards, life in seconds.
    fn look(self) -> ([f32; 3], f32, f32, f32) {
        match self {
            Spark::Dust => ([0.80, 0.66, 0.45], 110.0, 130.0, 0.6),
            Spark::Ember => ([1.0, 0.45, 0.13], 150.0, -30.0, 0.8),
            Spark::Gold => ([1.0, 0.82, 0.42], 120.0, 60.0, 0.8),
            Spark::Light => ([1.0, 0.95, 0.75], 130.0, 0.0, 0.7),
            Spark::Heal => ([0.55, 1.0, 0.6], 60.0, -90.0, 0.9),
            Spark::Shadow => ([0.58, 0.36, 0.86], 90.0, -20.0, 0.9),
            Spark::Water => ([0.45, 0.75, 1.0], 130.0, 170.0, 0.7),
            Spark::Ash => ([0.45, 0.42, 0.40], 55.0, -35.0, 1.1),
            Spark::Blood => ([0.75, 0.12, 0.08], 90.0, 200.0, 0.5),
        }
    }
    pub fn color(self) -> [f32; 3] { self.look().0 }
    /// Lit from within: drawn with a halo.
    pub fn glows(self) -> bool { !matches!(self, Spark::Dust | Spark::Ash | Spark::Blood) }
}

#[derive(Clone, Copy, Debug)]
pub struct Particle { pub x: f32, pub y: f32, vx: f32, vy: f32, age: f32, life: f32, size: f32, pub look: Spark }
impl Particle {
    /// How much of it is left, 1 to 0.
    pub fn left(&self) -> f32 { 1.0 - self.age / self.life }
    pub fn radius(&self) -> f32 { self.size * (0.35 + 0.65 * self.left()) }
}

/// More than this is a blur anyway, and slow phones have to keep up.
const MANY: usize = 700;

pub struct Sparks { pub all: Vec<Particle>, seed: u32 }
impl Default for Sparks { fn default() -> Self { Sparks { all: Vec::with_capacity(MANY), seed: 0x9e37_79b9 } } }
impl Sparks {
    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }
    /// `n` sparks from a patch `spread` units wide.
    pub fn burst(&mut self, x: f32, y: f32, look: Spark, n: usize, spread: f32) {
        let (_, speed, _, life) = look.look();
        for _ in 0..n.min(MANY.saturating_sub(self.all.len())) {
            let (a, v) = (self.rnd() * std::f32::consts::TAU, speed * (0.25 + self.rnd()));
            let (px, py) = ((self.rnd() - 0.5) * spread, (self.rnd() - 0.5) * spread);
            let (life, size) = (life * (0.5 + self.rnd() * 0.7), 1.2 + self.rnd() * 2.4);
            self.all.push(Particle { x: x + px, y: y + py, vx: a.cos() * v, vy: a.sin() * v - speed * 0.2, age: 0.0, life, size, look });
        }
    }
    /// Embers drifting up from a line `wide` units long.
    pub fn embers(&mut self, x: f32, y: f32, wide: f32, n: usize) {
        for _ in 0..n.min(MANY.saturating_sub(self.all.len())) {
            let (at, side, up, life, size) = (self.rnd(), self.rnd() - 0.5, self.rnd(), self.rnd(), self.rnd());
            self.all.push(Particle { x: x + at * wide, y, vx: side * 24.0, vy: -60.0 - up * 420.0, age: 0.0, life: 2.0 + life * 3.0, size: 0.5 + size * 0.9, look: Spark::Ember });
        }
    }
    pub fn step(&mut self, dt: f32) {
        let drag = (-1.8 * dt).exp();
        self.all.retain_mut(|p| {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            (p.vx, p.vy) = (p.vx * drag, p.vy * drag + p.look.look().2 * dt);
            p.age < p.life
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 가던_길을_바꿔도_튀지_않고_지금_자리에서_이어_간다() {
        let mut m = Mover::new(Pose::new(0.0, 0.0, 1.0));
        m.glide(Pose::new(100.0, 0.0, 1.0), 0.3, 0.0);
        m.step(0.1);
        let before = m.pose();
        m.glide(Pose::new(0.0, 50.0, 1.0), 0.3, 0.0);
        assert!((m.pose().x - before.x).abs() < 1e-3);
        for _ in 0..30 { m.step(0.02) }
        assert_eq!(m.pose(), Pose::new(0.0, 50.0, 1.0));
    }

    #[test]
    fn 돌진은_대상_가까이_갔다가_제자리로_돌아온다() {
        let mut m = Mover::new(Pose::new(0.0, 0.0, 1.0));
        m.lunge(100.0, 0.0);
        m.step(LUNGE_HIT);
        assert!((m.pose().x - 82.0).abs() < 1.0);
        m.step(0.4);
        assert!(!m.lunging());
        assert_eq!(m.pose().x, 0.0);
    }

    #[test]
    fn 불꽃은_정해진_수를_넘지_않고_저절로_사라진다() {
        let mut s = Sparks::default();
        for _ in 0..50 { s.burst(0.0, 0.0, Spark::Gold, 100, 0.0) }
        assert_eq!(s.all.len(), MANY);
        for _ in 0..100 { s.step(0.03) }
        assert!(s.all.is_empty());
    }
}
