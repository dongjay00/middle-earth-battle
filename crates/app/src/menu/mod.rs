//! Everything outside a battle. Like a battle it is moved by time and a pointer alone; `page` is what it looks like.
mod decks;
mod desk;
mod library;
mod story;
mod versus;

use crate::update::Release;
use crate::battle::{Config, Exit, Outcome};
use crate::layout::{H, Layout};
use crate::out::{Haptic, Mood, Out, Sfx};
use crate::save::{Data, Deck, deck_of};
use crate::sprites::{Key as Pic, Skin, label};
use crate::ui::{GOLD, PALE, Page, Style, plain};
use meb_domain::{CardId, Faction, HeroId, Setup, ai::Difficulty, story::{CHAPTERS, Chapter}};
use meb_render::Tf;
use std::collections::HashMap;

pub const TUTORIAL: &str = "tutorial";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place { Menu, Versus, Decks, Collection, Credits, Story, Talk { chapter: &'static str, after: bool } }

#[derive(Clone, Debug)]
pub enum Fight { Tutorial, Chapter(&'static Chapter), Quick(Box<Setup>, Difficulty) }
impl Fight {
    pub fn config(&self, seed: u32) -> Config {
        match self {
            Fight::Tutorial => Config::tutorial(),
            Fight::Chapter(c) => Config::chapter(c, seed),
            Fight::Quick(s, level) => Config::new(Setup { seed, ..(**s).clone() }, *level),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Go(Place), Back, Sound, Tutorial, Nothing, Update,
    // versus
    Mine(usize), MyHero(HeroId), MyDeck(Option<String>), Peek, Foe(Option<usize>), FoeHero(Option<HeroId>), Level(Difficulty), First(Option<usize>), Hp(i32), Fight,
    // decks
    Open(String), NewDeck, Rename, Factions, Take(Faction), Hero(HeroId), Own(Option<bool>), Cost(Option<i32>), Add(CardId), Remove(CardId), Fill, Delete, Save,
    // library
    Look(CardId), Close, Tab(Option<Faction>), Link(usize),
    // story
    Pick(usize), Begin, Next, Skip,
}

/// What the player chose for a battle against the computer. None: left to chance.
#[derive(Clone, Debug)]
pub struct Versus { pub mine: usize, pub hero: HeroId, pub deck: Option<String>, pub foe: Option<usize>, pub foe_hero: Option<HeroId>, pub level: Difficulty, pub first: Option<usize>, pub hp: i32 }

pub struct Menus {
    pub data: Data,
    pub at: Place,
    /// Where 돌아가기 leads from the deck editor.
    from: Place,
    pub l: Layout,
    pub page: Page<Act>,
    pub versus: Versus,
    pub deck: Deck,
    own: Option<bool>,
    cost: Option<i32>,
    tab: Option<Faction>,
    pub big: Option<CardId>,
    peek: bool,
    factions: bool,
    pub picked: Option<usize>,
    pub line: usize,
    /// Seconds the current line has been showing.
    said: f32,
    /// A newer version, and how much of it has been fetched.
    pub release: Option<Release>,
    fetched: Option<i32>,
    pub toast: Option<(String, f32)>,
    t: f32,
    seed: u32,
    /// The battle to go to.
    pub fight: Option<Fight>,
    pub out: Vec<Out>,
    scrolls: HashMap<u8, Scroll>,
    press: Option<Press>,
    /// Used with a finger, which can only hold where a mouse has a second button.
    pub touch: bool,
    /// Where the mouse rests.
    pointer: Option<(f32, f32)>,
    embers: crate::motion::Sparks,
    /// Until the next embers.
    glow: f32,
}

#[derive(Clone, Copy, Default)]
struct Scroll { at: f32, v: f32 }
struct Press { from: (f32, f32), last: (f32, f32), age: f32, area: Option<u8>, dragging: bool, done: bool,
    /// The bar beside a list is held, not the list.
    bar: bool }

const INSTALLING: i32 = 101;

impl Menus {
    pub fn new(data: Data, l: Layout, seed: u32) -> Self {
        let first = deck_of(Faction::Gondor);
        let mut m = Menus {
            deck: data.decks.first().cloned().unwrap_or_else(|| blank(Faction::Gondor, seed)),
            data, at: Place::Menu, from: Place::Menu, l, page: Page::default(),
            versus: Versus { mine: 0, hero: first.hero(), deck: None, foe: None, foe_hero: None, level: Difficulty::Normal, first: None, hp: 30 },
            own: None, cost: None, tab: None, big: None, peek: false, factions: false, picked: None, line: 0, said: 0.0, release: None, fetched: None, toast: None, t: 0.0, seed,
            fight: None, out: vec![Out::Music(Mood::Calm)], scrolls: HashMap::new(), press: None, touch: true, pointer: None, embers: Default::default(), glow: 0.0,
        };
        m.lay_out();
        m
    }

    pub fn relayout(&mut self, l: Layout) { self.l = l; self.lay_out() }
    fn sound(&mut self, s: Sfx) { self.out.push(Out::Sound(s, 1.0)) }
    fn save(&mut self) { self.out.push(Out::Save(self.data.json())) }
    fn say(&mut self, t: impl Into<String>) { self.toast = Some((t.into(), 0.0)) }
    /// A random number below n.
    fn chance(&mut self, n: usize) -> usize { self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (self.seed >> 8) as usize % n }

    pub fn go(&mut self, p: Place) {
        if p == Place::Decks { self.from = self.at }
        self.at = p;
        (self.big, self.peek, self.factions, self.picked) = (None, false, false, None);
        self.scrolls.clear();
        self.t = 0.0;
        if let Place::Talk { .. } = p { (self.line, self.said) = (0, 0.0) }
        self.lay_out();
    }

    /// A battle is over: write down how it went and choose where to go. Some: play once more.
    pub fn finished(&mut self, f: Fight, e: Exit) -> Option<Fight> {
        self.out.push(Out::Music(Mood::Calm));
        let won = e.outcome == Some(Outcome::Win);
        match &f {
            Fight::Tutorial => { if won { self.data.clear(TUTORIAL) } self.go(Place::Menu) }
            Fight::Chapter(c) => {
                if won { self.data.wins += 1; self.data.clear(c.id) }
                self.go(if won && !e.again { Place::Talk { chapter: c.id, after: true } } else { Place::Story });
            }
            Fight::Quick(..) => {
                match e.outcome { Some(Outcome::Win) => self.data.wins += 1, Some(Outcome::Draw) => {} _ => self.data.losses += 1 }
                self.go(Place::Versus);
            }
        }
        self.save();
        e.again.then_some(f)
    }

    // ─── time and pointer ───

    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        self.said += dt;
        if let Some(t) = &mut self.toast { t.1 += dt; if t.1 > 1.8 { self.toast = None } }
        for (id, s) in &mut self.scrolls {
            let held = self.press.as_ref().is_some_and(|p| p.area == Some(*id));
            if !held { s.at += s.v * dt; s.v *= (-4.0 * dt).exp() } else { s.v *= (-12.0 * dt).exp() }
            if let Some(a) = self.page.areas.iter().find(|a| a.id == *id) {
                if s.at < 0.0 || s.at > a.max() { s.at = s.at.clamp(0.0, a.max()); if !held { s.v = 0.0 } }
            }
        }
        if self.l.desk && self.at == Place::Menu {
            self.glow -= dt;
            if self.glow <= 0.0 { self.glow = 0.12; self.embers.embers(0.0, H + 4.0, self.l.w, 3) }
            self.embers.step(dt);
        }
        if let Some(p) = &mut self.press {
            p.age += dt;
            if p.age > 0.4 && self.touch && !p.dragging && !p.done && let Some(long) = self.page.under(p.from.0, p.from.1).and_then(|h| h.long.clone()) {
                p.done = true;
                self.out.push(Out::Haptic(Haptic::Light));
                self.act(long);
            }
        }
        self.lay_out();
    }

    pub fn press(&mut self, x: f32, y: f32) {
        let area = self.page.areas.iter().rev().find(|a| crate::layout::inside(a.rect, x, y)).map(|a| a.id);
        // a finger on a moving list stops it, and does nothing else
        let moving = area.and_then(|a| self.scrolls.get(&a)).is_some_and(|s| s.v.abs() > 40.0);
        if let Some(a) = area { self.scrolls.entry(a).or_default().v = 0.0 }
        let bar = self.l.desk && self.page.areas.iter().any(|a| Some(a.id) == area && !a.across && a.max() > 0.0 && x > a.rect[0] + a.rect[2] - 8.0);
        self.press = Some(Press { from: (x, y), last: (x, y), age: 0.0, area, dragging: bar, done: moving, bar });
        self.lay_out();
    }
    pub fn moved(&mut self, x: f32, y: f32) {
        let Some(p) = &mut self.press else { return };
        let Some(a) = p.area.and_then(|id| self.page.areas.iter().find(|a| a.id == id)) else {
            if (x - p.from.0).hypot(y - p.from.1) > 12.0 { p.dragging = true }
            return;
        };
        if p.bar {
            let s = self.scrolls.entry(a.id).or_default();
            (s.at, s.v) = ((s.at + (y - p.last.1) * a.length / a.rect[3]).clamp(0.0, a.max()), 0.0);
            p.last = (x, y);
            return;
        }
        let (d, whole) = if a.across { (x - p.last.0, x - p.from.0) } else { (y - p.last.1, y - p.from.1) };
        if whole.abs() > 6.0 { p.dragging = true }
        if p.dragging && !p.done || p.dragging && p.age < 0.4 {
            let s = self.scrolls.entry(a.id).or_default();
            s.at = (s.at - d).clamp(0.0, a.max());
            s.v = s.v * 0.6 - d * 60.0 * 0.4;
        }
        p.last = (x, y);
    }
    pub fn release(&mut self, x: f32, y: f32) {
        let Some(p) = self.press.take() else { return };
        if !p.dragging && !p.done && let Some(h) = self.page.under(x, y) && self.page.under(p.from.0, p.from.1).is_some_and(|f| f.act == h.act) {
            let act = h.act.clone();
            self.act(act);
        }
        self.lay_out();
    }
    pub fn cancel(&mut self) { self.press = None }
    /// The mouse moved without pressing, or left.
    pub fn hover(&mut self, at: Option<(f32, f32)>) { self.pointer = at }
    /// Is there something to press under the mouse?
    pub fn hot(&self) -> bool { self.pointer.and_then(|(x, y)| self.page.under(x, y)).is_some_and(|h| h.act != Act::Nothing) }
    /// The other mouse button: look closer, or close what is open.
    pub fn secondary(&mut self, x: f32, y: f32) {
        self.press = None;
        if self.big.is_some() || self.peek { self.act(Act::Close) }
        else if let Some(a) = self.page.under(x, y).and_then(|h| h.long.clone()) { self.act(a) }
        self.lay_out();
    }
    /// The wheel, or two fingers on a trackpad: how far to move on.
    pub fn wheel(&mut self, x: f32, y: f32, d: f32) {
        if let Some(a) = self.page.areas.iter().rev().find(|a| crate::layout::inside(a.rect, x, y)) {
            let s = self.scrolls.entry(a.id).or_default();
            s.at = (s.at + d).clamp(0.0, a.max());
        }
        self.lay_out();
    }

    /// Escape or the back button.
    pub fn back(&mut self) {
        if self.big.is_some() || self.peek || self.factions || self.picked.is_some() { self.act(Act::Close) }
        else if self.at == Place::Menu { self.out.push(Out::Leave) }
        else { self.act(Act::Back) }
        self.lay_out();
    }
    /// The player typed a name for the deck.
    pub fn named(&mut self, name: &str) {
        let name: String = name.trim().chars().filter(|c| !c.is_control()).take(16).collect();
        if !name.is_empty() { self.deck.name = name }
        self.lay_out();
    }

    pub fn progress(&mut self, percent: i32) {
        self.fetched = (percent >= 0).then_some(percent.min(100));
        if percent < 0 { self.say("업데이트하지 못했습니다") }
    }

    fn act(&mut self, a: Act) {
        let sound = match a {
            Act::Nothing | Act::Fight | Act::Begin | Act::Add(_) | Act::Save | Act::Next => None,
            Act::Look(_) | Act::Remove(_) | Act::Pick(_) | Act::Peek => Some(Sfx::Page),
            _ => Some(Sfx::Click),
        };
        if let Some(s) = sound && a != Act::Sound { self.sound(s) }
        match a {
            Act::Nothing => {}
            Act::Go(p) => self.go(p),
            Act::Back => { let to = match self.at { Place::Decks => self.from, Place::Talk { .. } => Place::Story, _ => Place::Menu }; self.go(to) }
            Act::Close => (self.big, self.peek, self.factions, self.picked) = (None, false, false, None),
            Act::Sound => { self.data.sound = !self.data.sound; self.out.push(Out::Sound(Sfx::Click, 1.0)); self.save() }
            Act::Update => match (self.release.clone(), self.fetched) {
                (Some(r), None) if r.installs => { self.fetched = Some(0); self.out.push(Out::Update(r.url)) }
                (Some(r), None) => self.out.push(Out::Link(r.url)),
                // not by itself: the player may be in the middle of a battle by the time it is here
                (Some(_), Some(100)) => { self.fetched = Some(INSTALLING); self.out.push(Out::Install) }
                _ => {}
            },
            Act::Tutorial => self.fight = Some(Fight::Tutorial),
            Act::Look(c) => self.big = Some(c),
            Act::Tab(f) => { self.tab = f; self.scrolls.clear() }
            Act::Link(i) => self.out.push(Out::Link(crate::assets::CREDITS[i].4.into())),
            a @ (Act::Mine(_) | Act::MyHero(_) | Act::MyDeck(_) | Act::Peek | Act::Foe(_) | Act::FoeHero(_) | Act::Level(_) | Act::First(_) | Act::Hp(_) | Act::Fight) => self.versus_act(a),
            a @ (Act::Pick(_) | Act::Begin | Act::Next | Act::Skip) => self.story_act(a),
            a => self.deck_act(a),
        }
    }

    // ─── what it looks like ───

    fn scrolled(&self, id: u8) -> f32 { self.scrolls.get(&id).map_or(0.0, |s| s.at) }

    fn lay_out(&mut self) {
        let mut p = Page::default();
        p.desk = self.l.desk;
        p.over = self.pointer.filter(|_| self.l.desk && self.press.as_ref().is_none_or(|p| !p.dragging));
        p.down = self.press.as_ref().filter(|p| !p.dragging).map(|p| p.from);
        match self.at {
            Place::Menu if self.l.desk => self.desk_title(&mut p),
            Place::Versus if self.l.desk => self.desk_versus(&mut p),
            Place::Decks if self.l.desk => self.desk_decks(&mut p),
            Place::Collection if self.l.desk => self.desk_collection(&mut p),
            Place::Credits if self.l.desk => self.desk_credits(&mut p),
            Place::Menu => self.title(&mut p),
            Place::Versus => self.versus_page(&mut p),
            Place::Decks => self.deck_page(&mut p),
            Place::Collection => self.collection(&mut p),
            Place::Credits => self.credits(&mut p),
            Place::Story => self.map(&mut p),
            Place::Talk { chapter, after } => self.talk(&mut p, Chapter::find(chapter).expect("a chapter"), after),
        }
        if let Some(c) = self.big {
            p.cover(&self.l, 0.85, Act::Close);
            let (y, s) = if self.l.desk { (194.0, 1.1) } else { (176.0, 1.45) };
            p.pic(Pic::Card(c), Tf::at(self.l.w / 2.0, y).scale(s), 1.0);
            p.tint(Pic::Digit(char::from(b'0' + c.def().cost.clamp(0, 9) as u8)), Tf::at(self.l.w / 2.0 - 59.0 * s, y - 87.5 * s).scale(18.0 * s), [1.0; 3], 1.0);
            if self.at == Place::Decks && !self.l.desk {
                let name = format!("덱에 넣기 ({}/{})", self.copies(c), meb_domain::deck::max_copies(c.def()));
                p.button([self.l.w / 2.0 - 80.0, 344.0, 160.0, 30.0], &name, Style::Gold, Act::Add(c));
            }
            if self.l.desk { p.text(plain("클릭하면 닫힙니다", 7.0, PALE), self.l.w / 2.0, 330.0) } else { p.text(plain("아무 곳이나 누르면 닫힙니다", 10.5, PALE), self.l.w / 2.0, 387.0) }
        }
        if let Some((text, age)) = &self.toast {
            let small = self.l.desk;
            let l = label(text, if small { 8.0 } else { 12.5 }, GOLD);
            let (w, k) = (l.wide() + 36.0, crate::motion::out(age / 0.15) * 4.0);
            let h = if small { 20.0 } else { 32.0 };
            p.boxed(Skin::Dark, [self.l.w / 2.0 - w / 2.0, H - 38.0 - h / 2.0 - k, w, h]);
            p.text(l, self.l.w / 2.0, H - 38.0 - k);
        }
        self.page = p;
    }

    fn title(&self, p: &mut Page<Act>) {
        let (l, mid) = (&self.l, self.l.w / 2.0);
        p.pic(Pic::Art("bg_menu", l.w.ceil() as u16, H as u16, 0), Tf::at(0.0, 0.0), 1.0);
        p.rect([0.0, 0.0, l.w, H], [0.05, 0.035, 0.024, 0.69]);
        let rise = 14.0 * (1.0 - crate::motion::out(self.t / 0.7));
        p.text(label("THE WAR OF THE RING", 11.5, 0xc9a24aff).face(crate::sprites::Face::Number).spacing(6.0), mid, 58.0 + rise);
        p.text(label("가운데땅 전투", 50.0, GOLD).stroke(0x2a1606ff, 5.0).spacing(8.0), mid, 98.0 + rise);
        p.pic(Pic::Rule, Tf::at(mid, 136.0 + rise), 1.0);
        p.text(label("반지 전쟁의 카드 연대기", 13.5, 0xe6d3a8ff).spacing(5.0), mid, 153.0 + rise);
        let done = CHAPTERS.iter().filter(|c| self.data.has_cleared(c.id)).count();
        let items = [
            ("튜토리얼", if self.data.has_cleared(TUTORIAL) { "규칙 다시 익히기 · 완료".into() } else { "처음이라면 여기부터".to_string() }, Act::Tutorial),
            ("스토리", format!("『호빗』·『반지의 제왕』 · {done}/{}장", CHAPTERS.len()), Act::Go(Place::Story)),
            ("1인 대전", "컴퓨터와 겨루기".into(), Act::Go(Place::Versus)),
            ("덱 편집", "나만의 30장 덱 만들기".into(), Act::Go(Place::Decks)),
            ("카드 도감", format!("{}장의 카드", library::shown().count()), Act::Go(Place::Collection)),
            ("그림 출처", "퍼블릭 도메인 삽화 목록".into(), Act::Go(Place::Credits)),
        ];
        let w = ((l.w - l.inset[0] - l.inset[1] - 60.0) / 3.0).min(200.0);
        for (i, (name, sub, act)) in items.into_iter().enumerate() {
            let r = [mid + (i % 3) as f32 * (w + 10.0) - 1.5 * w - 10.0, 190.0 + (i / 3) as f32 * 76.0 + rise * 1.6, w, 66.0];
            let y = r[1] + p.down.filter(|d| crate::layout::inside(r, d.0, d.1)).map_or(0.0, |_| 2.0);
            p.boxed(Skin::Leather, [r[0], y, w, r[3]]);
            p.text(label(name, 19.0, GOLD).stroke(0x00000099, 2.0).spacing(3.0), r[0] + w / 2.0, y + 26.0);
            p.text(plain(sub, 10.0, PALE), r[0] + w / 2.0, y + 48.0);
            p.hit(r, name, act);
        }
        p.button([l.w - l.inset[1].max(14.0) - 92.0, 12.0, 92.0, 26.0], if self.data.sound { "♪ 소리 켜짐" } else { "♪ 소리 꺼짐" }, Style::Leather, Act::Sound);
        if let Some(name) = self.offer_name() { p.button([l.inset[0].max(14.0), 12.0, 132.0, 26.0], &name, Style::Gold, Act::Update) }
        p.text(plain(self.footer(), 9.6, 0xa8916aff), mid, 386.0);
    }
    /// The button for a new version, if there is one.
    fn offer_name(&self) -> Option<String> {
        let r = self.release.as_ref()?;
        Some(match self.fetched { Some(INSTALLING) => "설치하는 중".into(), Some(100) => "지금 설치".into(), Some(n) => format!("받는 중 {n}%"), None => format!("새 버전 {} 받기", r.version) })
    }
    fn footer(&self) -> String { format!("비상업 팬 프로젝트 · J.R.R. 톨킨의 작품에 바칩니다 · 전적 {}승 {}패 · v{}", self.data.wins, self.data.losses, env!("CARGO_PKG_VERSION")) }
}

fn blank(f: Faction, id: u32) -> Deck {
    Deck { id: format!("d{id}"), name: format!("나의 {} 덱", crate::words::faction(f)), faction: f, hero: deck_of(f).hero(), cards: Vec::new() }
}
/// Cards with how many there are of each, cheapest first.
fn counted(cards: &[CardId]) -> Vec<(CardId, usize)> {
    let mut v: Vec<(CardId, usize)> = Vec::new();
    for c in cards { match v.iter_mut().find(|x| x.0 == *c) { Some(x) => x.1 += 1, None => v.push((*c, 1)) } }
    v.sort_by_key(|(c, _)| (c.def().cost, c.def().name));
    v
}
