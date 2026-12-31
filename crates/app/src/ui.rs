//! A page of the menus: what to paint and what can be pressed, laid out together so that the two cannot disagree.
use crate::layout::{H, Layout, Rect, inside};
use crate::paint::Canvas;
use crate::sprites::{Face, Key, Label, Skin, boxed, label};
use meb_domain::{CardId, Faction};
use meb_render::Tf;

pub const INK: u32 = 0x2a1c0cff;
pub const INK2: u32 = 0x5b4322ff;
pub const GOLD: u32 = 0xf3d98bff;
pub const PALE: u32 = 0xc9b48aff;
pub fn plain(text: impl Into<String>, size: f32, color: u32) -> Label { label(text, size, color).face(Face::Plain) }

#[derive(Clone, Debug)]
enum Item { Pic(Key, Tf, f32), Tint(Key, Tf, [f32; 3], f32), Rect(Rect, [f32; 4]), Line((f32, f32), (f32, f32), f32, [f32; 4]), Card(CardId, Tf, f32) }

/// Something to press.
#[derive(Clone, Debug)]
pub struct Hit<A> { pub rect: Rect, pub name: String, pub act: A, pub long: Option<A> }

/// A part that scrolls, with the length of what is in it.
#[derive(Clone, Copy, Debug)]
pub struct Area { pub id: u8, pub rect: Rect, pub across: bool, pub length: f32 }
impl Area { pub fn max(&self) -> f32 { (self.length - self.rect[if self.across { 2 } else { 3 }]).max(0.0) } }

#[derive(Clone, Debug)]
pub struct Page<A> {
    items: Vec<(Item, Option<Rect>)>,
    pub hits: Vec<Hit<A>>,
    pub areas: Vec<Area>,
    pub texts: Vec<String>,
    /// Where the finger is down, for buttons to give way under it.
    pub down: Option<(f32, f32)>,
    clip: Option<Rect>,
}
impl<A> Default for Page<A> { fn default() -> Self { Page { items: Vec::new(), hits: Vec::new(), areas: Vec::new(), texts: Vec::new(), down: None, clip: None } } }

#[derive(Clone, Copy, PartialEq)]
pub enum Style { Gold, Tab, Leather }

fn overlap(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a[0].max(b[0]), a[1].max(b[1]));
    [x, y, ((a[0] + a[2]).min(b[0] + b[2]) - x).max(0.0), ((a[1] + a[3]).min(b[1] + b[3]) - y).max(0.0)]
}

impl<A: Clone> Page<A> {
    fn item(&mut self, i: Item) { self.items.push((i, self.clip)) }
    pub fn pic(&mut self, k: Key, t: Tf, o: f32) { self.item(Item::Pic(k, t, o)) }
    pub fn tint(&mut self, k: Key, t: Tf, c: [f32; 3], o: f32) { self.item(Item::Tint(k, t, c, o)) }
    pub fn rect(&mut self, r: Rect, c: [f32; 4]) { self.item(Item::Rect(r, c)) }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, c: [f32; 4]) { self.item(Item::Line(a, b, w, c)) }
    pub fn card(&mut self, c: CardId, x: f32, y: f32, s: f32, o: f32) { self.item(Item::Card(c, Tf::at(x, y).scale(s), o)) }
    pub fn text(&mut self, l: Label, x: f32, y: f32) { self.texts.push(l.text().into()); self.item(Item::Pic(Key::Label(l), Tf::at(x, y), 1.0)) }
    pub fn boxed(&mut self, s: Skin, [x, y, w, h]: Rect) { self.item(Item::Pic(boxed(s, w, h), Tf::at(x, y), 1.0)) }
    /// Show only a part of a label.
    pub fn text_within(&mut self, l: Label, x: f32, y: f32, part: Rect) {
        let was = self.clip;
        self.clip = Some(was.map_or(part, |c| overlap(c, part)));
        self.item(Item::Pic(Key::Label(l), Tf::at(x, y), 1.0));
        self.clip = was;
    }

    pub fn hit(&mut self, rect: Rect, name: impl Into<String>, act: A) { self.hit_or(rect, name, act, None) }
    pub fn hit_or(&mut self, rect: Rect, name: impl Into<String>, act: A, long: Option<A>) {
        let rect = self.clip.map_or(rect, |c| overlap(c, rect));
        if rect[2] > 1.0 && rect[3] > 1.0 { self.hits.push(Hit { rect, name: name.into(), act, long }) }
    }
    fn give(&self, r: Rect) -> f32 { if self.down.is_some_and(|(x, y)| inside(r, x, y)) && self.clip.is_none_or(|c| self.down.is_some_and(|(x, y)| inside(c, x, y))) { 1.5 } else { 0.0 } }

    pub fn button(&mut self, r: Rect, name: &str, style: Style, act: A) {
        let [x, y, w, h] = r;
        let y = y + self.give(r);
        let size = (h * 0.42).min(15.0);
        let (skin, l) = match style {
            Style::Gold => (Skin::Gold, label(name, size, 0x2a1606ff).spacing(1.5)),
            Style::Tab => (Skin::Tab, label(name, size, INK)),
            Style::Leather => (Skin::Leather, label(name, size, GOLD).spacing(1.0)),
        };
        self.boxed(skin, [x, y, w, h]);
        self.text(l, x + w / 2.0, y + h / 2.0);
        self.hit(r, name, act);
    }

    /// A groove of choices, wrapped to the width. Returns its height.
    pub fn seg(&mut self, x: f32, y: f32, width: f32, size: f32, items: impl IntoIterator<Item = (String, bool, A)>) -> f32 {
        let (pad, h) = (size * 0.75, size * 2.1);
        let mut rows: Vec<(f32, Vec<(String, bool, A, f32)>)> = vec![(0.0, Vec::new())];
        for (name, on, act) in items {
            let w = (label(&name, size, INK).wide() + pad * 2.0).round();
            if rows.last().is_some_and(|r| r.0 + w > width && !r.1.is_empty()) { rows.push((0.0, Vec::new())) }
            let r = rows.last_mut().expect("never empty");
            r.0 += w;
            r.1.push((name, on, act, w));
        }
        let n = rows.len() as f32;
        for (i, (w, cells)) in rows.into_iter().enumerate() {
            let y = y + i as f32 * (h + 4.0);
            self.boxed(Skin::Groove, [x, y, w, h]);
            let mut at = x;
            for (name, on, act, w) in cells {
                if on { self.boxed(Skin::Raised, [at, y, w, h]) }
                self.text(label(&name, size, if on { GOLD } else { INK }), at + w / 2.0, y + h / 2.0);
                self.hit([at, y, w, h], name, act);
                at += w;
            }
        }
        n * (h + 4.0) - 4.0
    }

    pub fn heading(&mut self, text: &str, x: f32, y: f32, w: f32) {
        let l = label(text, 11.5, INK2).left().spacing(1.5);
        let from = x + l.wide() + 9.0;
        self.text(l, x, y);
        self.rect([from, y, (x + w - from).max(0.0), 0.8], [0.42, 0.27, 0.07, 0.4]);
    }

    /// The parchment sheet with a title and the way back. Returns the space left on it.
    pub fn sheet(&mut self, l: &Layout, title: &str, sub: &str, back: A) -> Rect {
        self.pic(Key::Sheet, Tf::at(0.0, 0.0), 1.0);
        let [x, y, w, h] = sheet(l);
        self.button([x + 14.0, y + 11.0, 72.0, 25.0], "‹ 돌아가기", Style::Tab, back);
        let t = label(title, 20.0, INK).left().spacing(2.0);
        let end = x + 100.0 + t.wide();
        self.text(t, x + 100.0, y + 23.0);
        if end + 14.0 + plain(sub, 10.5, INK2).wide() < x + w - 14.0 { self.text(plain(sub, 10.5, INK2).left(), end + 14.0, y + 26.0) }
        [x + 14.0, y + 44.0, w - 28.0, h - 52.0]
    }

    /// `f` lays out the contents, given where they start, and returns where they end.
    pub fn scroll(&mut self, id: u8, rect: Rect, across: bool, at: f32, f: impl FnOnce(&mut Self, f32) -> f32) {
        let start = rect[if across { 0 } else { 1 }] - at;
        let was = self.clip.replace(rect);
        let end = f(self, start);
        self.clip = was;
        let a = Area { id, rect, across, length: end - start };
        if a.max() > 0.0 {
            let (size, k) = (rect[if across { 2 } else { 3 }], at / a.max());
            let bar = (size * size / a.length).max(16.0);
            let from = (size - bar) * k.clamp(0.0, 1.0);
            let r = if across { [rect[0] + from, rect[1] + rect[3] - 2.0, bar, 2.0] } else { [rect[0] + rect[2] - 2.0, rect[1] + from, 2.0, bar] };
            self.rect(r, [0.35, 0.22, 0.08, 0.45]);
        }
        self.areas.push(a);
    }
    /// Worth laying out? Long lists skip what is scrolled away.
    pub fn sees(&self, r: Rect) -> bool { self.clip.is_none_or(|c| { let o = overlap(c, r); o[2] > 0.0 && o[3] > 0.0 }) }

    /// Darken everything so far and take it out of reach.
    pub fn cover(&mut self, l: &Layout, dark: f32, close: A) {
        self.hits.clear();
        self.areas.clear();
        self.rect([0.0, 0.0, l.w, H], [0.0, 0.0, 0.0, dark]);
        self.hit([0.0, 0.0, l.w, H], "닫기", close);
    }

    pub fn draw(&self, c: &mut Canvas) {
        for (i, clip) in &self.items {
            let from = c.mark();
            match i {
                Item::Pic(k, t, o) => c.put(k, *t, *o),
                Item::Tint(k, t, rgb, o) => c.tint(k, *t, *rgb, *o),
                Item::Rect(r, rgba) => c.rect(*r, *rgba),
                Item::Line(a, b, w, rgba) => c.line(*a, *b, *w, *rgba),
                Item::Card(id, t, o) => c.small_card(*id, *t, *o),
            }
            if let Some(r) = clip { c.clip(from, *r) }
        }
    }
    /// The topmost thing under a point.
    pub fn under(&self, x: f32, y: f32) -> Option<&Hit<A>> { self.hits.iter().rev().find(|h| inside(h.rect, x, y)) }
}

pub fn sheet(l: &Layout) -> Rect { let (a, b) = (l.inset[0].max(10.0), l.inset[1].max(10.0)); [a, 8.0, l.w - a - b, H - 16.0] }

/// Enamel of a faction: light and dark.
pub fn enamel(f: Faction) -> (u32, u32) {
    match f {
        Faction::Gondor => (0x2f4a6aff, 0x14202fff), Faction::Elves => (0x3f6434ff, 0x182a14ff), Faction::Mordor => (0x7a1d14ff, 0x2a0705ff),
        Faction::Isengard => (0x4a4d53ff, 0x1a1b1eff), Faction::Dwarves => (0x6a4418ff, 0x2a1806ff), Faction::Shire => (0x55652aff, 0x222a10ff),
        Faction::Neutral | Faction::Shadow => (0x6e4a22ff, 0x2c1a08ff),
    }
}
