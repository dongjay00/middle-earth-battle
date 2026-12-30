//! A deterministic, crowded battle: 7 v 7 units trading blows, full hands, particles, floating numbers, area spells.
//! Same layout as the 1.x app: 400 units tall, width follows the screen.
use crate::cards::{CARDS, asset};
use meb_render::raster::{Bake, Font, Text, circle, decode, rgba, round_rect, svg};
use meb_render::{Atlas, Frame, Sprite, Tf};
use std::collections::HashMap;

pub const H: f32 = 400.0;
const PAD: f32 = 12.0;
const UNIT: f32 = 0.6;
const HAND: f32 = 0.56;
const FOCUS: f32 = 1.12;
const GOLD: [(f32, u32); 5] = [(0.0, 0xfff6cfff), (0.25, 0xf0cf72ff), (0.5, 0xc38f2cff), (0.7, 0xe9c46aff), (1.0, 0x8a5a14ff)];
/// Seconds between two attacks.
const BEAT: f32 = 0.7;

struct Sprites {
    table: Sprite, mat: Sprite, back: Sprite, dot: Sprite, soft: Sprite, white: Sprite, gem: Sprite, end: Sprite, vignette: Sprite,
    unit_shadow: [Sprite; 2], unit_glow: [Sprite; 2], card_shadow: Sprite, card_glow: Sprite, hero_shadow: Sprite,
    units: Vec<Sprite>, cards: Vec<Sprite>, big: Vec<Sprite>, heroes: Vec<Sprite>, powers: Vec<Sprite>,
    digits: HashMap<char, (Sprite, f32)>,
    banner: Sprite,
}

struct Particle { x: f32, y: f32, vx: f32, vy: f32, age: f32, life: f32, size: f32, color: [f32; 3] }
struct Float { x: f32, y: f32, age: f32, n: i32 }

pub struct Scene {
    pub w: f32,
    sp: Sprites,
    parts: Vec<Particle>,
    floats: Vec<Float>,
    hp: [i32; 14],
    t: f32,
    beat: i32,
    hit_done: bool,
    shake: f32,
    flash: f32,
    seed: u32,
    /// Eased height (0..1) of each hand card.
    lift: [f32; 10],
    /// Eased position of each hand card while it is held or gliding home.
    held: [(f32, f32); 10],
    drag: Option<usize>,
    pub pointer: Option<(f32, f32)>,
}

fn ease(t: f32) -> f32 { 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3) }

impl Scene {
    /// Bake every sprite for a surface `w` units wide at `px` pixels per unit.
    pub fn new(w: f32, px: f32, atlas: &mut Atlas) -> Self {
        let sp = bake(w, px, atlas);
        Scene {
            w, sp, parts: Vec::with_capacity(1024), floats: Vec::new(), hp: [30; 14], t: 0.0, beat: -1, hit_done: true,
            shake: 0.0, flash: 0.0, seed: 7, lift: [0.0; 10], held: [(0.0, 0.0); 10], drag: None, pointer: None,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    fn cx(&self) -> f32 { mat_rect(self.w).0 + mat_rect(self.w).2 / 2.0 }

    fn unit_xy(&self, i: usize) -> (f32, f32) {
        let step = ((mat_rect(self.w).2 - 16.0) / 7.0).min(76.0);
        (self.cx() + ((i % 7) as f32 - 3.0) * step, if i < 7 { 236.0 } else { 146.0 })
    }

    fn hand_xy(&self, i: usize) -> (f32, f32, f32) {
        let off = i as f32 - 4.5;
        let step = (self.w * 0.5 / 9.0).min(62.0);
        (self.cx() + 40.0 + off * step, H + 8.0 + off * off * 1.6, off * 3.2)
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, color: [f32; 3], speed: f32) {
        for _ in 0..n {
            let (a, v) = (self.rnd() * 6.283, speed * (0.3 + self.rnd()));
            let (life, size) = (0.35 + self.rnd() * 0.55, 1.5 + self.rnd() * 3.0);
            self.parts.push(Particle { x, y, vx: a.cos() * v, vy: a.sin() * v - 25.0, age: 0.0, life, size, color });
        }
    }

    pub fn press(&mut self, x: f32, y: f32) {
        self.pointer = Some((x, y));
        self.drag = self.hovered();
        if let Some(i) = self.drag {
            let (hx, hy, _) = self.hand_xy(i);
            self.held[i] = (hx, hy);
        }
    }
    pub fn moved(&mut self, x: f32, y: f32) { self.pointer = Some((x, y)) }
    pub fn release(&mut self, touch: bool) {
        self.drag = None;
        if touch { self.pointer = None }
    }

    fn hovered(&self) -> Option<usize> {
        let (x, y) = self.pointer.filter(|p| p.1 > H - 62.0)?;
        (0..10).filter(|&i| (self.hand_xy(i).0 - x).abs() < 42.0 && y <= H)
            .min_by(|&a, &b| (self.hand_xy(a).0 - x).abs().total_cmp(&(self.hand_xy(b).0 - x).abs()))
    }

    /// Advance the show by `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        let beat = (self.t / BEAT) as i32;
        if beat != self.beat { (self.beat, self.hit_done) = (beat, false) }
        let phase = self.t / BEAT - beat as f32;
        if !self.hit_done && phase > 0.42 {
            self.hit_done = true;
            let (_, to) = self.fighters();
            let (x, y) = self.unit_xy(to);
            let n = 1 + (self.rnd() * 6.0) as i32;
            self.hp[to] = if self.hp[to] > n { self.hp[to] - n } else { 30 };
            self.floats.push(Float { x, y, age: 0.0, n });
            self.burst(x, y, 40, [0.95, 0.72, 0.4], 130.0);
            self.shake = 1.0;
            if beat % 4 == 3 {
                // an area spell sweeps one row
                self.flash = 1.0;
                let row = if beat % 8 == 3 { 7 } else { 0 };
                for i in row..row + 7 {
                    let (x, y) = self.unit_xy(i);
                    self.burst(x, y, 24, [1.0, 0.42, 0.12], 170.0);
                    self.floats.push(Float { x, y, age: -0.04 * (i - row) as f32, n: 1 });
                }
            }
        }
        for p in &mut self.parts {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 160.0 * dt;
        }
        self.parts.retain(|p| p.age < p.life);
        for f in &mut self.floats { f.age += dt }
        self.floats.retain(|f| f.age < 1.0);
        self.shake *= (-9.0 * dt).exp();
        self.flash *= (-5.0 * dt).exp();
        let hover = self.drag.or_else(|| self.hovered());
        let k = 1.0 - (-16.0 * dt).exp();
        for i in 0..10 {
            self.lift[i] += ((hover == Some(i)) as i32 as f32 - self.lift[i]) * k;
            let (x, y, _) = self.hand_xy(i);
            match (self.drag, self.pointer) {
                (Some(d), Some(p)) if d == i => self.held[i] = p, // a held card sticks to the finger
                _ => {
                    self.held[i].0 += (x - self.held[i].0) * k;
                    self.held[i].1 += (y - self.held[i].1) * k;
                }
            }
        }
    }

    fn fighters(&self) -> (usize, usize) {
        let b = self.beat.max(0) as usize;
        let (a, d) = ((b * 3) % 7, (b * 5 + 2) % 7);
        if b % 2 == 0 { (a, 7 + d) } else { (7 + a, d) }
    }

    pub fn particles(&self) -> usize { self.parts.len() }

    pub fn draw(&self, f: &mut Frame, stats: &str) {
        let s = &self.sp;
        let (w, cx) = (self.w, self.cx());
        let sh = self.shake * 3.0 * (self.t * 70.0).sin();
        f.quads.clear();
        f.draw(&s.table, Tf::at(0.0, 0.0), 1.0);
        f.draw(&s.mat, Tf::at(sh, sh * 0.6), 1.0);
        for (p, y) in [288.0, 96.0].into_iter().enumerate() {
            for i in 0..4 { f.draw(&s.back, Tf::at(w - 56.0 + i as f32 * 1.4, y + i as f32 * 1.4).scale(0.29), 1.0) }
            self.number(f, 21 + p as i32, w - 90.0, y + 26.0, 11.0, [1.0; 4]);
        }
        for (p, y) in [318.0, 50.0].into_iter().enumerate() {
            f.draw(&s.hero_shadow, Tf::at(cx, y).scale(0.5), 1.0);
            f.draw(&s.heroes[p], Tf::at(cx, y).scale(0.5), 1.0);
            f.draw(&s.powers[p], Tf::at(cx + 74.0, y + 2.0).scale(0.52), 1.0);
        }
        for i in 0..10 {
            let on = i < 8;
            f.draw(&s.gem, Tf::at(26.0 + i as f32 * 19.0, 386.0).scale(0.8), if on { 1.0 } else { 0.25 });
            f.draw(&s.gem, Tf::at(w - 236.0 + i as f32 * 19.0, 22.0).scale(0.8), if on { 1.0 } else { 0.25 });
        }
        f.draw(&s.end, Tf::at(w - 58.0, 192.0), 1.0);
        for i in 0..10 {
            let off = i as f32 - 4.5;
            f.draw(&s.back, Tf::at(150.0 + off * 22.0 + 60.0, -8.0 + off.abs() * 0.8).scale(0.36).rot(180.0 - off * 4.0), 1.0);
        }

        // units; the attacker is drawn last so it passes over the others
        let (from, to) = self.fighters();
        let phase = self.t / BEAT - self.beat as f32;
        let pulse = 0.65 + 0.35 * (self.t * 4.0).sin();
        for i in (0..14).filter(|&i| i != from).chain([from]) {
            let (mut x, mut y) = self.unit_xy(i);
            let mut sc = UNIT;
            if i == from {
                let (tx, ty) = self.unit_xy(to);
                let k = match phase {
                    p if p < 0.22 => -0.08 * ease(p / 0.22),
                    p if p < 0.42 => -0.08 + 0.9 * ((p - 0.22) / 0.2).powi(2),
                    p => 0.82 * (1.0 - ease((p - 0.42) / 0.5)),
                };
                x += (tx - x) * k;
                y += (ty - y) * k;
                sc *= 1.0 + 0.12 * (phase * 3.14).sin();
            } else if i == to && phase > 0.42 {
                x += (phase * 60.0).sin() * 4.0 * (1.0 - phase);
            }
            let guard = CARDS[i].guard as usize;
            let t = Tf::at(x + sh, y + sh * 0.6).scale(sc);
            f.draw(&s.unit_shadow[guard], t, 1.0);
            if i < 7 { f.draw(&s.unit_glow[guard], t, pulse) }
            f.draw(&s.units[i], t, 1.0);
            let (ax, ay) = t.point(-44.0, 56.5);
            self.number(f, CARDS[i].atk, ax, ay, 17.0 * sc, [1.0; 4]);
            let (hx, hy) = t.point(44.0, 53.0);
            let hurt = if self.hp[i] < 30 { [1.0, 0.6, 0.53, 1.0] } else { [1.0; 4] };
            self.number(f, self.hp[i], hx, hy, 17.0 * sc, hurt);
        }

        // hand
        let hot = self.drag.or_else(|| self.hovered());
        for i in (0..10).filter(|&i| Some(i) != hot).chain(hot) {
            let (_, _, r) = self.hand_xy(i);
            let (x, y) = if self.held[i] == (0.0, 0.0) { let q = self.hand_xy(i); (q.0, q.1) } else { self.held[i] };
            let k = self.lift[i];
            let up = if self.drag == Some(i) { 0.0 } else { k };
            let sway = (self.t * 1.3 + i as f32).sin() * 0.8;
            let t = Tf::at(x, y + (H - 132.0 - y) * up + sway).scale(HAND + (FOCUS - HAND) * k).rot(r * (1.0 - k));
            f.draw(&s.card_shadow, t, 1.0);
            f.draw(&s.card_glow, t, pulse);
            f.draw(if k > 0.05 { &s.big[i] } else { &s.cards[i] }, t, 1.0);
        }

        for p in &self.parts {
            let k = 1.0 - p.age / p.life;
            f.glow(&s.soft, Tf::at(p.x, p.y).scale(p.size * 2.6), p.color, 0.45 * k);
            f.tint(&s.dot, Tf::at(p.x, p.y).scale(p.size * (0.4 + 0.6 * k)), [p.color[0] * k, p.color[1] * k, p.color[2] * k, k]);
        }
        if self.flash > 0.01 {
            f.glow(&s.vignette, Tf::at(w / 2.0, 200.0).scale(w * 0.7), [1.0, 0.45, 0.15], self.flash * 0.45);
        }
        for q in self.floats.iter().filter(|q| q.age >= 0.0) {
            let k = if q.age < 0.7 { 1.0 } else { (1.0 - q.age) / 0.3 };
            let size = 30.0 * if q.age < 0.15 { 0.6 + q.age * 4.0 } else { 1.2 - q.age * 0.2 };
            self.text(f, &format!("-{}", q.n), q.x, q.y - 38.0 * ease(q.age), size, [k, 0.45 * k, 0.35 * k, k]);
        }
        let loop_t = self.t % 6.0;
        if loop_t < 1.2 {
            let a = (loop_t * 5.0).min((1.2 - loop_t) * 5.0).clamp(0.0, 1.0);
            f.draw(&s.banner, Tf::at(cx, 191.0).scale(0.9 + 0.1 * ease(loop_t * 4.0)), a);
        }
        if !stats.is_empty() {
            f.tint(&s.white, Tf { x: 4.0, y: 4.0, s: 1.0, r: 0.0 }, [0.0, 0.0, 0.0, 0.6]);
            self.text(f, stats, 92.0, 13.0, 11.0, [1.0; 4]);
        }
    }

    fn number(&self, f: &mut Frame, n: i32, x: f32, y: f32, size: f32, c: [f32; 4]) {
        let (mut buf, mut k, mut v) = ([0u8; 4], 4, n.clamp(0, 9999));
        loop { k -= 1; buf[k] = b'0' + (v % 10) as u8; v /= 10; if v == 0 || k == 0 { break } }
        self.text(f, std::str::from_utf8(&buf[k..]).unwrap(), x, y, size, c);
    }

    /// Text from the baked characters (digits and a few letters), centred on x, y.
    fn text(&self, f: &mut Frame, s: &str, x: f32, y: f32, size: f32, c: [f32; 4]) {
        let adv = |c: char| self.sp.digits.get(&c).map_or(0.3, |d| d.1);
        let mut at = x - s.chars().map(adv).sum::<f32>() * size / 2.0;
        for ch in s.chars() {
            let a = adv(ch) * size;
            if let Some((sp, _)) = self.sp.digits.get(&ch) { f.tint(sp, Tf::at(at + a / 2.0, y).scale(size), c) }
            at += a;
        }
    }
}

fn mat_rect(w: f32) -> (f32, f32, f32, f32) { (30.0, 100.0, w - 148.0, 182.0) }

fn bake(w: f32, px: f32, at: &mut Atlas) -> Sprites {
    let bold = Font::new(asset!("fonts/NanumMyeongjo-ExtraBold.ttf"));
    let latin = Font::new(asset!("fonts/Cinzel.ttf"));
    let mut images: HashMap<*const u8, tiny::Pixmap> = HashMap::new();
    let mut img = |b: &'static [u8]| images.entry(b.as_ptr()).or_insert_with(|| decode(b)).clone();
    let mut put = |b: &Bake| at.add(&b.pm, b.rect);
    let arch = svg("M8 132V48C8 22 30 8 56 8C82 8 104 22 104 48V132Z");
    let shield = svg("M7 9H105V66C105 101 84 121 56 133C28 121 7 101 7 66Z");
    // sprites are centred on their origin
    let centred = |mut b: Bake, w: f32, h: f32| { b.rect[0] -= w / 2.0; b.rect[1] -= h / 2.0; b };

    let mut table = Bake::new(0.0, 0.0, w, H, (1600.0 / w).min(px));
    let ti = img(asset!("tex/table.jpg"));
    let k = (w / ti.width() as f32).max(H / ti.height() as f32);
    let (tw, th) = (ti.width() as f32 * k, ti.height() as f32 * k);
    table.image(&ti, (w - tw) / 2.0, (H - th) / 2.0, tw, th, 1.0, None);
    table.fill_gradient(&round_rect(0.0, 0.0, w, H, 0.1), (0.0, 0.0), (0.0, H), &[(0.0, 0x66), (0.25, 0), (0.75, 0), (1.0, 0x77)]);

    let (mx, my, mw, mh) = mat_rect(w);
    let area = |d| Bake::new(mx - 40.0, my - 30.0, mw + 80.0, mh + 80.0, d);
    let rr = round_rect(mx, my, mw, mh, 12.0);
    let mut mat = area(px);
    mat.fill(&round_rect(mx, my + 10.0, mw, mh, 12.0), rgba(0x000000dd)).blur(8.0);
    mat.image(&img(asset!("tex/mat.jpg")), mx, my, mw, mh, 1.0, Some(&rr));
    let mut inner = area(px);
    inner.stroke(&rr, rgba(0x3a22088c), 14.0).blur(5.0).clip(&rr);
    mat.over(&inner);
    let ink = rgba(0x5a3a1480);
    mat.stroke(&round_rect(mx + 9.0, my + 9.0, mw - 18.0, mh - 18.0, 8.0), ink, 0.9);
    mat.stroke(&round_rect(mx + 13.0, my + 13.0, mw - 26.0, mh - 26.0, 6.0), rgba(0x5a3a1459), 0.5);
    for (b, y) in [(asset!("ui/emblem_mordor.webp") as &[u8], 146.0), (asset!("ui/emblem_gondor.webp"), 236.0)] {
        mat.image(&img(b), mx + mw / 2.0 - 52.0, y - 52.0, 104.0, 104.0, 0.09, None);
    }
    mat.stroke(&round_rect(mx - 3.0, my - 3.0, mw + 6.0, mh + 6.0, 14.0), rgba(0x1a0d05ff), 3.0);
    mat.stroke_gradient(&round_rect(mx - 0.5, my - 0.5, mw + 1.0, mh + 1.0, 12.0), 2.4, (0.0, my), (0.0, my + mh), &GOLD);

    // units
    let ud = px * UNIT * 1.05;
    let ubox = || Bake::new(-24.0, -24.0, 160.0, 188.0, ud);
    let unit_shadow = [&arch, &shield].map(|p| {
        let mut b = ubox();
        b.fill(p, rgba(0x000000c0)).blur(5.0);
        b.rect[1] += 7.0;
        put(&centred(b, 112.0, 140.0))
    });
    let unit_glow = [&arch, &shield].map(|p| {
        let mut b = ubox();
        b.stroke(p, rgba(0x7dff8ae6), 9.0).blur(5.5);
        put(&centred(b, 112.0, 140.0))
    });
    let units = CARDS[..14].iter().map(|c| {
        let mut b = Bake::new(-PAD, -PAD, 112.0 + PAD * 2.0, 140.0 + PAD * 2.0, ud);
        b.art(&img(c.art), [0.0, 0.0, 112.0, 140.0], (0.5, 0.3), c.mono, if c.guard { &shield } else { &arch });
        b.image(&img(c.token), -PAD, -PAD, 112.0 + PAD * 2.0, 140.0 + PAD * 2.0, 1.0, None);
        put(&centred(b, 112.0, 140.0))
    }).collect();

    // cards: a small bake for the hand and a sharp one for the raised card
    let hand: Vec<usize> = (14..20).chain([0, 1, 2, 3]).collect();
    let window = |kind: &str| svg(match kind {
        "unit" => "M15 113V50C15 25 42 13 75 13C108 13 135 25 135 50V113Z",
        "spell" => "M27 13H123Q124 24 135 25V101Q124 102 123 113H27Q26 102 15 101V25Q26 24 27 13Z",
        _ => "M15 63C15 32 42 13 75 13C108 13 135 32 135 63C135 94 108 113 75 113C42 113 15 94 15 63Z",
    });
    let mut face = |i: usize, d: f32| {
        let c = &CARDS[i];
        let mut b = Bake::new(-PAD, -PAD, 150.0 + PAD * 2.0, 210.0 + PAD * 2.0, d);
        let full = [-PAD, -PAD, 150.0 + PAD * 2.0, 210.0 + PAD * 2.0];
        b.image(&img(c.vellum), full[0], full[1], full[2], full[3], 1.0, None);
        b.art(&img(c.art), [15.0, 13.0, 120.0, 100.0], (0.5, 0.3), c.mono, &window(c.kind));
        b.image(&img(c.frame), full[0], full[1], full[2], full[3], 1.0, None);
        let size = match c.name.chars().count() { 10.. => 10.0, 8.. => 11.0, _ => 12.5 };
        b.text(&bold, &Text::new(c.name, 75.0, 121.0, 134.0, size, 0xf6e8c2ff).stroke(0x000000aa, 1.8).spacing(0.5));
        b.text(&bold, &Text::new(c.text, 75.0, 166.0, 118.0, 9.4, 0x241608ff));
        b.text(&bold, &Text::new(c.plaque, 75.0, 200.5, 60.0, 7.2, 0xe8d6a8ff).spacing(1.0));
        let mut num = |n: i32, x: f32, y: f32, s: f32| { b.text(&latin, &Text::new(&n.to_string(), x, y, 60.0, s, 0xffffffff).stroke(0x000000ff, s * 0.18)); };
        num(c.cost, 16.0, 17.5, 18.0);
        if c.kind == "unit" { num(c.atk, 16.0, 194.5, 17.0); num(c.hp, 134.0, 192.0, 17.0) }
        if c.kind == "location" { num(c.hp, 134.0, 194.5, 15.0) }
        centred(b, 150.0, 210.0)
    };
    let cards = hand.iter().map(|&i| put(&face(i, px * HAND * 1.05))).collect();
    let big = hand.iter().map(|&i| put(&face(i, (px * FOCUS).min(4.0)))).collect();
    let mut b = Bake::new(-20.0, -16.0, 190.0, 254.0, px * 0.3);
    b.fill(&round_rect(4.0, 11.0, 142.0, 204.0, 10.0), rgba(0x000000cc)).blur(4.5);
    let card_shadow = put(&centred(b, 150.0, 210.0));
    let mut b = Bake::new(-24.0, -24.0, 198.0, 258.0, px * 0.3);
    b.stroke(&round_rect(-2.0, -2.0, 154.0, 214.0, 13.0), rgba(0x7dff8ae0), 7.0).blur(4.5);
    let card_glow = put(&centred(b, 150.0, 210.0));
    let mut b = Bake::new(-PAD, -PAD, 174.0, 234.0, px * 0.4);
    b.image(&img(asset!("ui/card_back.webp")), -PAD, -PAD, 174.0, 234.0, 1.0, None);
    let back = put(&centred(b, 150.0, 210.0));

    // heroes and powers
    let mut b = Bake::new(-20.0, -14.0, 210.0, 214.0, px * 0.3);
    b.fill(&circle(85.0, 92.0, 76.0), rgba(0x000000b3)).blur(6.0);
    let hero_shadow = put(&centred(b, 170.0, 170.0));
    let heroes = [
        (asset!("art/hero_aragorn.jpg") as &[u8], asset!("ui/hero_gondor_me.webp") as &[u8], "아라곤", 10.0),
        (asset!("art/hero_witchking.jpg"), asset!("ui/hero_mordor_foe.webp"), "앙마르의 마술사왕", 160.0),
    ].map(|(art, frame, name, y)| {
        let mut b = Bake::new(-PAD, -PAD, 194.0, 194.0, px * 0.5);
        b.art(&img(art), [17.0, 17.0, 136.0, 136.0], (0.5, 0.25), false, &circle(85.0, 85.0, 68.0));
        b.image(&img(frame), -PAD, -PAD, 194.0, 194.0, 1.0, None);
        b.text(&bold, &Text::new(name, 85.0, y, 140.0, 13.0, 0xf6e8c2ff).stroke(0x000000aa, 2.2).spacing(0.6));
        b.text(&latin, &Text::new("30", 150.0, 135.0, 60.0, 22.0, 0xffffffff).stroke(0x000000ff, 4.0));
        put(&centred(b, 170.0, 170.0))
    }).into();
    let powers = [asset!("ui/power_gondor.webp") as &[u8], asset!("ui/power_mordor.webp")].map(|fr| {
        let mut b = Bake::new(-PAD, -PAD, 102.0, 102.0, px * 0.52);
        b.fill_radial(&circle(39.0, 39.0, 31.0), (33.0, 30.0), 40.0, &[(0.0, 0x6b4a22ff), (1.0, 0x1a0e04ff)]);
        b.image(&img(fr), -PAD, -PAD, 102.0, 102.0, 1.0, None);
        put(&centred(b, 78.0, 78.0))
    }).into();

    // small pieces
    let mut b = Bake::new(-22.0, -22.0, 44.0, 44.0, px);
    b.fill(&circle(0.0, 0.0, 9.0), rgba(0x7fc3ff99)).blur(4.0);
    b.fill_radial(&svg("M0 -10L2 -4.6L7 -7L4.6 -2L10 0L4.6 2L7 7L2 4.6L0 10L-2 4.6L-7 7L-4.6 2L-10 0L-4.6 -2L-7 -7L-2 -4.6Z"), (-2.0, -3.0), 12.0,
        &[(0.0, 0xffffffff), (0.3, 0xbfe3ffff), (0.65, 0x2f6fb5ff), (1.0, 0x0f2a4dff)]);
    let gem = put(&b);
    let mut b = Bake::new(-56.0, -28.0, 112.0, 60.0, px);
    let plate = round_rect(-48.0, -20.0, 96.0, 40.0, 7.0);
    b.fill(&round_rect(-48.0, -16.0, 96.0, 40.0, 7.0), rgba(0x000000cc)).blur(2.5);
    b.fill_gradient(&plate, (0.0, -20.0), (0.0, 20.0), &[(0.0, 0x4a2c14ff), (0.5, 0x24140aff), (1.0, 0x140a04ff)]);
    b.stroke_gradient(&plate, 1.6, (0.0, -20.0), (0.0, 20.0), &GOLD);
    b.text(&bold, &Text::new("턴 종료", 0.0, 0.0, 90.0, 14.0, 0xf3d98bff).stroke(0x000000ff, 2.4));
    let end = put(&b);
    let mut b = Bake::new(-220.0, -40.0, 440.0, 80.0, px);
    b.text(&bold, &Text::new("당신의 차례", 0.0, 4.0, 430.0, 44.0, 0x000000ff).stroke(0x000000ff, 6.0)).blur(3.0);
    b.text(&bold, &Text::new("당신의 차례", 0.0, 0.0, 430.0, 44.0, 0xf3d98bff).stroke(0x3a2208ff, 5.0));
    let banner = put(&b);
    let mut b = Bake::new(-1.0, -1.0, 2.0, 2.0, 32.0);
    b.fill(&circle(0.0, 0.0, 0.95), rgba(0xffffffff));
    let dot = put(&b);
    let radial = |d: f32| {
        let mut b = Bake::new(-1.0, -1.0, 2.0, 2.0, d);
        b.fill_radial(&circle(0.0, 0.0, 1.0), (0.0, 0.0), 1.0, &[(0.0, 0xffffffff), (0.4, 0xffffff66), (1.0, 0xffffff00)]);
        b
    };
    let (soft, vignette) = (put(&radial(32.0)), put(&radial(128.0)));
    let mut b = Bake::new(0.0, 0.0, 176.0, 18.0, 1.0);
    b.fill(&round_rect(0.0, 0.0, 176.0, 18.0, 4.0), rgba(0xffffffff));
    let white = put(&b);
    let digits = "0123456789-fpsmaxcu ".chars().map(|c| {
        let mut b = Bake::new(-0.7, -0.7, 1.4, 1.4, px * 24.0);
        let s = c.to_string();
        if c != ' ' { b.text(&latin, &Text::new(&s, 0.0, 0.0, 9.0, 1.0, 0xffffffff).stroke(0x000000ff, 0.2)); }
        (c, (put(&b), latin.width(&s, 1.0, 0.0)))
    }).collect();

    Sprites { table: put(&table), mat: put(&mat), back, dot, soft, white, gem, end, vignette, unit_shadow, unit_glow, card_shadow, card_glow,
        hero_shadow, units, cards, big, heroes, powers, digits, banner }
}

use meb_render::raster::tiny;
