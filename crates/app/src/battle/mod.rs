//! A battle as the player sees it.
//!
//! The rules answer an action at once with everything that happens; the screen follows behind. `real` is where the
//! game is, `view` is what is shown, and in between lies a queue of events, each played as a short script of cues.
//! Nothing here draws or reads a clock: `update` moves time on, `view.rs` paints whatever state this is in.

mod input;
mod view;

use crate::layout::{H, Layout, Rect, around};
use crate::motion::{LUNGE_HIT, Mover, Pose, Spark, Sparks};
use crate::out::{Haptic, Mood, Out, Sfx};
use meb_domain::ai::{Difficulty, choose_action};
use meb_domain::story::{self, Chapter};
use meb_domain::tutorial::{self, Focus, Step, Wait};
use meb_domain::{Action, AoeStyle, CardId, Event, GameState, PlayerId, Ref, Rng, Setup, ShotStyle, Stamped, Uid, Winner, apply, create, game};
use std::collections::{HashMap, VecDeque};

pub use input::{Button, Do, Key, Mode, Source};

pub const ME: PlayerId = 0;
pub const FOE: PlayerId = 1;

#[derive(Clone, Debug)]
pub struct Config {
    pub setup: Setup,
    pub level: Difficulty,
    pub title: Option<&'static str>,
    pub goal: &'static str,
    /// Shown under 승리.
    pub win_text: Option<&'static str>,
    pub tutorial: bool,
}

impl Config {
    pub fn new(setup: Setup, level: Difficulty) -> Self { Config { setup, level, title: None, goal: "", win_text: None, tutorial: false } }
    pub fn chapter(c: &'static Chapter, seed: u32) -> Self {
        Config { title: Some(c.title), goal: c.goal, ..Self::new(c.setup(seed), c.level) }
    }
    pub fn tutorial() -> Self {
        Config {
            title: Some(tutorial::TITLE), goal: tutorial::GOAL, tutorial: true, win_text: Some("이제 가운데땅으로 나설 준비가 되었습니다."),
            ..Self::new(tutorial::setup(), Difficulty::Easy)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Win, Lose, Draw }

/// How the player left. A battle that was decided stays decided, whichever button was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exit {
    /// None: given up before the end.
    pub outcome: Option<Outcome>,
    /// Play the same battle once more.
    pub again: bool,
}

/// Every piece that moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Id { Unit(Uid), Card(Uid), Back(Uid), Hero(PlayerId), Power(PlayerId), Place(PlayerId), Cast }

/// What is shown enlarged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look { Card(CardId, Option<Uid>), Hero(PlayerId) }

#[derive(Clone, Debug)]
pub struct Banner { pub text: String, pub sub: &'static str, pub age: f32 }

#[derive(Clone, Copy, Debug)]
pub struct Cast { pub card: CardId, pub player: PlayerId }

#[derive(Clone, Debug)]
pub struct Float { pub x: f32, pub y: f32, pub text: String, pub color: u32, pub age: f32 }

#[derive(Clone, Copy, Debug)]
pub struct Bolt { pub from: (f32, f32), pub to: (f32, f32), pub look: Spark, pub arrow: bool, pub age: f32 }
pub const BOLT_TIME: f32 = 0.3;

/// Light washing over the table.
#[derive(Clone, Copy, Debug)]
pub struct Flash { pub color: [f32; 3], pub y: f32, pub age: f32 }

/// One thing the script does.
enum Cue {
    Rest,
    Show(Box<GameState>),
    Out(Out),
    Banner(Option<(String, &'static str)>),
    Cast(Option<(CardId, PlayerId, Uid)>),
    Note(PlayerId, CardId),
    Float(Ref, String, u32),
    Burst(Ref, Spark, usize),
    BurstAt(Id, Spark, usize),
    Bolt(Ref, Ref, Spark, bool),
    Wash(AoeStyle, PlayerId),
    Lunge(Ref, Ref),
    Shake(Ref),
    Pop(Id),
    Fade(Id),
    Quake(f32),
    Deal(Vec<Uid>),
    TurnUp,
    Over(Outcome),
}

/// Cues with the time each waits after the one before.
#[derive(Default)]
struct Script { cues: VecDeque<(f32, Cue)>, wait: f32 }
impl Script {
    fn cue(&mut self, c: Cue) -> &mut Self { self.cues.push_back((std::mem::take(&mut self.wait), c)); self }
    fn wait(&mut self, s: f32) -> &mut Self { self.wait += s; self }
    fn sound(&mut self, s: Sfx) -> &mut Self { self.cue(Cue::Out(Out::Sound(s, 1.0))) }
    fn haptic(&mut self, h: Haptic) -> &mut Self { self.cue(Cue::Out(Out::Haptic(h))) }
    fn end(&mut self) { if self.wait > 0.0 { self.cue(Cue::Rest); } }
}

pub struct Battle {
    pub cfg: Config,
    pub real: GameState,
    pub view: GameState,
    queue: VecDeque<Stamped>,
    script: Script,
    clock: f32,
    /// The screen is still catching up.
    pub busy: bool,
    think: f32,
    rng: Rng,
    pub t: f32,
    pub l: Layout,

    pub mode: Mode,
    pub pointer: Option<(f32, f32)>,
    touch: bool,
    /// Where the held unit would stand.
    pub gap: Option<usize>,
    pub look: Option<Look>,
    hovering: Option<(Look, f32)>,
    pub ask_quit: bool,
    pub toast: Option<(String, f32)>,
    pub exit: Option<Exit>,

    pub movers: HashMap<Id, Mover>,
    pub banner: Option<Banner>,
    pub cast: Option<Cast>,
    pub history: Vec<(PlayerId, CardId)>,
    /// The opening hand while it lies on the table.
    pub deal: Vec<Uid>,
    hurry: bool,
    /// Where my last card was when it was played, for the unit to come from.
    played: Option<Pose>,
    pub sparks: Sparks,
    pub floats: Vec<Float>,
    pub bolts: Vec<Bolt>,
    pub flash: Option<Flash>,
    pub quake: f32,
    pub over: Option<Outcome>,
    pub over_age: f32,

    step: usize,
    shown: usize,
    coach_closed: bool,
    pub out: Vec<Out>,
}

impl Battle {
    pub fn new(cfg: Config, l: Layout) -> Self {
        let (real, events) = create(&cfg.setup);
        let view = events.first().map_or_else(|| real.clone(), |e| e.after.clone());
        let rng = Rng(cfg.setup.seed ^ 0x5bd1_e995);
        let mut b = Battle {
            cfg, real, view, queue: events.into(), script: Script::default(), clock: 0.0, busy: true, think: 0.0, rng, t: 0.0, l,
            mode: Mode::Idle, pointer: None, touch: false, gap: None, look: None, hovering: None, ask_quit: false, toast: None, exit: None,
            movers: HashMap::new(), banner: None, cast: None, history: Vec::new(), deal: Vec::new(), hurry: false, played: None,
            sparks: Sparks::default(), floats: Vec::new(), bolts: Vec::new(), flash: None, quake: 0.0, over: None, over_age: 0.0,
            step: 0, shown: 0, coach_closed: false, out: vec![Out::Music(Mood::Battle)],
        };
        b.arrange();
        b
    }

    pub fn relayout(&mut self, l: Layout) { self.l = l; self.arrange() }

    pub fn my_turn(&self) -> bool { !self.busy && self.view.active == ME && self.view.winner.is_none() && self.over.is_none() }

    /// Do something, if the rules (and the tutorial) allow it. The screen follows on its own.
    pub fn dispatch(&mut self, a: Action) -> bool {
        let step = self.lesson().filter(|_| self.real.active == ME);
        if let Some(s) = step && !s.allows(&self.real, a) { self.say_hint(); return false }
        let Some(events) = apply(&mut self.real, a) else { return false };
        if step.is_some_and(|s| s.done(&self.real)) { self.next_step() }
        self.queue.extend(events);
        self.busy = true;
        true
    }

    // ─── time ───────────────────────────────────────────────

    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        self.clock += if self.hurry { dt * 4.0 } else { dt };
        while self.busy {
            if let Some((wait, _)) = self.script.cues.front() {
                if self.clock < *wait { break }
                let (wait, cue) = self.script.cues.pop_front().expect("just seen");
                self.clock -= wait;
                self.run(cue);
            } else if let Some(e) = self.queue.pop_front() {
                self.stage(e);
                self.script.end();
            } else {
                self.caught_up();
            }
        }
        if !self.busy { self.clock = 0.0; self.foe_thinks(dt) }

        let step = if self.hurry { dt * 4.0 } else { dt };
        self.arrange();
        for m in self.movers.values_mut() { m.step(step) }
        self.sparks.step(dt);
        self.floats.retain_mut(|f| { f.age += dt; f.age < 1.1 });
        self.bolts.retain_mut(|b| { b.age += dt; b.age < BOLT_TIME });
        if let Some(f) = &mut self.flash { f.age += dt; if f.age > 0.55 { self.flash = None } }
        if let Some(b) = &mut self.banner { b.age += dt }
        if let Some(t) = &mut self.toast { t.1 += dt; if t.1 > 1.5 { self.toast = None } }
        self.quake *= (-8.0 * dt).exp();
        if self.over.is_some() { self.over_age += dt }
        self.dwell(dt);
    }

    fn caught_up(&mut self) {
        self.busy = false;
        self.view = self.real.clone();
        self.think = 0.45;
        // the coach moves on only once the action has played out
        if self.my_turn() {
            while let Some(s) = self.lesson() && matches!(s.wait, Wait::Act { .. }) && !s.can(&self.real, |_| true) { self.next_step() }
        }
        self.shown = self.step;
    }

    fn foe_thinks(&mut self, dt: f32) {
        if self.real.active != FOE || self.real.over() || self.ask_quit { return }
        self.think -= dt;
        if self.think > 0.0 { return }
        let a = if self.cfg.tutorial { tutorial::foe_action(&self.real, &mut self.rng) } else { choose_action(&self.real, self.cfg.level, &mut self.rng) };
        if !self.dispatch(a) { self.dispatch(Action::End); }
    }

    // ─── events → scripts ───────────────────────────────────

    fn stage(&mut self, e: Stamped) {
        let Stamped { event, after } = e;
        let mut s = std::mem::take(&mut self.script);
        let show = Cue::Show(Box::new(after));
        match event {
            Event::Start { first } => self.stage_opening(&mut s, first, show),
            Event::Turn { player } => {
                let mine = player == ME;
                s.cue(show).cue(Cue::Banner(Some((if mine { "당신의 차례" } else { "상대의 차례" }.into(), ""))));
                if mine { s.sound(Sfx::Horn).haptic(Haptic::Light); } else { s.sound(Sfx::Page); }
                s.wait(if mine { 0.95 } else { 0.7 }).cue(Cue::Banner(None)).wait(0.1);
            }
            Event::Draw { player, burned, .. } => {
                s.cue(show).sound(Sfx::Draw);
                if burned { s.cue(Cue::Float(Ref::Hero(player), "카드가 불탔습니다".into(), 0xffb36bff)).wait(0.4); }
                s.wait(if player == ME { 0.26 } else { 0.14 });
            }
            Event::Fatigue { player, amount } => {
                s.cue(show).cue(Cue::Float(Ref::Hero(player), format!("탈진 {amount}"), 0xff8a7aff)).wait(0.4);
            }
            Event::Play { player, uid, card, .. } => {
                let def = card.def();
                s.cue(Cue::Note(player, card));
                if player == ME && def.is_unit() {
                    s.cue(show).sound(Sfx::Play);
                } else {
                    s.cue(Cue::Cast(Some((card, player, uid)))).cue(show).sound(if player == ME { Sfx::Spell } else { Sfx::Page });
                    s.wait(if player == FOE { 1.1 } else { 0.62 });
                    if !def.is_unit() { s.cue(Cue::BurstAt(Id::Cast, if def.is_location() { Spark::Gold } else { Spark::Light }, 60)); }
                    if player == FOE && def.is_spell() { s.sound(Sfx::Spell); }
                    s.cue(Cue::Cast(None)).wait(0.12);
                }
            }
            Event::Summon { uid, .. } => {
                let u = Ref::Unit(uid);
                s.cue(show).wait(0.24).sound(Sfx::Summon).cue(Cue::Burst(u, Spark::Dust, 26)).cue(Cue::Quake(2.0)).cue(Cue::Pop(Id::Unit(uid))).wait(0.12);
            }
            Event::Attack { src, dst } => {
                s.cue(Cue::Lunge(src, dst)).sound(Sfx::Whoosh).wait(LUNGE_HIT);
                s.cue(show).haptic(Haptic::Medium).cue(Cue::Burst(dst, Spark::Dust, 22)).cue(Cue::Burst(dst, Spark::Blood, 8)).cue(Cue::Quake(3.0));
            }
            Event::Damage { target, amount, blocked, .. } => {
                if blocked {
                    s.sound(Sfx::Block).cue(Cue::Float(target, "가호!".into(), 0xffe9a0ff)).cue(Cue::Burst(target, Spark::Gold, 26));
                } else {
                    s.sound(if amount >= 5 { Sfx::BigHit } else { Sfx::Hit });
                    s.cue(Cue::Float(target, format!("-{amount}"), 0xff6a55ff)).cue(Cue::Burst(target, Spark::Ember, 14)).cue(Cue::Shake(target));
                    if amount >= 5 { s.cue(Cue::Quake(7.0)); }
                    if target == Ref::Hero(ME) { s.haptic(Haptic::Heavy); }
                }
                s.cue(show).wait(0.14);
            }
            Event::Heal { target, amount } => {
                s.sound(Sfx::Heal).cue(Cue::Float(target, format!("+{amount}"), 0x9dffabff)).cue(Cue::Burst(target, Spark::Heal, 20)).cue(show).wait(0.18);
            }
            Event::Armor { player, amount } => {
                s.sound(Sfx::Block).cue(Cue::Float(Ref::Hero(player), format!("방어도 +{amount}"), 0xd8dde4ff)).cue(show).wait(0.2);
            }
            Event::Buff { uid, .. } => {
                let u = Ref::Unit(uid);
                s.cue(show).sound(Sfx::Buff).cue(Cue::Pop(Id::Unit(uid))).cue(Cue::Burst(u, Spark::Gold, 16)).wait(0.17);
            }
            Event::Keyword { uid, .. } => {
                s.cue(show).cue(Cue::Pop(Id::Unit(uid))).cue(Cue::Burst(Ref::Unit(uid), Spark::Light, 12)).wait(0.15);
            }
            Event::Stun { uid } => { s.cue(show).sound(Sfx::Block).cue(Cue::Burst(Ref::Unit(uid), Spark::Water, 20)).wait(0.2); }
            Event::Death { uid, .. } => {
                let u = Ref::Unit(uid);
                s.sound(Sfx::Death).cue(Cue::Burst(u, Spark::Ash, 34)).cue(Cue::Fade(Id::Unit(uid))).wait(0.34).cue(show).wait(0.05);
            }
            Event::Projectile { from, to, style } => {
                let (sfx, look) = match style {
                    ShotStyle::Arrow => (Sfx::Arrow, Spark::Gold),
                    ShotStyle::Fire => (Sfx::Fire, Spark::Ember),
                    ShotStyle::Shadow => (Sfx::Shadow, Spark::Shadow),
                    ShotStyle::Light => (Sfx::Spell, Spark::Light),
                };
                s.sound(sfx).cue(Cue::Bolt(from, to, look, style == ShotStyle::Arrow)).wait(BOLT_TIME).cue(show);
            }
            Event::Aoe { player, style } => {
                s.sound(match style { AoeStyle::Fire => Sfx::Fire, AoeStyle::Shadow => Sfx::Shadow, AoeStyle::Quake => Sfx::BigHit, _ => Sfx::Spell });
                s.cue(Cue::Wash(style, player)).cue(Cue::Quake(if matches!(style, AoeStyle::Fire | AoeStyle::Quake) { 8.0 } else { 3.0 })).wait(0.34).cue(show);
            }
            Event::Trigger { uid } => { s.cue(show).cue(Cue::Pop(Id::Unit(uid))).wait(0.22); }
            Event::Power { player, .. } => {
                s.cue(show).sound(Sfx::Spell).cue(Cue::Pop(Id::Power(player))).cue(Cue::BurstAt(Id::Power(player), Spark::Gold, 20)).wait(0.26);
            }
            Event::Corruption { player, amount, .. } => {
                s.cue(show);
                if amount > 0 { s.sound(Sfx::Corruption).cue(Cue::Burst(Ref::Hero(player), Spark::Shadow, 18)); }
                let (text, color) = if amount > 0 { (format!("타락 +{amount}"), 0xc89affff) } else { ("타락 정화".into(), 0x9dffabff) };
                s.cue(Cue::Float(Ref::Hero(player), text, color)).wait(0.24);
            }
            Event::Corrupted { player } => {
                let text = if player == ME { "반지의 유혹에 굴복했다!" } else { "적이 타락에 삼켜졌다!" };
                s.cue(show).sound(Sfx::Shadow).cue(Cue::Quake(10.0)).cue(Cue::Burst(Ref::Hero(player), Spark::Shadow, 70)).cue(Cue::Wash(AoeStyle::Shadow, 1 - player));
                s.cue(Cue::Banner(Some((text.into(), "타락이 가득 차 영웅이 8의 피해를 받습니다")))).wait(1.4).cue(Cue::Banner(None));
            }
            Event::Location { player, .. } => { s.cue(show).cue(Cue::Pop(Id::Place(player))).cue(Cue::BurstAt(Id::Place(player), Spark::Gold, 18)).wait(0.3); }
            Event::LocationEnd { player, .. } => { s.cue(Cue::BurstAt(Id::Place(player), Spark::Ash, 24)).cue(Cue::Fade(Id::Place(player))).wait(0.2).cue(show); }
            Event::Bounce { .. } | Event::Steal { .. } => { s.cue(show).sound(Sfx::Whoosh).wait(0.28); }
            Event::Discard { player, card } => {
                s.cue(Cue::Cast(Some((card, player, 0)))).cue(show).sound(Sfx::Fire).wait(0.8).cue(Cue::BurstAt(Id::Cast, Spark::Ash, 50)).cue(Cue::Cast(None));
                s.cue(Cue::Float(Ref::Hero(player), "카드를 잃었다".into(), 0xe6d3a8ff)).wait(0.1);
            }
            Event::Banner { text, sub } => {
                s.cue(show).sound(Sfx::Page).cue(Cue::Banner(Some((text, sub)))).wait(1.7).cue(Cue::Banner(None)).wait(0.1);
            }
            Event::GameOver { winner, survived } => {
                let outcome = match winner { Winner::Player(ME) => Outcome::Win, Winner::Player(_) => Outcome::Lose, Winner::Draw => Outcome::Draw };
                s.cue(show).wait(0.3);
                if !survived {
                    for p in [ME, FOE].into_iter().filter(|p| winner != Winner::Player(*p)) {
                        let h = Ref::Hero(p);
                        s.sound(Sfx::BigHit).cue(Cue::Shake(h)).cue(Cue::Quake(10.0)).wait(0.5);
                        s.sound(Sfx::Death).cue(Cue::Burst(h, Spark::Ash, 110)).cue(Cue::Burst(h, Spark::Ember, 60)).cue(Cue::Fade(Id::Hero(p))).wait(0.8);
                    }
                }
                let won = outcome == Outcome::Win;
                s.sound(if won { Sfx::Victory } else { Sfx::Defeat }).haptic(if won { Haptic::Good } else { Haptic::Bad }).cue(Cue::Over(outcome));
            }
        }
        self.script = s;
    }

    /// Who goes first, then the opening hands: mine is dealt face down on the table, turned over and taken up.
    fn stage_opening(&mut self, s: &mut Script, first: PlayerId, show: Cue) {
        let mut dealt = None;
        while self.queue.front().is_some_and(|e| !matches!(e.event, Event::Turn { .. })) { dealt = self.queue.pop_front() }
        let (text, sub) = if first == ME {
            ("당신이 먼저 시작합니다", "상대는 후공 보상으로 「희망의 불씨」를 받습니다")
        } else {
            ("상대가 먼저 시작합니다", "후공 보상으로 「희망의 불씨」를 받습니다")
        };
        s.cue(show).wait(0.25).sound(Sfx::Page).cue(Cue::Banner(Some((text.into(), sub)))).wait(1.5).cue(Cue::Banner(None)).wait(0.2);
        let Some(dealt) = dealt else { return };
        let mine: Vec<Uid> = dealt.after.players[ME].hand.iter().map(|c| c.uid).collect();
        let n = mine.len();
        s.cue(Cue::Deal(mine)).cue(Cue::Show(Box::new(dealt.after)));
        for _ in 0..n { s.sound(Sfx::Draw).wait(DEAL_GAP); }
        s.wait(0.45).cue(Cue::TurnUp).sound(Sfx::Page).wait(1.7).cue(Cue::Deal(Vec::new())).sound(Sfx::Whoosh).wait(0.55);
    }

    fn run(&mut self, cue: Cue) {
        match cue {
            Cue::Rest => {}
            Cue::Show(s) => { self.view = *s; self.arrange() }
            Cue::Out(o) => self.out.push(o),
            Cue::Banner(b) => self.banner = b.map(|(text, sub)| Banner { text, sub, age: 0.0 }),
            Cue::Cast(None) => { self.cast = None; self.movers.remove(&Id::Cast); }
            Cue::Cast(Some((card, player, uid))) => {
                let l = &self.l;
                let held = self.movers.get(&Id::Card(uid)).map(Mover::pose);
                let from = held.unwrap_or(if player == ME { Pose::new(l.cx, H, 0.4).fade(0.0) } else { Pose::new(l.cx - 140.0, 0.0, 0.4).fade(0.0) });
                let mut m = Mover::new(from);
                let (x, y) = l.cast(player);
                m.glide(Pose::new(x, y, l.s.cast), 0.3, 0.0);
                self.movers.insert(Id::Cast, m);
                self.cast = Some(Cast { card, player });
            }
            Cue::Note(p, c) => {
                self.history.push((p, c));
                if self.history.len() > self.l.past_room() { self.history.remove(0); }
            }
            Cue::Float(r, text, color) => {
                let (x, y) = self.spot(r);
                // numbers that rise at the same time are set apart
                let near = self.floats.iter().filter(|f| f.age < 0.35 && (f.x - x).abs() < 30.0 && (f.y - y).abs() < 60.0).count();
                self.floats.push(Float { x, y: y + near as f32 * 20.0, text, color, age: 0.0 });
            }
            Cue::Burst(r, look, n) => { let (x, y) = self.spot(r); self.sparks.burst(x, y, look, n, 26.0) }
            Cue::BurstAt(id, look, n) => if let Some(p) = self.movers.get(&id).map(Mover::pose) {
                self.sparks.burst(p.x, p.y, look, n, if id == Id::Cast { 130.0 } else { 20.0 })
            },
            Cue::Bolt(from, to, look, arrow) => self.bolts.push(Bolt { from: self.spot(from), to: self.spot(to), look, arrow, age: 0.0 }),
            Cue::Wash(style, player) => {
                let look = match style {
                    AoeStyle::Fire => Spark::Ember, AoeStyle::Flood => Spark::Water, AoeStyle::Shadow => Spark::Shadow,
                    AoeStyle::Light => Spark::Light, AoeStyle::Quake => Spark::Dust,
                };
                // light is for one's own side, everything else falls on the enemy
                let y = self.l.row[if style == AoeStyle::Light { player } else { 1 - player }];
                self.flash = Some(Flash { color: look.color(), y, age: 0.0 });
                for i in 0..8 { self.sparks.burst(self.l.mat[0] + self.l.mat[2] * (i as f32 + 0.5) / 8.0, y, look, 16, 40.0) }
            }
            Cue::Lunge(a, b) => { let (x, y) = self.spot(b); if let Some(m) = self.movers.get_mut(&id_of(a)) { m.lunge(x, y) } }
            Cue::Shake(r) => if let Some(m) = self.movers.get_mut(&id_of(r)) { m.shake() },
            Cue::Pop(id) => if let Some(m) = self.movers.get_mut(&id) { m.pop() },
            Cue::Fade(id) => if let Some(m) = self.movers.get_mut(&id) {
                let p = m.pose();
                m.glide(Pose { s: p.s * 0.72, r: 5.0, o: 0.0, ..p }, 0.34, 0.0);
                m.fading = true;
            },
            Cue::Quake(k) => self.quake = self.quake.max(k),
            Cue::Deal(v) => { self.hurry &= !v.is_empty(); self.deal = v }
            Cue::TurnUp => for uid in &self.deal { if let Some(m) = self.movers.get_mut(&Id::Card(*uid)) { m.turn_to = 1.0 } },
            Cue::Over(o) => { self.over = Some(o); self.mode = Mode::Idle; self.ask_quit = false; self.look = None }
        }
    }

    // ─── where everything belongs ───────────────────────────

    /// Send every piece shown towards its place; pieces that are new appear, pieces that are gone are dropped.
    fn arrange(&mut self) {
        let l = &self.l;
        let over = self.eager();
        let mut want: Vec<(Id, Pose, Pose, f32, f32)> = Vec::with_capacity(48);
        for p in [ME, FOE] {
            let pl = &self.view.players[p];
            let at = |(x, y): (f32, f32), s: f32| Pose::new(x, y, s);
            for (id, pose) in [(Id::Hero(p), at(l.hero[p], l.s.hero)), (Id::Power(p), at(l.power[p], l.s.power))] { want.push((id, pose, pose, 0.3, 0.0)) }
            if pl.location.is_some() {
                let to = at(l.place[p], l.s.place);
                want.push((Id::Place(p), to, Pose { s: to.s * 1.6, o: 0.0, ..to }, 0.34, 0.0));
            }
            let gap = self.gap.filter(|_| p == ME);
            for (i, u) in pl.board.iter().enumerate() {
                let mut to = at(l.unit(p, i, pl.board.len(), gap), l.s.unit);
                if over == Some(Ref::Unit(u.uid)) { (to.y, to.s) = (to.y - 4.4, to.s * 1.04) }
                let drop = Pose { y: to.y - 34.0, s: l.s.unit * 1.5, o: 0.0, ..to };
                let from = self.played.filter(|_| p == ME && !self.movers.contains_key(&Id::Unit(u.uid))).map_or(drop, |q| Pose { s: q.s * 0.9, ..q });
                want.push((Id::Unit(u.uid), to, from, 0.3, 0.0));
            }
        }
        let n = self.view.players[FOE].hand.len();
        let deck = |p: PlayerId| Pose::new(l.deck[p].0, l.deck[p].1, l.s.pile);
        for (i, c) in self.view.players[FOE].hand.iter().enumerate() {
            let (x, y, r) = l.foe_hand(i, n);
            want.push((Id::Back(c.uid), Pose::new(x, y, l.s.back).rot(r), deck(FOE).rot(90.0), 0.4, 0.0));
        }
        let (held, focus) = (self.held(), self.focus());
        let hand: Vec<Uid> = self.view.players[ME].hand.iter().map(|c| c.uid).filter(|u| Some(*u) != held).collect();
        for (i, uid) in hand.iter().enumerate() {
            let (x, y, r) = l.hand(i, hand.len());
            let (to, dur, delay) = if let Some(k) = self.deal.iter().position(|d| d == uid) {
                let (x, y) = l.deal(k, self.deal.len());
                (Pose::new(x, y, l.s.deal), 0.5, k as f32 * DEAL_GAP)
            } else if focus == Some(*uid) {
                { let (x, y) = l.focus(x); (Pose::new(x, y, l.s.focus), 0.16, 0.0) }
            } else {
                (Pose::new(x, y, l.s.hand).rot(r), 0.34, 0.0)
            };
            want.push((Id::Card(*uid), to, deck(ME).rot(-20.0), dur, delay));
        }

        let deal = &self.deal;
        let mut fresh = false;
        for (id, to, from, dur, delay) in &want {
            let m = self.movers.entry(*id).or_insert_with(|| {
                fresh |= matches!(id, Id::Unit(_));
                let mut m = Mover::new(*from);
                if let Id::Card(u) = id && deal.contains(u) { (m.face, m.turn_to) = (0.0, 0.0) }
                m
            });
            if !m.fading { m.glide(*to, *dur, *delay) }
        }
        if fresh { self.played = None }
        if let Some(uid) = held {
            let to = if let (Mode::Aim { .. }, _) | (_, None) = (self.mode, self.pointer) {
                Pose::new(l.aside.0, l.aside.1, l.s.held)
            } else {
                let (x, y) = self.pointer.expect("matched above");
                Pose::new(x, y - 48.0 * l.s.held, l.s.held)
            };
            let m = self.movers.entry(Id::Card(uid)).or_insert_with(|| Mover::new(to));
            if matches!(self.mode, Mode::Aim { .. }) { m.glide(to, 0.2, 0.0) } else { m.put(to) }
            self.played = Some(m.pose());
        }
        self.movers.retain(|id, _| *id == Id::Cast || Some(*id) == held.map(Id::Card) || want.iter().any(|w| w.0 == *id));
    }

    /// Where something is on the screen right now.
    pub fn spot(&self, r: Ref) -> (f32, f32) {
        match r {
            Ref::Hero(p) => self.l.hero[p],
            Ref::Unit(_) => self.movers.get(&id_of(r)).map_or((self.l.cx, H / 2.0), |m| { let p = m.pose(); (p.x, p.y) }),
        }
    }

    // ─── what the screen says ───────────────────────────────

    /// Turns still to hold out, where that is the goal.
    pub fn turns_left(&self) -> Option<u32> {
        let sv = self.view.story.and_then(story::rules)?.survive?;
        Some((sv.turns + (self.view.active == ME) as u32).saturating_sub(self.view.turns_taken[ME]))
    }

    pub fn result_text(&self) -> &'static str {
        let survived = || self.view.story.and_then(story::rules).and_then(|r| r.survive).filter(|_| self.view.players[FOE].hero.hp > 0);
        match self.over {
            Some(Outcome::Win) => self.cfg.win_text.or_else(|| survived().map(|s| s.win_text)).unwrap_or("가운데땅에 다시 빛이 비칩니다."),
            Some(Outcome::Lose) => "어둠이 짙어졌습니다. 다시 일어서십시오.",
            _ => "두 군세가 함께 쓰러졌습니다.",
        }
    }

    /// Anything useful left to do this turn?
    pub fn any_move(&self) -> bool {
        let (s, me) = (&self.view, &self.view.players[ME]);
        me.hand.iter().any(|c| game::can_play(s, ME, c.uid)) || me.board.iter().any(|u| game::can_attack(s, u)) || game::can_use_power(s, ME)
    }

    pub fn say(&mut self, text: impl Into<String>) { self.toast = Some((text.into(), 0.0)) }

    // ─── tutorial ───────────────────────────────────────────

    /// The step the player is on, which may be ahead of what the coach is still showing.
    fn lesson(&self) -> Option<&'static Step> { self.cfg.tutorial.then(|| &tutorial::STEPS[self.step]) }
    fn next_step(&mut self) {
        self.step = (self.step + 1).min(tutorial::STEPS.len() - 1);
        if !self.busy { self.shown = self.step }
    }
    fn say_hint(&mut self) {
        let Some(s) = self.lesson() else { return };
        self.say(match s.wait { Wait::Tap => "안내를 읽고 ‘다음’을 눌러 주세요", _ if s.hint.is_empty() => "안내를 따라 해 보세요", _ => s.hint });
        self.out.push(Out::Haptic(Haptic::Bad));
    }
    /// Does the current step rule out every action like this?
    fn barred(&self, like: impl Fn(Action) -> bool) -> bool { self.lesson().is_some_and(|s| !s.can(&self.real, like)) }

    /// The lesson on show.
    pub fn coach(&self) -> Option<&'static Step> {
        let on = self.cfg.tutorial && !self.coach_closed && self.over.is_none() && !self.ask_quit && self.deal.is_empty()
            && self.view.turn > 0 && !self.real.over() && self.real.active == ME && self.view.active == ME;
        on.then(|| &tutorial::STEPS[self.shown])
    }
    pub fn lesson_number(&self) -> usize { self.shown + 1 }

    /// What the coach points at.
    pub fn spotlight(&self) -> Option<Rect> {
        let (l, s) = (&self.l, &self.view);
        let unit = |p: PlayerId, i: usize| { let (x, y) = l.unit(p, i, s.players[p].board.len(), None); if l.desk { around(x, y, 27.5, 34.0) } else { around(x, y, 37.0, 46.0) } };
        let hand = &s.players[ME].hand;
        let card = |i: usize| { let (x, y, _) = l.hand(i, hand.len()); let (w, h) = if l.desk { (37.0, 51.0) } else { (46.0, 64.0) }; [x - w, y - h, w * 2.0, H - (y - h) + 4.0] };
        let union = |v: Vec<Rect>| v.into_iter().reduce(|a, b| {
            let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
            [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
        });
        match self.coach()?.focus {
            Focus::None => None,
            Focus::Hero(p) => Some(around(l.hero[p].0, l.hero[p].1, 96.0 * l.s.hero, 96.0 * l.s.hero)),
            Focus::Power(p) => Some(around(l.power[p].0, l.power[p].1, 50.0 * l.s.power, 54.0 * l.s.power)),
            Focus::Hope(p) => Some(l.hope_box(p)),
            Focus::EndButton => Some(crate::layout::grow(l.end, 5.0)),
            Focus::Row(p) => union((0..s.players[p].board.len()).map(|i| unit(p, i)).collect()),
            Focus::Unit(p, id) => s.players[p].board.iter().position(|u| u.def().id == id).map(|i| unit(p, i)),
            Focus::HandCard(id) => hand.iter().position(|c| c.card.def().id == id).map(card),
            Focus::Hand => union((0..hand.len()).map(card).collect()),
        }
    }
}

/// Between two cards of the opening hand.
const DEAL_GAP: f32 = 0.16;

fn id_of(r: Ref) -> Id { match r { Ref::Hero(p) => Id::Hero(p), Ref::Unit(u) => Id::Unit(u) } }
