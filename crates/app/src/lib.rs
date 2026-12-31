//! What the player sees and touches.
//!
//! [`App`] owns the current screen. A shell gives it a GPU surface, the time and the pointer, and carries out what it
//! asks for in [`App::take_out`].
pub mod assets;
pub mod battle;
pub mod layout;
pub mod menu;
pub mod motion;
pub mod out;
pub mod paint;
pub mod save;
pub mod sprites;
pub mod ui;
pub mod update;
pub mod words;

use battle::{Battle, Key};
use layout::{DESK, H, Layout};
use menu::{Fight, Menus, Place};
use meb_domain::story::Chapter;
use meb_render::{Frame, Gpu};
use out::{Mood, Out};
use paint::Canvas;
use save::Data;
use sprites::{Key as Pic, Sprites, label};

/// What to show first. Anything but the menu is for trying things out.
#[derive(Clone, Debug, PartialEq)]
pub enum Start { Menu, Page(Place), Tutorial, Chapter(String) }

/// The surface: physical pixels, and how much of the left and right edge is not usable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub w: u32, pub h: u32, pub left: f32, pub right: f32,
    /// Played with a mouse on a monitor rather than with a finger.
    pub desk: bool,
}
impl Screen {
    /// Physical pixels per unit.
    pub fn px(&self) -> f32 { let p = self.h.max(1) as f32 / H; if self.desk { p.min(self.w.max(1) as f32 / DESK) } else { p } }
    /// Units left free above and below; only a window that is tall for its width has any.
    pub fn top(&self) -> f32 { if self.desk { ((self.h as f32 / self.px() - H) / 2.0).max(0.0) } else { 0.0 } }
    pub fn layout(&self) -> Layout { let p = self.px(); if self.desk { return Layout::desk((self.w as f32 / p).max(DESK)) } Layout::new((self.w as f32 / p).max(480.0), self.left / p, self.right / p) }
}

/// A battle being played, with the pictures still to be baked before it can be shown.
struct Match { fight: Fight, battle: Battle, todo: Vec<Pic>, total: usize }

pub struct App {
    gpu: Gpu,
    frame: Frame,
    sprites: Sprites,
    screen: Screen,
    menus: Menus,
    game: Option<Match>,
    seed: u32,
    mood: Mood,
    /// The music last asked for.
    playing: Option<Mood>,
    out: Vec<Out>,
    settled: f32,
    last: f64,
    /// The page shown last.
    page: Place,
}

/// Atlas layers the menus may fill before their pictures are thrown away and begun anew.
const PLENTY: u32 = 5;

impl App {
    /// `saved` is what the last `Out::Save` held, or empty. The fonts must have been loaded (see [`assets::FONTS`]).
    pub fn new(gpu: Gpu, screen: Screen, saved: &str, start: Start, seed: u32) -> Self {
        let l = screen.layout();
        let menus = Menus::new(Data::parse(saved), l.clone(), seed);
        let mut a = App { gpu, frame: Frame::default(), sprites: Sprites::new(screen.px(), l), screen, menus, game: None, seed, mood: Mood::Calm, playing: None, out: Vec::new(), settled: 0.0, last: 0.0, page: Place::Menu };
        a.sprites.patient = true;
        match start {
            Start::Menu => {}
            Start::Page(p) => a.menus.go(p),
            Start::Tutorial => a.fight(Fight::Tutorial),
            Start::Chapter(id) => if let Some(c) = Chapter::find(&id) { a.fight(Fight::Chapter(c)) },
        }
        a
    }

    fn fight(&mut self, fight: Fight) {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let battle = Battle::new(fight.config(self.seed), self.screen.layout());
        self.game = Some(Match { fight, battle, todo: Vec::new(), total: 0 });
        self.repaint();
    }

    /// Forget every picture. A battle bakes all it needs before going on, the menus as they go.
    fn repaint(&mut self) {
        self.sprites = Sprites::new(self.screen.px(), self.screen.layout());
        self.sprites.patient = self.game.is_none();
        self.gpu.forget();
        if let Some(m) = &mut self.game { m.todo = m.battle.pictures(); m.total = m.todo.len() }
    }

    /// Files that pictures are waiting for; only the web build ever has any.
    pub fn missing(&self) -> Vec<String> {
        let todo = self.game.iter().flat_map(|m| m.todo.iter().flat_map(sprites::files));
        let shared = ["tex/table.jpg", "tex/mat.jpg", "tex/leather.jpg"].map(String::from).into_iter().filter(|_| self.game.is_none());
        let emblems = meb_domain::deck::DECKS.iter().flat_map(|d| sprites::files(&Pic::Emblem(d.faction))).filter(|_| self.game.is_none());
        let mut v: Vec<String> = todo.chain(self.sprites.waiting()).chain(shared).chain(emblems).filter(|f| assets::get(f).is_none() && assets::exists(f)).collect();
        v.sort();
        v.dedup();
        v
    }

    pub fn resize(&mut self, s: Screen) {
        if s.w == 0 || s.h == 0 || s == self.screen { return }
        self.gpu.resize(s.w, s.h);
        self.screen = s;
        self.menus.relayout(s.layout());
        if let Some(m) = &mut self.game { m.battle.relayout(s.layout()) }
        // while a window is being dragged the old pictures are stretched; new ones are baked once it rests
        self.settled = 0.25;
    }

    /// Draw the frame for time `now`, in milliseconds.
    pub fn frame(&mut self, now: f64) {
        let Some(target) = self.gpu.acquire() else { return };
        let dt = if self.last == 0.0 { 0.0 } else { ((now - self.last) / 1000.0).clamp(0.0, 0.1) as f32 };
        self.last = now;
        self.update(dt);
        self.frame.quads.clear();
        let w = self.menus.l.w;
        let mut c = Canvas { f: &mut self.frame, s: &mut self.sprites };
        match &self.game {
            Some(m) if m.todo.is_empty() => m.battle.draw(&mut c),
            Some(m) => loading(&mut c, w, 1.0 - m.todo.len() as f32 / m.total.max(1) as f32),
            None if cfg!(target_arch = "wasm32") && assets::get("tex/leather.jpg").is_none_or(|_| assets::get("tex/mat.jpg").is_none() || assets::get("tex/table.jpg").is_none()) => loading(&mut c, w, 0.0),
            None => self.menus.page.draw(&mut c),
        }
        self.gpu.upload(&mut self.sprites.atlas);
        let top = self.screen.top();
        if top > 0.0 {
            self.frame.shift(0, 0.0, top);
            self.gpu.render(target, &self.frame, (w, H + 2.0 * top));
        } else { self.gpu.render(target, &self.frame, (w, H)) }
    }

    fn update(&mut self, dt: f32) {
        if self.settled > 0.0 { self.settled -= dt; if self.settled <= 0.0 { self.repaint() } }
        let Some(m) = &mut self.game else {
            self.sprites.work();
            self.menus.update(dt);
            // only between pages: in the middle of one the player would see it happen
            if self.page != self.menus.at {
                self.page = self.menus.at;
                if self.sprites.atlas.layer_count() > PLENTY { self.repaint() }
            }
            if let Some(f) = self.menus.fight.take() { self.fight(f) }
            return;
        };
        if !m.todo.is_empty() {
            if self.missing().is_empty() { self.sprites.prepare(&mut self.game.as_mut().expect("still there").todo) }
            return;
        }
        m.battle.update(dt);
        if let Some(e) = m.battle.exit {
            let m = self.game.take().expect("just seen");
            self.out.extend(m.battle.out);
            match self.menus.finished(m.fight, e) { Some(f) => self.fight(f), None => self.repaint() }
        }
    }

    fn at(&self, x: f32, y: f32) -> (f32, f32) { let p = self.screen.px(); (x / p, y / p - self.screen.top()) }
    fn battle(&mut self) -> Option<&mut Battle> { self.game.as_mut().filter(|m| m.todo.is_empty()).map(|m| &mut m.battle) }
    /// Pointer positions are physical pixels.
    pub fn press(&mut self, x: f32, y: f32, touch: bool) {
        let (x, y) = self.at(x, y);
        if self.game.is_none() { self.menus.touch = touch; self.menus.hover((!touch).then_some((x, y))); self.menus.press(x, y) } else if let Some(b) = self.battle() { b.press(x, y, touch) }
    }
    pub fn moved(&mut self, x: f32, y: f32, touch: bool) {
        let (x, y) = self.at(x, y);
        self.menus.hover((!touch).then_some((x, y)));
        if self.game.is_none() { self.menus.moved(x, y) } else if let Some(b) = self.battle() { if !touch { b.by_mouse() } b.moved(x, y) }
    }
    pub fn release(&mut self, x: f32, y: f32) {
        let (x, y) = self.at(x, y);
        if self.game.is_none() { self.menus.release(x, y) } else if let Some(b) = self.battle() { b.release(x, y) }
    }
    /// How far the wheel asks to move on, in physical pixels.
    pub fn wheel(&mut self, x: f32, y: f32, d: f32) { if self.game.is_none() { let ((x, y), d) = (self.at(x, y), d / self.screen.px()); self.menus.wheel(x, y, d) } }
    /// The system took the touch away.
    pub fn cancel(&mut self) { self.menus.cancel(); if let Some(b) = self.battle() { b.cancel(); b.pointer = None } }
    /// The other mouse button: look closer, or call off what was begun.
    pub fn secondary(&mut self, x: f32, y: f32) {
        let (x, y) = self.at(x, y);
        if self.game.is_none() { self.menus.secondary(x, y) } else if let Some(b) = self.battle() { b.cancel() }
    }
    /// Would a click where the mouse is do something?
    pub fn hot(&self) -> bool { match &self.game { Some(m) => m.todo.is_empty() && m.battle.hot(), None => self.menus.hot() } }
    pub fn away(&mut self) { self.menus.hover(None); if let Some(b) = self.battle() { b.away() } }
    pub fn key(&mut self, k: Key) {
        if self.game.is_none() { if k == Key::Escape { self.menus.back() } } else if let Some(b) = self.battle() { b.key(k) }
    }
    /// The answer to `Out::Ask`.
    pub fn answer(&mut self, text: &str) { self.menus.named(text) }

    pub fn offer(&self) -> Option<&update::Release> { self.menus.release.as_ref() }
    /// What the shell read from [`update::FEED`].
    pub fn news(&mut self, feed: &str) { self.menus.release = update::newer(feed, env!("CARGO_PKG_VERSION"), update::Device::this()) }
    /// How much of the new version is here, in percent; 100: it can be installed; below zero: it failed.
    pub fn progress(&mut self, percent: i32) { self.menus.progress(percent) }

    /// What the device should do. Sound that is switched off is already left out.
    pub fn take_out(&mut self) -> Vec<Out> {
        let mut all = std::mem::take(&mut self.out);
        if let Some(m) = &mut self.game { all.append(&mut m.battle.out) }
        all.append(&mut self.menus.out);
        let on = self.menus.data.sound;
        let mut out = Vec::new();
        for o in all {
            match o {
                Out::Music(m) => self.mood = m,
                Out::Sound(..) if !on => {}
                o => out.push(o),
            }
        }
        let mood = if on { self.mood } else { Mood::Silence };
        if self.playing != Some(mood) { self.playing = Some(mood); out.push(Out::Music(mood)) }
        out
    }
    pub fn gpu(&mut self) -> &mut Gpu { &mut self.gpu }
    pub fn describe(&self) -> String { format!("{} | {} quads, {} sprites, {} layers", self.gpu.adapter, self.frame.quads.len(), self.sprites.len(), self.sprites.atlas.layer_count()) }
}

fn loading(c: &mut Canvas, w: f32, done: f32) {
    c.label(label("가운데땅으로 가는 중…", 16.0, 0xc9a24aff).spacing(2.0), w / 2.0, 185.0);
    c.rect([w / 2.0 - 80.0, 208.0, 160.0, 2.0], [0.79, 0.64, 0.29, 0.25]);
    c.rect([w / 2.0 - 80.0, 208.0, 160.0 * done, 2.0], [0.79, 0.64, 0.29, 1.0]);
}
