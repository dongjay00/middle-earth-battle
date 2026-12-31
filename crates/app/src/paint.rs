//! Puts sprites on a frame, baking the ones that are missing.
use crate::assets::fonts;
use crate::sprites::{Key, Label, Sprites};
use meb_domain::CardId;
use meb_render::{Frame, Tf};

pub struct Canvas<'a> { pub f: &'a mut Frame, pub s: &'a mut Sprites }

impl Canvas<'_> {
    pub fn put(&mut self, k: &Key, t: Tf, o: f32) { if o > 0.003 && self.s.ready(k) { self.f.draw(self.s.get(k), t, o) } }
    /// Colours a white sprite.
    pub fn tint(&mut self, k: &Key, t: Tf, [r, g, b]: [f32; 3], o: f32) { self.f.tint(self.s.get(k), t, [r * o, g * o, b * o, o]) }
    /// Adds light.
    pub fn glow(&mut self, k: &Key, t: Tf, c: [f32; 3], o: f32) { self.f.glow(self.s.get(k), t, c, o) }
    pub fn rect(&mut self, r: [f32; 4], [cr, cg, cb, a]: [f32; 4]) { self.f.rect(self.s.get(&Key::Plain), r, [cr * a, cg * a, cb * a, a]) }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, [cr, cg, cb, o]: [f32; 4]) { self.f.line(self.s.get(&Key::Plain), a, b, w, [cr * o, cg * o, cb * o, o]) }

    pub fn label(&mut self, l: Label, x: f32, y: f32) { self.put(&Key::Label(l), Tf::at(x, y), 1.0) }
    pub fn label_with(&mut self, l: Label, x: f32, y: f32, o: f32) { self.put(&Key::Label(l), Tf::at(x, y), o) }
    pub fn put_label(&mut self, l: Label, t: Tf, o: f32) { self.put(&Key::Label(l), t, o) }

    pub fn number(&mut self, n: i32, x: f32, y: f32, size: f32, c: [f32; 3], o: f32) { self.digits(&n.to_string(), x, y, size, c, o) }
    /// Digits and - + /, centred on x, y.
    pub fn digits(&mut self, s: &str, x: f32, y: f32, size: f32, c: [f32; 3], o: f32) {
        let mut buf = [0; 4];
        let mut wide = |ch: char| fonts().number.width(ch.encode_utf8(&mut buf), size, 0.0);
        let mut at = x - s.chars().map(&mut wide).sum::<f32>() / 2.0;
        for ch in s.chars() {
            let w = wide(ch);
            self.tint(&Key::Digit(ch), Tf::at(at + w / 2.0, y).scale(size), c, o);
            at += w;
        }
    }

    /// A card with its cost, which is coloured when it differs from what is printed.
    pub fn card(&mut self, id: CardId, cost: Option<i32>, t: Tf, o: f32) {
        // a picture shrunk by more than half would lose its letters
        let small = self.s.layout().desk && t.s < 0.56;
        self.put(&if small { Key::Small(id) } else { Key::Card(id) }, t, o);
        let printed = id.def().cost;
        let cost = cost.unwrap_or(printed);
        let c = if cost < printed { [0.62, 1.0, 0.67] } else if cost > printed { [1.0, 0.67, 0.62] } else { [1.0; 3] };
        if t.squash > 0.5 { let (x, y) = t.point(-59.0 * t.squash, -87.5); self.number(cost, x, y, 18.0 * t.s, c, o) }
    }

    /// A card in a list, baked smaller and shown once it is done.
    pub fn small_card(&mut self, id: CardId, t: Tf, o: f32) {
        let k = Key::Small(id);
        if !self.s.ready(&k) { return self.tint(&Key::Fill(crate::sprites::Shape::Card), t, [0.24, 0.15, 0.07], 0.35 * o) }
        self.put(&k, t, o);
        let (x, y) = t.point(-59.0, -87.5);
        self.number(id.def().cost, x, y, 18.0 * t.s, [1.0; 3], o);
    }

    pub fn clip(&mut self, from: usize, r: [f32; 4]) { self.f.clip(from, r) }

    /// Everything drawn from here on can be moved together with [`Self::shift`].
    pub fn mark(&self) -> usize { self.f.quads.len() }
    pub fn shift(&mut self, from: usize, dx: f32, dy: f32) { if dx.abs() + dy.abs() > 0.02 { self.f.shift(from, dx, dy) } }
}
