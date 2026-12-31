//! Every picture on screen, baked the first time it is needed and kept in the atlas.
//!
//! Sprites are drawn in the art's own units (a card is 150 × 210, a unit 112 × 140) with the origin in their middle.
use crate::assets::{self, fonts};
use crate::layout::{H, Layout};
use crate::words::{self, slug};
use meb_domain::{CardDef, CardId, CardKind, Faction, HeroId};
use meb_render::raster::{Bake, Text, circle, decode, rgba, round_rect, svg, union, tiny::{Path, Pixmap}};
use meb_render::{Atlas, Sprite};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Exported frames carry this much margin on every side.
const PAD: f32 = 12.0;
const GOLD: [(f32, u32); 5] = [(0.0, 0xfff6cfff), (0.25, 0xf0cf72ff), (0.55, 0xc38f2cff), (0.7, 0xe9c46aff), (1.0, 0x8a5a14ff)];
const NAME: u32 = 0xf6e8c2ff;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape { Arch, Shield, Hero, Power, Place, Card, End }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skin { Parchment, Dark, Plate, Brown, Gold, Tab, Leather, Groove, Raised, Paper, Slip, Enamel(Faction),
    // for a mouse: 1.x's flat buttons on parchment and on the dark, what is chosen in a row of them, a button of the title page (under the mouse)
    Ghost, Night, Strip, Chosen, Door(bool), Brass, Pane }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face { Plain, Bold, Number }

/// A piece of text. Sizes are in tenths of a unit, so that it can be looked up.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Label { text: String, face: Face, size: u16, width: u16, color: u32, stroke: (u32, u16), spacing: u16, height: u16, left: bool, top: bool, strong: Option<u32> }

pub fn label(text: impl Into<String>, size: f32, color: u32) -> Label {
    Label {
        text: text.into(), face: Face::Bold, size: (size * 10.0).round() as u16, width: 9000, color, stroke: (0, 0), spacing: 0, height: 125,
        left: false, top: false, strong: None,
    }
}
impl Label {
    pub fn face(mut self, f: Face) -> Self { self.face = f; self }
    pub fn width(mut self, w: f32) -> Self { self.width = (w * 10.0) as u16; self }
    pub fn stroke(mut self, c: u32, w: f32) -> Self { self.stroke = (c, (w * 10.0).round() as u16); self }
    pub fn spacing(mut self, s: f32) -> Self { self.spacing = (s * 10.0).round() as u16; self }
    pub fn left(mut self) -> Self { self.left = true; self }
    pub fn top(mut self) -> Self { self.top = true; self }
    pub fn strong(mut self, c: u32) -> Self { self.strong = Some(c); self }
    pub fn line_height(mut self, h: f32) -> Self { self.height = (h * 100.0).round() as u16; self }
    fn font(&self) -> &'static meb_render::raster::Font { match self.face { Face::Plain => &fonts().text, Face::Bold => &fonts().bold, Face::Number => &fonts().number } }
    fn set(&self) -> Text<'_> {
        let mut t = Text::new(&self.text, 0.0, 0.0, self.width as f32 / 10.0, self.size as f32 / 10.0, self.color)
            .spacing(self.spacing as f32 / 10.0).line_height(self.height as f32 / 100.0);
        if self.stroke.1 > 0 { t = t.stroke(self.stroke.0, self.stroke.1 as f32 / 10.0) }
        if self.left { t = t.left() }
        if self.top { t = t.top() }
        if let Some(c) = self.strong { t = t.strong(&fonts().bold, c) }
        t
    }
    pub fn text(&self) -> &str { &self.text }
    pub fn wide(&self) -> f32 { self.set().widest(self.font()) }
    pub fn high(&self) -> f32 { self.set().height(self.font()) }
}

/// The body of the coach's note, for a note `w` wide.
pub fn coach_text(text: &str, w: f32, k: f32) -> Text<'_> { Text::new(text, 0.0, 0.0, w - 22.0 * k, 10.5 * k, 0).line_height(1.38).strong(&fonts().bold, 0) }

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Table,
    Mat([Faction; 2]),
    Card(CardId),
    /// A unit on the board; with the shield frame or without.
    Token(CardId, bool),
    /// true: my side.
    Hero(HeroId, bool),
    /// true: used this turn.
    Power(HeroId, bool),
    Place(CardId),
    Back,
    /// Black, blurred.
    Shade(Shape),
    /// White, to be tinted.
    Glow(Shape),
    Fill(Shape),
    Gem(bool),
    /// true: mine.
    HopeBar(bool),
    End(bool),
    Armor,
    Corruption(u8),
    Counter,
    NoPlace,
    Plain,
    Dot,
    Soft,
    Band,
    Head,
    Box(Skin, u16, u16),
    Digit(char),
    Label(Label),
    // menus
    /// A card for lists.
    Small(CardId),
    /// A picture filling a box: file, width, height, corner radius. Origin at the top left.
    Art(&'static str, u16, u16, u8),
    /// A round portrait.
    Medal(&'static str),
    /// White, to be tinted.
    Emblem(Faction),
    /// The parchment page on the table.
    Sheet,
    /// A deck's banner with a hero on it; the number is the deck's. true: chosen.
    Banner(HeroId, u8, bool),
    /// Wax on the map: open, won, locked, and the ring around the chosen one.
    Seal(u8),
    Rule,
}

impl Key {
    /// Takes long enough to be worth doing behind the scenes.
    fn heavy(&self) -> bool { matches!(self, Key::Small(_) | Key::Art(..) | Key::Banner(..) | Key::Medal(_) | Key::Card(_)) }
}

pub fn boxed(skin: Skin, w: f32, h: f32) -> Key { Key::Box(skin, w.round() as u16, h.round() as u16) }

pub struct Sprites {
    map: HashMap<Key, Sprite>,
    pub atlas: Atlas,
    px: f32,
    l: Layout,
    /// Leave out pictures that take long, and bake them behind the scenes with [`Sprites::work`].
    pub patient: bool,
    wanted: Vec<Key>,
    #[cfg(not(target_arch = "wasm32"))]
    doing: (std::collections::HashSet<Key>, std::sync::mpsc::Sender<(Key, Bake)>, std::sync::mpsc::Receiver<(Key, Bake)>),
}

impl Sprites {
    /// `px`: physical pixels per unit.
    pub fn new(px: f32, l: Layout) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let (send, get) = std::sync::mpsc::channel();
        Sprites {
            map: HashMap::new(), atlas: Atlas::default(), px, l, patient: false, wanted: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            doing: (Default::default(), send, get),
        }
    }

    /// Can this be drawn now? If not, it is put on the list for [`Sprites::work`].
    pub fn ready(&mut self, k: &Key) -> bool {
        if !self.patient || !k.heavy() || self.map.contains_key(k) { return true }
        if !self.wanted.contains(k) { self.wanted.push(k.clone()) }
        false
    }
    /// Files needed for the pictures that were left out.
    pub fn waiting(&self) -> impl Iterator<Item = String> { self.wanted.iter().flat_map(files) }

    /// Take in pictures that are done and start on those that the last frame had to leave out.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn work(&mut self) {
        while let Ok((k, b)) = self.doing.2.try_recv() { self.doing.0.remove(&k); self.keep(k, &b) }
        for k in std::mem::take(&mut self.wanted) {
            if self.doing.0.len() >= 3 { break }
            if !self.doing.0.insert(k.clone()) { continue }
            let (send, px, l) = (self.doing.1.clone(), self.px, self.l.clone());
            // the page may be gone by the time this is done
            std::thread::spawn(move || { let b = bake(&k, px, &l); let _ = send.send((k, b)); });
        }
    }
    /// One picture a frame: the web build has a single thread.
    #[cfg(target_arch = "wasm32")]
    pub fn work(&mut self) {
        let wanted = std::mem::take(&mut self.wanted);
        if let Some(k) = wanted.into_iter().find(|k| files(k).iter().all(|f| assets::get(f).is_some())) { self.get(&k); }
    }

    pub fn get(&mut self, k: &Key) -> &Sprite {
        if !self.map.contains_key(k) { self.keep(k.clone(), &bake(k, self.px, &self.l)) }
        &self.map[k]
    }
    fn keep(&mut self, k: Key, b: &Bake) { let s = self.atlas.add(&b.pm, b.rect); self.map.insert(k, s); }

    /// Bake some of the keys ahead of time, taking them off the list. As many as there are processors, or one at a
    /// time on the web, where there are no threads.
    pub fn prepare(&mut self, todo: &mut Vec<Key>) {
        todo.retain(|k| !self.map.contains_key(k));
        let n = if cfg!(target_arch = "wasm32") { 1 } else { std::thread::available_parallelism().map_or(2, |n| n.get().min(8)) };
        self.prepare_by(n, todo)
    }
    /// The last come first, whatever `n` is: the order decides how well they pack.
    fn prepare_by(&mut self, n: usize, todo: &mut Vec<Key>) {
        let batch: Vec<Key> = todo.drain(todo.len().saturating_sub(n)..).rev().collect();
        if n == 1 { for k in batch { self.get(&k); } }
        else {
            let (px, l) = (self.px, &self.l);
            let done: Vec<Bake> = std::thread::scope(|s| {
                let jobs: Vec<_> = batch.iter().map(|k| s.spawn(move || bake(k, px, l))).collect();
                jobs.into_iter().map(|j| j.join().expect("baking does not fail")).collect()
            });
            for (k, b) in batch.into_iter().zip(&done) { self.keep(k, b) }
        }
        if todo.is_empty() { DECODED.lock().unwrap().clear() }
    }
    /// The layout the pictures are made for.
    pub fn layout(&self) -> &Layout { &self.l }
    pub fn keys(&self) -> impl Iterator<Item = &Key> { self.map.keys() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
}

// ─── files ──────────────────────────────────────────────────

fn token_file(c: &CardDef, guard: bool) -> String { format!("ui/token_{}_{}{}.webp", slug(c.faction), slug(c.rarity), if guard { "_guard" } else { "" }) }
fn frame_file(c: &CardDef) -> String {
    let kind = match c.kind { CardKind::Unit { .. } => "unit", CardKind::Spell => "spell", CardKind::Location { .. } => "location" };
    format!("ui/frame_{kind}_{}_{}.webp", slug(c.faction), slug(c.rarity))
}
fn art_file(art: &str) -> String { format!("art/{art}.jpg") }

/// The files a picture is made from.
pub fn files(k: &Key) -> Vec<String> {
    let ui = |name: &str, f: Faction| format!("ui/{name}_{}.webp", slug(f));
    match k {
        Key::Table => vec!["tex/table.jpg".into()],
        Key::Mat(f) => vec!["tex/mat.jpg".into(), ui("emblem", f[0]), ui("emblem", f[1])],
        Key::Card(c) => { let c = c.def(); vec![art_file(c.art), frame_file(c), ui("vellum", c.faction), ui("emblem", c.faction)] }
        Key::Token(c, guard) => vec![art_file(c.def().art), token_file(c.def(), *guard)],
        Key::Hero(h, me) => { let h = h.def(); vec![art_file(h.art), format!("ui/hero_{}_{}.webp", slug(h.faction), if *me { "me" } else { "foe" })] }
        Key::Power(h, _) => vec![ui("power", h.def().faction), ui("emblem", h.def().faction)],
        Key::Place(c) => vec![art_file(c.def().art), ui("location", c.def().faction)],
        Key::Small(c) => files(&Key::Card(*c)),
        Key::Art(a, ..) | Key::Medal(a) => vec![art_file(a)],
        Key::Emblem(f) => vec![ui("emblem", *f)],
        Key::Sheet => vec!["tex/table.jpg".into(), "tex/mat.jpg".into()],
        Key::Box(Skin::Leather, ..) => vec!["tex/leather.jpg".into()],
        Key::Banner(h, ..) => vec![art_file(h.def().art), ui("emblem", h.def().faction)],
        Key::Back => vec!["ui/card_back.webp".into()],
        _ => Vec::new(),
    }
}

/// Frames are shared by many cards; they stay decoded while a batch is being baked.
static DECODED: Mutex<Option<HashMap<String, Arc<Pixmap>>>> = Mutex::new(None);
trait Clear { fn clear(&mut self); }
impl<T> Clear for Option<T> { fn clear(&mut self) { *self = None } }

fn image(path: &str) -> Arc<Pixmap> {
    if let Some(p) = DECODED.lock().unwrap().as_ref().and_then(|m| m.get(path)) { return p.clone() }
    let p = Arc::new(assets::get(path).map_or_else(|| Pixmap::new(1, 1).expect("one pixel"), decode));
    if path.starts_with("ui/") { DECODED.lock().unwrap().get_or_insert_default().insert(path.into(), p.clone()); }
    p
}

// ─── baking ─────────────────────────────────────────────────

fn outline(s: Shape) -> (Path, f32, f32) {
    match s {
        Shape::Arch => (svg("M8 132V48C8 22 30 8 56 8C82 8 104 22 104 48V132Z"), 112.0, 140.0),
        Shape::Shield => (svg("M7 9H105V66C105 101 84 121 56 133C28 121 7 101 7 66Z"), 112.0, 140.0),
        Shape::Hero => (circle(85.0, 85.0, 77.0), 170.0, 170.0),
        Shape::Power => (circle(39.0, 39.0, 36.0), 78.0, 78.0),
        Shape::Place => (svg("M48 6C72 6 90 28 90 58C90 88 72 110 48 110C24 110 6 88 6 58C6 28 24 6 48 6Z"), 96.0, 116.0),
        Shape::Card => (round_rect(0.0, 0.0, 150.0, 210.0, 11.0), 150.0, 210.0),
        Shape::End => (round_rect(0.0, 0.0, 96.0, 40.0, 20.0), 96.0, 40.0),
    }
}
fn scale_of(s: Shape, l: &Layout) -> f32 {
    match s { Shape::Arch | Shape::Shield => l.s.unit, Shape::Hero => l.s.hero, Shape::Power => l.s.power, Shape::Place => l.s.place, Shape::Card => 0.7, Shape::End => 1.0 }
}

/// Move the origin to the middle of a w × h box.
fn centred(mut b: Bake, w: f32, h: f32) -> Bake { b.rect[0] -= w / 2.0; b.rect[1] -= h / 2.0; b }
fn padded(w: f32, h: f32, d: f32) -> Bake { Bake::new(-PAD, -PAD, w + PAD * 2.0, h + PAD * 2.0, d) }
fn frame(b: &mut Bake, file: &str, w: f32, h: f32) { b.image(&image(file), -PAD, -PAD, w + PAD * 2.0, h + PAD * 2.0, 1.0, None); }
fn stat(b: &mut Bake, n: i32, x: f32, y: f32, s: f32) { b.text(&fonts().number, &Text::new(&n.to_string(), x, y, 60.0, s, 0xffffffff).stroke(0x000000ff, s * 0.2)); }
fn hero_or_card_art(b: &mut Bake, art: &str, rect: [f32; 4], focus: f32, clip: &Path) { b.art(&image(&art_file(art)), rect, (0.5, focus), assets::is_mono(art), clip); }

/// Only the outline of a picture, in one colour.
fn silhouette(p: &Pixmap, [r, g, b]: [u32; 3]) -> Pixmap {
    let mut p = p.clone();
    for q in p.data_mut().chunks_exact_mut(4) { let a = q[3] as u32; for (c, v) in q[..3].iter_mut().zip([r, g, b]) { *c = (v * a / 255) as u8 } }
    p
}

/// Cards take most of the memory, so their size is chosen to fill an atlas layer: twelve at 2.9, six at 3.9.
fn card_density(px: f32, l: &Layout) -> f32 {
    if l.desk { return (px * l.s.cast).clamp(1.2, 3.2) }
    match px * l.s.focus { d if d < 2.9 => d.max(2.0), d if d < 3.2 => 2.9, d => d.min(3.9) }
}

fn bake(k: &Key, px: f32, l: &Layout) -> Bake {
    let f = fonts();
    match k {
        Key::Table => {
            let mut b = Bake::new(0.0, 0.0, l.w, H, (1600.0 / l.w).min(px));
            let t = image("tex/table.jpg");
            let s = (l.w / t.width() as f32).max(H / t.height() as f32);
            let (w, h) = (t.width() as f32 * s, t.height() as f32 * s);
            b.image(&t, (l.w - w) / 2.0, (H - h) / 2.0, w, h, 1.0, None);
            b.fill_gradient(&round_rect(-1.0, -1.0, l.w + 2.0, H + 2.0, 0.1), (0.0, 0.0), (0.0, H), &[(0.0, 0x66), (0.25, 0), (0.75, 0), (1.0, 0x77)]);
            b
        }
        Key::Mat(factions) => mat(factions, px, l),
        Key::Card(id) => card(id.def(), card_density(px, l)),
        Key::Token(id, guard) => {
            let c = id.def();
            let mut b = padded(112.0, 140.0, px * l.s.unit * 1.1);
            hero_or_card_art(&mut b, c.art, [0.0, 0.0, 112.0, 140.0], 0.3, &outline(if *guard { Shape::Shield } else { Shape::Arch }).0);
            frame(&mut b, &token_file(c, *guard), 112.0, 140.0);
            centred(b, 112.0, 140.0)
        }
        Key::Hero(id, me) => {
            let h = id.def();
            let mut b = padded(170.0, 170.0, px * l.s.hero * 1.05);
            hero_or_card_art(&mut b, h.art, [17.0, 17.0, 136.0, 136.0], 0.25, &circle(85.0, 85.0, 68.0));
            let mut inner = padded(170.0, 170.0, px * l.s.hero * 1.05);
            inner.stroke(&circle(85.0, 85.0, 74.0), rgba(0x00000099), 14.0).blur(5.5).clip(&circle(85.0, 85.0, 68.0));
            b.over(&inner);
            // the exported frame has a drop shadow that is cut off square; keep the medallion, the ribbon and the badge
            let ribbon = round_rect(2.0, if *me { -10.0 } else { 146.0 }, 166.0, 36.0, 4.0);
            let keep = union(&[circle(85.0, 85.0, 80.0), ribbon, round_rect(128.0, 112.0, 46.0, 46.0, 6.0)]);
            b.image(&image(&files(k)[1]), -PAD, -PAD, 194.0, 194.0, 1.0, Some(&keep));
            b.text(&f.bold, &Text::new(h.name, 85.0, if *me { 10.0 } else { 160.0 }, 150.0, 13.0, NAME).stroke(0x000000aa, 2.2).spacing(0.6));
            centred(b, 170.0, 170.0)
        }
        Key::Power(id, used) => {
            let h = id.def();
            let mut b = Bake::new(-PAD - 6.0, -PAD - 6.0, 114.0, 116.0, px * l.s.power * 1.2);
            let stops: [(f32, u32); 2] = if *used { [(0.0, 0x4a4038ff), (1.0, 0x141008ff)] } else { [(0.0, 0x6b4a22ff), (1.0, 0x1a0e04ff)] };
            b.fill_radial(&circle(39.0, 39.0, 31.0), (33.0, 30.0), 40.0, &stops);
            if *used { b.text(&f.bold, &Text::new("사용함", 39.0, 39.0, 60.0, 11.0, 0xb8a888ff)); }
            else {
                let (s, at) = (124.0 * 0.42, 39.0 - 62.0 * 0.42);
                b.image(&silhouette(&image(&files(k)[1]), [242, 204, 115]), at, at, s, s, 1.0, None);
            }
            frame(&mut b, &files(k)[0], 78.0, 78.0);
            b.text(&f.bold, &Text::new(h.power.name, 39.0, 78.0, 90.0, 8.5, NAME).stroke(0x000000aa, 1.6));
            stat(&mut b, h.power.cost, 39.0, 1.5, 15.0);
            centred(b, 78.0, 78.0)
        }
        Key::Place(id) => {
            let mut b = padded(96.0, 116.0, px * l.s.place * 1.3);
            hero_or_card_art(&mut b, id.def().art, [0.0, 0.0, 96.0, 116.0], 0.3, &outline(Shape::Place).0);
            frame(&mut b, &files(k)[1], 96.0, 116.0);
            centred(b, 96.0, 116.0)
        }
        Key::Back => { let mut b = padded(150.0, 210.0, px * l.s.deal); frame(&mut b, "ui/card_back.webp", 150.0, 210.0); centred(b, 150.0, 210.0) }
        Key::Shade(s) => {
            let (p, w, h) = outline(*s);
            let mut b = Bake::new(-26.0, -26.0, w + 52.0, h + 52.0, px * scale_of(*s, l) * 0.5);
            b.fill(&p, rgba(0x000000c0)).blur(5.0);
            b.rect[1] += 7.0;
            centred(b, w, h)
        }
        Key::Glow(s) => {
            let (p, w, h) = outline(*s);
            let mut b = Bake::new(-26.0, -26.0, w + 52.0, h + 52.0, px * scale_of(*s, l) * 0.5);
            b.stroke(&p, rgba(0xffffffee), 10.0).blur(5.0);
            centred(b, w, h)
        }
        Key::Fill(s) => {
            let (p, w, h) = outline(*s);
            let mut b = Bake::new(-4.0, -4.0, w + 8.0, h + 8.0, px * scale_of(*s, l));
            b.fill(&p, rgba(0xffffffff));
            centred(b, w, h)
        }
        Key::Gem(lit) => {
            let mut b = Bake::new(-22.0, -22.0, 44.0, 44.0, px * 0.9);
            if *lit { b.fill(&circle(0.0, 0.0, 9.0), rgba(0x7fc3ff99)).blur(4.0); }
            let star = svg("M0 -10L1.9 -4.6L7.1 -7.1L4.6 -1.9L10 0L4.6 1.9L7.1 7.1L1.9 4.6L0 10L-1.9 4.6L-7.1 7.1L-4.6 1.9L-10 0L-4.6 -1.9L-7.1 -7.1L-1.9 -4.6Z");
            let stops: &[(f32, u32)] = if *lit { &[(0.0, 0xffffffff), (0.3, 0xbfe3ffff), (0.65, 0x2f6fb5ff), (1.0, 0x0f2a4dff)] } else { &[(0.0, 0x7a8898ff), (1.0, 0x2a3440ff)] };
            b.fill_radial(&star, (-2.0, -3.0), 12.0, stops).stroke(&star, rgba(0xe8f4ffb0), 0.6);
            b
        }
        Key::HopeBar(mine) => {
            // around the point the layout calls its place
            let p = if *mine { 0 } else { 1 };
            let (x, y) = l.hope[p];
            let (([tx, ty, w, h], r), (cx, cy)) = (l.hope_tray(p), l.hope_medal(p));
            let (tx, ty, cx, cy) = (tx - x, ty - y, cx - x, cy - y);
            let [bx, by, bw, bh] = l.hope_box(p);
            let mut b = Bake::new(bx - x - 6.0, by - y - 6.0, bw + 20.0, bh + 14.0, px);
            b.fill(&round_rect(tx, ty + 2.0, w, h, h / 2.0), rgba(0x000000aa)).blur(2.0);
            let bar = round_rect(tx, ty, w, h, h / 2.0);
            b.fill_gradient(&bar, (0.0, ty), (0.0, ty + h), &[(0.0, 0x050301aa), (0.5, 0x1a0e05ee), (1.0, 0x2a1808ee)]);
            b.stroke_gradient(&bar, if l.desk { 1.1 } else { 1.4 }, (0.0, ty), (0.0, ty + h), &GOLD);
            let c = circle(cx, cy, r);
            let lit = if l.desk { r } else { 18.0 };
            b.fill_gradient(&c, (0.0, -lit), (0.0, lit), &[(0.0, 0x5aa0e0ff), (1.0, 0x163c6eff)]);
            b.stroke_gradient(&circle(cx, cy, r + 1.0), if l.desk { 2.2 } else { 3.0 }, (0.0, -lit - 2.0), (0.0, lit + 2.0), &GOLD);
            b
        }
        Key::End(mine) => {
            let mut b = Bake::new(-10.0, -8.0, 116.0, 62.0, px);
            b.fill(&round_rect(0.0, 4.0, 96.0, 40.0, 20.0), rgba(0x000000bb)).blur(3.5);
            let p = outline(Shape::End).0;
            let (a, z) = if *mine { (0x5fbf6aff, 0x1f6a2cff) } else { (0x5a5048ff, 0x2a2420ff) };
            b.fill_gradient(&p, (0.0, 0.0), (0.0, 40.0), &[(0.0, a), (1.0, z)]);
            b.fill(&round_rect(4.0, 3.0, 88.0, 15.0, 7.5), rgba(if *mine { 0xffffff47 } else { 0xffffff1e }));
            b.stroke(&round_rect(-3.0, -3.0, 102.0, 46.0, 23.0), rgba(0x120a04ff), 1.6);
            let metal: &[(f32, u32)] = if *mine { &GOLD } else { &[(0.0, 0xb8b0a0ff), (0.5, 0x6a6258ff), (1.0, 0x3a342cff)] };
            b.stroke_gradient(&round_rect(-1.0, -1.0, 98.0, 42.0, 21.0), 2.6, (0.0, 0.0), (0.0, 40.0), metal);
            let (text, color) = if *mine { ("턴 종료", 0xffffffff) } else { ("상대 턴", 0xc8b8a0ff) };
            b.text(&f.bold, &Text::new(text, 48.0, 20.0, 96.0, 14.0, color).stroke(0x00000088, 2.5).spacing(2.0));
            centred(b, 96.0, 40.0)
        }
        Key::Armor => {
            let mut b = Bake::new(-18.0, -20.0, 36.0, 42.0, px * l.s.hero * 1.3);
            let p = svg("M0 -16L14 -10V0C14 9 8 14 0 18C-8 14 -14 9 -14 0V-10Z");
            b.fill(&p, rgba(0xb4b8beff)).stroke(&p, rgba(0x1a1008ff), 1.0).fill(&svg("M0 -11L9 -7V0C9 6 5 10 0 13C-5 10 -9 6 -9 0V-7Z"), rgba(0x5a5e66ff));
            b
        }
        Key::Corruption(n) => {
            let mut b = Bake::new(-92.0, -92.0, 184.0, 184.0, px * l.s.hero);
            let steps = 64 * (*n).min(10) as usize / 10;
            let d: String = (0..=steps).map(|i| {
                let a = i as f32 / 64.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                format!("{}{:.3} {:.3}", if i == 0 { 'M' } else { 'L' }, 84.0 * a.cos(), 84.0 * a.sin())
            }).collect();
            let arc = svg(&d);
            b.stroke(&arc, rgba(0xb070ff4c), 10.0).stroke(&arc, rgba(0xd8b4ffff), 3.2);
            let c = circle(-63.0, -45.0, 15.0);
            b.fill(&c, rgba(0x2a0f40ff)).stroke(&c, rgba(0xb070ffff), 2.0);
            b
        }
        Key::Counter => {
            let mut b = Bake::new(-14.0, -14.0, 28.0, 30.0, px);
            b.fill(&circle(0.0, 2.0, 11.0), rgba(0x00000088)).fill(&circle(0.0, 0.0, 11.0), rgba(0x1a0e05ff)).stroke(&circle(0.0, 0.0, 11.0), rgba(0xc9a24aff), 1.2);
            b
        }
        Key::NoPlace => { let mut b = Bake::new(-24.0, -24.0, 48.0, 48.0, px); b.stroke(&circle(0.0, 0.0, 22.0), rgba(0xc9a24a40), 1.0); b }
        Key::Plain => { let mut b = Bake::new(-4.0, -4.0, 8.0, 8.0, 1.0); b.fill(&round_rect(-5.0, -5.0, 10.0, 10.0, 0.1), rgba(0xffffffff)); b }
        Key::Dot => { let mut b = Bake::new(-1.0, -1.0, 2.0, 2.0, 24.0); b.fill(&circle(0.0, 0.0, 0.94), rgba(0xffffffff)); b }
        Key::Soft => {
            let mut b = Bake::new(-1.0, -1.0, 2.0, 2.0, 96.0);
            b.fill_radial(&circle(0.0, 0.0, 1.0), (0.0, 0.0), 1.0, &[(0.0, 0xffffffff), (0.4, 0xffffff66), (1.0, 0xffffff00)]);
            b
        }
        Key::Band => {
            let mut b = Bake::new(-l.w / 2.0, -34.0, l.w, 68.0, 1.0);
            b.fill_gradient(&round_rect(-l.w / 2.0, -34.0, l.w, 68.0, 0.1), (-l.w / 2.0, 0.0), (l.w / 2.0, 0.0), &[(0.0, 0), (0.3, 0xcc), (0.7, 0xcc), (1.0, 0)]);
            for y in [-33.5, 33.5] {
                b.fill_gradient(&round_rect(-260.0, y - 0.5, 520.0, 1.0, 0.1), (-260.0, 0.0), (260.0, 0.0), &[(0.0, 0xd4a94a00), (0.5, 0xd4a94aff), (1.0, 0xd4a94a00)]);
            }
            b
        }
        Key::Head => {
            let mut b = Bake::new(-14.0, -18.0, 40.0, 36.0, px);
            let p = svg("M-8 -13L18 0L-8 13L-1 0Z");
            b.fill(&p, rgba(0xffe2c8ff)).stroke(&p, rgba(0x7a1a08ff), 1.6);
            b
        }
        Key::Box(skin, w, h) => panel(*skin, *w as f32, *h as f32, px),
        Key::Digit(c) => {
            let mut b = Bake::new(-0.75, -0.75, 1.5, 1.5, px * 20.0);
            b.text(&f.number, &Text::new(&c.to_string(), 0.0, 0.0, 9.0, 1.0, 0xffffffff).stroke(0x000000ff, 0.2));
            b
        }
        Key::Small(id) => card(id.def(), if l.desk { (px * 0.5).clamp(0.8, 2.4) } else { (px * 0.68).clamp(1.2, 2.0) }),
        Key::Art(art, w, h, r) => {
            let (w, h) = (*w as f32, *h as f32);
            // backgrounds are softened by what lies over them; they need not be sharp
            let mut b = Bake::new(0.0, 0.0, w, h, if w > 400.0 { px.min(2.0) } else { px });
            b.art(&image(&art_file(art)), [0.0, 0.0, w, h], (0.5, 0.3), false, &round_rect(0.0, 0.0, w, h, (*r as f32).max(0.1)));
            b
        }
        Key::Medal(art) => {
            let mut b = Bake::new(-28.0, -28.0, 56.0, 60.0, px);
            b.fill(&circle(0.0, 1.5, 25.5), rgba(0x00000088)).fill(&circle(0.0, 0.0, 25.0), rgba(0x2a1606ff)).fill(&circle(0.0, 0.0, 23.6), rgba(0xd4a94aff));
            b.art(&image(&art_file(art)), [-21.5, -21.5, 43.0, 43.0], (0.5, 0.2), assets::is_mono(art), &circle(0.0, 0.0, 21.5));
            b
        }
        Key::Emblem(_) => { let mut b = Bake::new(-62.0, -62.0, 124.0, 124.0, px * 0.35); b.image(&silhouette(&image(&files(k)[0]), [255; 3]), -62.0, -62.0, 124.0, 124.0, 1.0, None); b }
        Key::Sheet => sheet(px, l),
        Key::Banner(id, i, on) => { let d = &meb_domain::deck::DECKS[*i as usize]; if l.desk { slim_banner(id.def(), d, *on, px) } else { banner(id.def(), d, *on, px) } }
        Key::Seal(kind) => {
            let mut b = Bake::new(-20.0, -20.0, 40.0, 42.0, px * 1.18);
            let c = circle(0.0, 0.0, 15.0);
            if *kind == 3 { b.stroke(&circle(0.0, 0.0, 16.0), rgba(0xf3d98bff), 2.2); return b }
            let (light, dark, rim) = [(0xc23a2cff, 0x7a120cff, 0x4a0806ff), (0x7a5424ff, 0x4a2c0cff, 0x2a1606ff), (0x9a8a70ff, 0x7a6a50ff, 0x4a4030ff)][*kind as usize % 3];
            b.fill(&circle(0.0, 2.5, 15.5), rgba(0x00000099)).blur(1.2);
            b.fill_radial(&c, (-4.0, -5.0), 20.0, &[(0.0, light), (1.0, dark)]).stroke(&c, rgba(rim), 1.5).stroke(&circle(0.0, 0.0, 11.5), rgba(0xffffff33), 1.0);
            b
        }
        Key::Rule => {
            let mut b = Bake::new(-180.0, -8.0, 360.0, 16.0, px);
            for (from, to) in [(-180.0, -14.0), (14.0, 180.0)] {
                b.fill_gradient(&round_rect(from, -0.5, to - from, 1.0, 0.1), (from, 0.0), (to, 0.0), &if from < 0.0 { [(0.0, 0xc9a24a00), (1.0, 0xc9a24aff)] } else { [(0.0, 0xc9a24aff), (1.0, 0xc9a24a00)] });
            }
            b.fill(&svg("M0 -6L1.6 -1.6L6 0L1.6 1.6L0 6L-1.6 1.6L-6 0L-1.6 -1.6Z"), rgba(0xc9a24aff));
            b
        }
        Key::Label(t) => {
            let (w, h, m) = (t.wide(), t.high(), t.stroke.1 as f32 / 20.0 + t.size as f32 / 40.0 + 1.0);
            let (x, y) = (if t.left { 0.0 } else { -w / 2.0 }, if t.top { 0.0 } else { -h / 2.0 });
            let mut b = Bake::new(x - m, y - m, w + m * 2.0, h + m * 2.0, px);
            b.text(t.font(), &t.set());
            b
        }
    }
}

fn card(c: &CardDef, d: f32) -> Bake {
    let f = fonts();
    let mut b = padded(150.0, 210.0, d);
    let window = svg(match c.kind {
        CardKind::Unit { .. } => "M15 113V50C15 25 42 13 75 13C108 13 135 25 135 50V113Z",
        CardKind::Spell => "M27 13H123Q124 24 135 25V101Q124 102 123 113H27Q26 102 15 101V25Q26 24 27 13Z",
        CardKind::Location { .. } => "M15 63C15 32 42 13 75 13C108 13 135 32 135 63C135 94 108 113 75 113C42 113 15 94 15 63Z",
    });
    frame(&mut b, &format!("ui/vellum_{}.webp", slug(c.faction)), 150.0, 210.0);
    hero_or_card_art(&mut b, c.art, [15.0, 13.0, 120.0, 100.0], 0.3, &window);
    frame(&mut b, &frame_file(c), 150.0, 210.0);
    let (s, at) = (124.0 * 0.44, 12.0 * 0.44);
    b.image(&image(&format!("ui/emblem_{}.webp", slug(c.faction))), 53.0 - at, 143.0 - at, s, s, 0.1, None);
    let name = match c.name.chars().count() { 10.. => 10.0, 8.. => 11.0, _ => 12.5 };
    b.text(&f.bold, &Text::new(c.name, 75.0, 121.0, 134.0, name, NAME).stroke(0x000000aa, 1.8).spacing(0.5));
    let words = words::marked(c.text);
    // long texts are set smaller, so that they stay on the parchment
    let mut t = Text::new(&words, 75.0, 164.0, 118.0, 9.6, 0x241608ff).strong(&f.bold, 0x000000ff);
    while t.height(&f.text) > 60.0 && t.size > 6.0 { t.size -= 0.2 }
    b.text(&f.text, &t);
    b.text(&f.bold, &Text::new(words::plaque(c), 75.0, 200.5, 70.0, 7.2, 0xe8d6a8ff).spacing(1.0));
    match c.kind {
        CardKind::Unit { attack, health } => { stat(&mut b, attack, 16.0, 194.5, 17.0); stat(&mut b, health, 134.0, 192.0, 17.0) }
        CardKind::Location { turns } => stat(&mut b, turns, 134.0, 194.5, 15.0),
        CardKind::Spell => {}
    }
    centred(b, 150.0, 210.0)
}

/// The battlefield: parchment in a gilt frame with metal corners, ruled in two halves.
fn mat(factions: &[Faction; 2], px: f32, l: &Layout) -> Bake {
    let [x, y, w, h] = l.mat;
    let area = || Bake::new(x - 40.0, y - 30.0, w + 80.0, h + 80.0, px);
    let rr = round_rect(x, y, w, h, 12.0);
    let mut b = area();
    b.fill(&round_rect(x, y + 10.0, w, h, 12.0), rgba(0x000000dd)).blur(8.0);
    b.image(&image("tex/mat.jpg"), x, y, w, h, 1.0, Some(&rr));
    let mut inner = area();
    inner.stroke(&rr, rgba(0x3a22088c), 14.0).blur(5.0).clip(&rr);
    b.over(&inner);
    let ink = |a: u32| rgba(0x5a3a1400 | a);
    b.stroke(&round_rect(x + 9.0, y + 9.0, w - 18.0, h - 18.0, 8.0), ink(0x80), 0.9).stroke(&round_rect(x + 13.0, y + 13.0, w - 26.0, h - 26.0, 6.0), ink(0x59), 0.5);
    let (cx, mid) = (x + w / 2.0, (l.row[0] + l.row[1]) / 2.0);
    for from in [x + 34.0, cx + 24.0] { b.fill(&round_rect(from, mid - 0.5, w / 2.0 - 58.0, 1.0, 0.1), ink(0x80)); }
    let rose: [(f32, f32); 8] = [(0.0, -16.0), (2.5, -2.5), (16.0, 0.0), (2.5, 2.5), (0.0, 16.0), (-2.5, 2.5), (-16.0, 0.0), (-2.5, -2.5)];
    let d: String = rose.iter().enumerate().map(|(i, p)| format!("{}{} {}", if i == 0 { 'M' } else { 'L' }, cx + p.0, mid + p.1)).collect::<String>() + "Z";
    b.stroke(&circle(cx, mid, 13.0), ink(0x99), 0.8).fill(&svg(&d), ink(0x26)).stroke(&svg(&d), ink(0x99), 0.7);
    for (f, y) in factions.iter().zip(l.row) { b.image(&image(&format!("ui/emblem_{}.webp", slug(*f))), cx - 52.0, y - 52.0, 104.0, 104.0, 0.09, None); }
    b.stroke(&round_rect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 14.0), rgba(0x1a0d05ff), 3.0);
    b.stroke_gradient(&round_rect(x - 0.5, y - 0.5, w + 1.0, h + 1.0, 12.0), 2.4, (0.0, y), (0.0, y + h), &GOLD);
    for (cx, cy, sx, sy) in [(x - 4.0, y - 4.0, 0.62, 0.62), (x + w + 4.0, y - 4.0, -0.62, 0.62), (x - 4.0, y + h + 4.0, 0.62, -0.62), (x + w + 4.0, y + h + 4.0, -0.62, -0.62)] {
        let p = |a: f32, b: f32| format!("{} {}", cx + a * sx, cy + b * sy);
        let corner = svg(&format!("M{}L{}Q{} {}L{}L{}L{}Q{} {}L{}Z", p(0.0, 34.0), p(0.0, 8.0), p(0.0, 0.0), p(8.0, 0.0), p(34.0, 0.0), p(28.0, 6.0), p(10.0, 6.0), p(6.0, 6.0), p(6.0, 10.0), p(6.0, 28.0)));
        b.fill_gradient(&corner, (cx, cy), (cx + 34.0 * sx, cy + 34.0 * sy), &GOLD).stroke(&corner, rgba(0x1a1008ff), 0.7);
        b.fill(&circle(cx + 9.0 * sx, cy + 9.0 * sy, 1.5), rgba(0x2a1606ff));
    }
    b
}

fn corners(b: &mut Bake, [x, y, w, h]: [f32; 4], s: f32) {
    for (cx, cy, sx, sy) in [(x, y, s, s), (x + w, y, -s, s), (x, y + h, s, -s), (x + w, y + h, -s, -s)] {
        let p = |a: f32, b: f32| format!("{} {}", cx + a * sx, cy + b * sy);
        let c = svg(&format!("M{}L{}Q{} {}L{}L{}L{}Q{} {}L{}Z", p(0.0, 26.0), p(0.0, 5.0), p(0.0, 0.0), p(5.0, 0.0), p(26.0, 0.0), p(21.0, 5.0), p(8.0, 5.0), p(5.0, 5.0), p(5.0, 8.0), p(5.0, 21.0)));
        b.fill_gradient(&c, (cx, cy), (cx + 26.0 * sx, cy + 26.0 * sy), &GOLD).stroke(&c, rgba(0x2a1606ff), 0.8);
    }
}

/// The page of the menus: parchment with darkened edges and gilt corners, on the oak table.
fn sheet(px: f32, l: &Layout) -> Bake {
    if l.desk { return page(px, l) }
    let mut b = bake(&Key::Table, px, l);
    // the table alone is baked coarser than the lines on the parchment need
    let mut o = Bake::new(0.0, 0.0, l.w, H, (2040.0 / l.w).min(px));
    o.over_scaled(&b);
    b = o;
    let r = crate::ui::sheet(l);
    let [x, y, w, h] = r;
    let p = round_rect(x, y, w, h, 6.0);
    let mut shadow = Bake::new(0.0, 0.0, l.w, H, b.density());
    shadow.fill(&round_rect(x, y + 6.0, w, h, 6.0), rgba(0x000000dd)).blur(6.0);
    b.over(&shadow);
    b.image(&image("tex/mat.jpg"), x, y, w, h, 1.0, Some(&p));
    b.fill_gradient(&p, (0.0, y), (0.0, y + h), &[(0.0, 0x5a3a1455), (0.12, 0x5a3a1400), (0.85, 0x4a2a0c00), (1.0, 0x4a2a0c66)]);
    b.fill_gradient(&p, (x, 0.0), (x + w, 0.0), &[(0.0, 0x4a2a0c55), (0.06, 0x4a2a0c00), (0.94, 0x4a2a0c00), (1.0, 0x4a2a0c55)]);
    b.stroke(&p, rgba(0x2a1606ff), 2.0).stroke(&round_rect(x + 5.0, y + 5.0, w - 10.0, h - 10.0, 4.0), rgba(0x8a5a1c66), 1.0);
    corners(&mut b, [x + 3.0, y + 3.0, w - 6.0, h - 6.0], 0.9);
    b
}

/// For the desk layout: parchment from edge to edge.
fn page(px: f32, l: &Layout) -> Bake {
    let mut b = Bake::new(0.0, 0.0, l.w, H, (2040.0 / l.w).min(px));
    let t = image("tex/mat.jpg");
    let s = (l.w / t.width() as f32).max(H / t.height() as f32);
    let (w, h) = (t.width() as f32 * s, t.height() as f32 * s);
    b.image(&t, (l.w - w) / 2.0, (H - h) / 2.0, w, h, 1.0, None);
    b
}

/// Dark enamel of 1.x's banners.
fn dusk(f: Faction) -> (u32, u32) {
    match f {
        Faction::Gondor => (0x1f2b3bff, 0x0d131cff), Faction::Elves => (0x22351bff, 0x0d170aff), Faction::Mordor => (0x3a0c0aff, 0x140302ff),
        Faction::Isengard => (0x2c2d30ff, 0x101113ff), Faction::Dwarves => (0x1f2f3aff, 0x0b1218ff), _ => (0x2c3a18ff, 0x10170aff),
    }
}
/// The banner of the desk layout, which shows six of them side by side.
fn slim_banner(h: &meb_domain::HeroDef, d: &meb_domain::deck::DeckDef, on: bool, px: f32) -> Bake {
    let (f, (w, high, art), (a, z)) = (fonts(), (crate::ui::BANNER.0, crate::ui::BANNER.1, 75.0), dusk(d.faction));
    let (mid, low) = (w / 2.0, high * 0.92);
    let mut b = Bake::new(-14.0, -12.0, w + 28.0, high + 32.0, px);
    let shape = svg(&format!("M0 0H{w}V{low}L{mid} {high}L0 {low}Z"));
    if on { b.stroke(&shape, rgba(0xd4a94aff), 9.0).blur(4.5); }
    b.fill(&svg(&format!("M0 7H{w}V{}L{mid} {}L0 {}Z", low + 7.0, high + 7.0, low + 7.0)), rgba(0x00000099)).blur(4.0);
    b.fill_gradient(&shape, (0.0, 0.0), (0.0, high), &[(0.0, a), (1.0, z)]);
    b.art(&image(&art_file(h.art)), [0.0, 0.0, w, art], (0.5, 0.25), assets::is_mono(h.art), &round_rect(0.0, 0.0, w, art, 0.1));
    b.fill_gradient(&round_rect(0.0, 0.0, w, art + 0.4, 0.1), (0.0, 0.0), (0.0, art), &[(0.0, 0), (0.5, 0), (1.0, 0x000000bb)]);
    b.image(&silhouette(&image(&format!("ui/emblem_{}.webp", slug(d.faction))), [243, 217, 139]), mid - 13.0, art - 18.0, 26.0, 26.0, 1.0, None);
    b.text(&f.bold, &Text::new(d.name, mid, 88.0, w, 9.8, 0xf3d98bff).spacing(0.9));
    b.text(&f.text, &Text::new(words::faction(d.faction), mid, 99.0, w, 6.7, 0xc9b48aff));
    b.fill(&round_rect(mid - 33.0, 106.0, 66.0, 11.5, 5.7), rgba(0x00000033)).stroke(&round_rect(mid - 33.0, 106.0, 66.0, 11.5, 5.7), rgba(0xc9a24a66), 0.5);
    b.text(&f.text, &Text::new(d.style, mid, 111.8, w, 5.5, 0xe6d3a8ff));
    b.text(&f.text, &Text::new(d.blurb, mid, 121.0, w - 13.0, 5.9, 0xe6d3a8ff).line_height(1.5).top());
    b.stroke(&shape, rgba(0x2a1606ff), 2.4).stroke(&shape, rgba(if on { 0xffd76aff } else { 0x6b4612ff }), 1.1);
    b
}

fn banner(h: &meb_domain::HeroDef, d: &meb_domain::deck::DeckDef, on: bool, px: f32) -> Bake {
    let f = fonts();
    let (a, z) = crate::ui::enamel(d.faction);
    let mut b = Bake::new(-12.0, -8.0, 162.0, 266.0, px);
    let shape = svg("M0 3Q0 0 3 0H135Q138 0 138 3V238L69 222L0 238Z");
    b.fill(&svg("M0 8H138V244L69 228L0 244Z"), rgba(0x000000aa)).blur(4.0);
    b.fill_gradient(&shape, (0.0, 0.0), (0.0, 238.0), &[(0.0, a), (1.0, z)]);
    b.art(&image(&art_file(h.art)), [0.0, 0.0, 138.0, 90.0], (0.5, 0.2), assets::is_mono(h.art), &round_rect(0.0, 0.0, 138.0, 90.0, 3.0));
    b.fill_gradient(&round_rect(0.0, 0.0, 138.0, 90.5, 0.1), (0.0, 0.0), (0.0, 90.0), &[(0.0, a & 0xffffff00), (0.5, a & 0xffffff00), (1.0, a)]);
    b.fill(&circle(69.0, 93.0, 19.5), rgba(0x2a1606ff)).fill(&circle(69.0, 92.0, 18.0), rgba(0xd4a94aff)).fill_gradient(&circle(69.0, 92.0, 16.0), (0.0, 76.0), (0.0, 108.0), &[(0.0, a), (1.0, z)]);
    b.image(&silhouette(&image(&format!("ui/emblem_{}.webp", slug(d.faction))), [243, 217, 139]), 57.0, 80.0, 24.0, 24.0, 1.0, None);
    b.text(&f.bold, &Text::new(d.name, 69.0, 121.0, 130.0, 13.5, 0xf3d98bff).stroke(0x000000aa, 1.8).spacing(0.8));
    b.text(&f.text, &Text::new(words::faction(d.faction), 69.0, 137.0, 130.0, 10.0, 0xe6d3a8ff));
    b.fill(&round_rect(20.0, 146.0, 98.0, 0.8, 0.1), rgba(0xc9a24a77));
    b.text(&f.bold, &Text::new(d.style, 69.0, 157.0, 132.0, 8.6, 0xf3d98bdd));
    b.text(&f.text, &Text::new(d.blurb, 69.0, 167.0, 124.0, 9.4, 0xe6d3a8ff).line_height(1.36).top());
    b.stroke(&shape, rgba(if on { 0xf3d98bff } else { 0xb8862eff }), if on { 2.4 } else { 1.5 });
    b
}

/// Origin at the top left.
fn panel(skin: Skin, w: f32, h: f32, px: f32) -> Bake {
    let mut b = Bake::new(-14.0, -10.0, w + 28.0, h + 34.0, px);
    let r = if skin == Skin::Parchment { 4.0 } else { 5.0 };
    let (drop, soft, shade) = match skin {
        Skin::Groove | Skin::Slip | Skin::Paper | Skin::Ghost | Skin::Night | Skin::Strip | Skin::Chosen | Skin::Pane => (0.0, 0.0, 0),
        Skin::Brass => (2.0, 2.0, 0x00000088),
        Skin::Raised => (1.0, 1.2, 0x000000aa),
        Skin::Tab => (2.0, 1.5, 0x00000066),
        Skin::Brown | Skin::Gold => (2.5, 1.5, 0x000000cc),
        _ => (5.0, 4.0, 0x000000cc),
    };
    if shade > 0 { b.fill(&round_rect(0.0, drop, w, h, r), rgba(shade)).blur(soft); }
    let p = round_rect(0.0, 0.0, w, h, r);
    match skin {
        Skin::Parchment => {
            b.fill(&round_rect(-4.0, -4.0, w + 8.0, h + 8.0, 7.0), rgba(0xc9a24aff)).fill(&round_rect(-2.6, -2.6, w + 5.2, h + 5.2, 6.0), rgba(0x2a1606ff));
            b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0xf2e4c2ff), (1.0, 0xe2cd9eff)]).stroke(&round_rect(0.8, 0.8, w - 1.6, h - 1.6, 3.5), rgba(0x6b4612ff), 1.4);
        }
        Skin::Dark => { b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0x2a1a0cf0), (1.0, 0x140c06f0)]).stroke(&round_rect(0.5, 0.5, w - 1.0, h - 1.0, 4.5), rgba(0xc9a24acc), 1.0); }
        Skin::Plate => {
            b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0x4a2c14ff), (0.5, 0x24140aff), (1.0, 0x140a04ff)]);
            b.stroke_gradient(&round_rect(0.6, 0.6, w - 1.2, h - 1.2, 4.5), 1.2, (0.0, 0.0), (0.0, h), &GOLD).fill(&round_rect(4.0, 2.0, w - 8.0, 0.8, 0.1), rgba(0xffffff2e));
        }
        Skin::Gold => {
            b.fill(&round_rect(-1.0, -1.0, w + 2.0, h + 3.5, r + 1.0), rgba(0x3a2008ff)).fill_gradient(&p, (0.0, 0.0), (0.0, h), &GOLD);
            b.fill(&round_rect(3.0, 1.6, w - 6.0, h * 0.36, 2.5), rgba(0xffffff40));
        }
        Skin::Tab => { b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0xfbf1d8ff), (0.6, 0xead7a8ff), (1.0, 0xd8bf88ff)]).stroke(&round_rect(0.4, 0.4, w - 0.8, h - 0.8, 4.6), rgba(0x6b4612ff), 0.9); }
        Skin::Leather => {
            let t = image("tex/leather.jpg");
            let s = (w / t.width() as f32).max(h / t.height() as f32);
            b.fill(&p, rgba(0x1d1206ff)).image(&t, 0.0, 0.0, t.width() as f32 * s, t.height() as f32 * s, 0.85, Some(&p));
            b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0xffffff12), (0.45, 0x00000022), (1.0, 0x000000aa)]);
            b.stroke(&round_rect(0.5, 0.5, w - 1.0, h - 1.0, 4.5), rgba(0xc9a24acc), 1.0).stroke(&round_rect(3.5, 3.5, w - 7.0, h - 7.0, 2.5), rgba(0xc9a24a44), 0.8);
        }
        Skin::Groove => {
            b.fill(&p, rgba(0x5a3a1420)).fill_gradient(&p, (0.0, 0.0), (0.0, 7.0), &[(0.0, 0x00000030), (1.0, 0)]);
            b.stroke(&round_rect(0.4, 0.4, w - 0.8, h - 0.8, 4.6), rgba(0x6b461299), 0.9);
        }
        Skin::Raised => { b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0x6a4620ff), (0.5, 0x3a2410ff), (1.0, 0x24160aff)]).stroke(&round_rect(0.4, 0.4, w - 0.8, h - 0.8, 4.6), rgba(0xd4a94aaa), 0.8); }
        Skin::Paper => { b.fill(&p, rgba(0xfff8e8d8)).fill_gradient(&p, (0.0, 0.0), (0.0, 5.0), &[(0.0, 0x00000022), (1.0, 0)]).stroke(&round_rect(0.4, 0.4, w - 0.8, h - 0.8, 3.6), rgba(0x6b461288), 0.8); }
        Skin::Slip => { b.fill(&p, rgba(0xf3e6c4e0)).stroke(&round_rect(0.3, 0.3, w - 0.6, h - 0.6, 4.6), rgba(0x6b461288), 0.6); }
        Skin::Enamel(f) => {
            let (a, z) = crate::ui::enamel(f);
            b.fill(&round_rect(-1.2, -1.2, w + 2.4, h + 2.4, r + 1.0), rgba(0x2a1606ff)).fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, a), (1.0, z)]);
            b.stroke(&round_rect(0.7, 0.7, w - 1.4, h - 1.4, 4.3), rgba(0xb8862eff), 1.4);
        }
        Skin::Ghost => { b.fill(&round_rect(0.0, 0.0, w, h, 1.6), rgba(0x0000000d)).stroke(&round_rect(0.3, 0.3, w - 0.6, h - 0.6, 1.4), rgba(0x6b4612ee), 0.55); }
        Skin::Pane => { b.fill(&round_rect(0.0, 0.0, w, h, 2.6), rgba(0x0000000d)).stroke(&round_rect(0.3, 0.3, w - 0.6, h - 0.6, 2.4), rgba(0x6b461277), 0.5); }
        Skin::Night => { b.fill(&round_rect(0.0, 0.0, w, h, 1.4), rgba(0x00000088)).stroke(&round_rect(0.3, 0.3, w - 0.6, h - 0.6, 1.2), rgba(0xd4a94a77), 0.55); }
        Skin::Chosen => { b.fill_gradient(&round_rect(0.0, 0.0, w, h, 1.0), (0.0, 0.0), (0.0, h), &[(0.0, 0x4a2f10ff), (1.0, 0x2a1a08ff)]); }
        Skin::Strip => { b.fill_gradient(&round_rect(0.0, 0.0, w, h, 1.4), (0.0, 0.0), (w, 0.0), &[(0.0, 0x2a1a08ff), (1.0, 0x4a2f10ff)]); }
        Skin::Brass => { b.fill(&round_rect(-0.4, 0.0, w + 0.8, h + 1.3, 2.0), rgba(0x5a3a0dff)).fill_gradient(&round_rect(0.0, 0.0, w, h, 1.8), (0.0, 0.0), (0.0, h), &[(0.0, 0xf8e3a4ff), (0.55, 0xd8ae52ff), (1.0, 0xb8862eff)]).stroke(&round_rect(0.4, 0.4, w - 0.8, h - 0.8, 1.5), rgba(0x6b4612ff), 0.8).fill(&round_rect(1.2, 1.0, w - 2.4, 0.5, 0.1), rgba(0xffffff77)); }
        Skin::Door(hot) => {
            let (a, z, edge) = if hot { (0x4a2f10f4, 0x1d1206f0, 0xfff3c4ee) } else { (0x2a1a0af0, 0x140c05e8, 0xc9a24a99) };
            let p = round_rect(0.0, 0.0, w, h, 1.8);
            b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, a), (1.0, z)]).stroke(&round_rect(0.3, 0.3, w - 0.6, h - 0.6, 1.6), rgba(edge), 0.6);
            b.stroke(&round_rect(2.0, 2.0, w - 4.0, h - 4.0, 0.8), rgba(if hot { 0xc9a24a88 } else { 0xc9a24a44 }), 0.5);
            for x in [7.0, w - 7.0] { let m = h / 2.0; b.fill(&svg(&format!("M{x} {}L{} {}L{} {m}L{} {}L{x} {}L{} {}L{} {m}L{} {}Z", m - 2.4, x + 0.6, m - 0.6, x + 2.4, x + 0.6, m + 0.6, m + 2.4, x - 0.6, m + 0.6, x - 2.4, x - 0.6, m - 0.6)), rgba(0xc9a24a99)); }
        }
        Skin::Brown => { b.fill_gradient(&p, (0.0, 0.0), (0.0, h), &[(0.0, 0xa87432ff), (1.0, 0x754815ff)]).stroke(&round_rect(0.5, 0.5, w - 1.0, h - 1.0, 4.5), rgba(0x2a1606ff), 1.0); }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 모든_카드와_영웅의_그림_파일이_있다() {
        let keys = CardId::all().flat_map(|c| {
            let mut v = vec![Key::Card(c)];
            if c.def().is_unit() { v.extend([Key::Token(c, false), Key::Token(c, true)]) }
            if c.def().is_location() { v.push(Key::Place(c)) }
            v
        }).chain(HeroId::all().flat_map(|h| [Key::Hero(h, true), Key::Hero(h, false), Key::Power(h, false)]));
        let missing: Vec<_> = keys.flat_map(|k| files(&k)).filter(|f| assets::get(f).is_none()).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn 그림이_휴대폰_메모리를_지나치게_쓰지_않는다() {
        use crate::battle::{Battle, Config};
        use meb_domain::{Setup, ai::Difficulty, deck::DECKS};
        // 1080p, 1440p
        for (px, layers) in [(2.7, 7), (3.6, 12)] {
            let l = Layout::new(866.0, 0.0, 0.0);
            let b = Battle::new(Config::new(Setup::new([DECKS[1].hero(), DECKS[2].hero()], [DECKS[1].cards(), DECKS[2].cards()], 1), Difficulty::Normal), l.clone());
            // the same on phones with few cores and with many
            for cores in [2, 8] {
                let mut s = Sprites::new(px, l.clone());
                let mut todo = b.pictures();
                while !todo.is_empty() { s.prepare_by(cores, &mut todo); s.atlas.pending.clear() }
                assert!(s.atlas.layer_count() <= layers, "{px}, {cores} cores: {} × 16MB", s.atlas.layer_count());
            }
        }
    }

    #[test]
    fn 피시_화면의_그림도_메모리를_지나치게_쓰지_않는다() {
        use crate::battle::{Battle, Config};
        use meb_domain::{Setup, ai::Difficulty, deck::DECKS};
        // 1080p, 1440p, 4K
        for (px, layers) in [(2.7, 7), (3.6, 12), (5.4, 20)] {
            let l = Layout::desk(711.2);
            let b = Battle::new(Config::new(Setup::new([DECKS[1].hero(), DECKS[2].hero()], [DECKS[1].cards(), DECKS[2].cards()], 1), Difficulty::Normal), l.clone());
            let mut s = Sprites::new(px, l);
            let mut todo = b.pictures();
            while !todo.is_empty() { s.prepare_by(8, &mut todo); s.atlas.pending.clear() }
            assert!(s.atlas.layer_count() <= layers, "{px}: {} × 16MB", s.atlas.layer_count());
        }
    }

    #[test]
    fn 도감을_끝까지_보아도_메모리를_지나치게_쓰지_않는다() {
        let mut s = Sprites::new(3.6, Layout::new(866.0, 0.0, 0.0));
        let mut todo: Vec<Key> = CardId::all().filter(|c| c.def().collectible()).map(Key::Small).collect();
        while !todo.is_empty() { s.prepare(&mut todo) }
        assert!(s.atlas.layer_count() <= 8, "{} × 16MB", s.atlas.layer_count());
    }

    #[test]
    fn 가장_긴_카드_문구도_양피지_안에_들어간다() {
        let f = fonts();
        for c in CardId::all() {
            let words = words::marked(c.def().text);
            let mut t = Text::new(&words, 0.0, 0.0, 118.0, 9.6, 0).strong(&f.bold, 0);
            while t.height(&f.text) > 60.0 && t.size > 6.0 { t.size -= 0.2 }
            assert!(t.height(&f.text) <= 60.0 && t.size > 7.0, "{}: {}", c.def().name, t.size);
        }
    }

    #[test]
    fn 화면에_쓰는_모든_글자가_글꼴에_있다() {
        let source = concat!(include_str!("battle/mod.rs"), include_str!("battle/input.rs"), include_str!("battle/view.rs"), include_str!("words.rs"), include_str!("lib.rs"),
            include_str!("menu/mod.rs"), include_str!("menu/versus.rs"), include_str!("menu/decks.rs"), include_str!("menu/story.rs"), include_str!("menu/desk.rs"), include_str!("save.rs"));
        let mut text: String = source.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
        for c in CardId::all() { let c = c.def(); text += &[c.name, c.title, c.text, c.flavor].concat() }
        for h in HeroId::all() { let h = h.def(); text += &[h.name, h.title, h.power.name, h.power.text].concat() }
        for s in meb_domain::tutorial::STEPS { text += &[s.title, s.text, s.hint].concat() }
        for c in meb_domain::story::CHAPTERS { text += &[c.title, c.goal, c.place].concat(); for l in c.intro.iter().chain(c.outro) { text += &[l.who, l.text].concat() } }
        for d in meb_domain::deck::DECKS { text += &[d.name, d.blurb, d.style].concat() }
        for f in [&fonts().text, &fonts().bold] {
            let mut missing: Vec<char> = text.chars().filter(|c| !c.is_control() && !"«»".contains(*c) && !f.has(*c)).collect();
            missing.sort();
            missing.dedup();
            assert!(missing.is_empty(), "{missing:?}");
        }
    }
}
