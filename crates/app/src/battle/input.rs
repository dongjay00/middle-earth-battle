//! Fingers, mouse and keyboard.
//!
//! A card can be dragged onto the table, or (with a mouse) clicked and then placed. Whatever needs a target is
//! aimed: drag onto it, or press it afterwards. Pressing anywhere else calls the aim off.

use super::*;
use crate::layout::inside;
use meb_domain::{HandCard, Keyword, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source { Unit(Uid), Power, Card(Uid, Option<usize>) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Idle,
    /// A finger rests on a hand card, which is shown large. Sideways looks through the hand, up picks the card up.
    Browse { uid: Uid, from: (f32, f32) },
    Drag { uid: Uid },
    /// Picked up with a click; the next click places it.
    Held { uid: Uid },
    /// `far`: the pointer has left the spot it started on, so letting go means something.
    Aim { source: Source, from: (f32, f32), far: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Escape, Space }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do { Stay, Quit, Again, Leave, Next, Close, Skip }

#[derive(Clone, Copy, Debug)]
pub struct Button { pub rect: Rect, pub label: &'static str, pub act: Do }

impl Battle {
    fn to_idle(&mut self) { self.mode = Mode::Idle; self.gap = None }
    fn sound(&mut self, s: Sfx, v: f32) { self.out.push(Out::Sound(s, v)) }
    fn hand_card(&self, uid: Uid) -> Option<HandCard> { self.view.players[ME].hand.iter().find(|c| c.uid == uid).copied() }

    /// The hand card that is out of the hand.
    pub fn held(&self) -> Option<Uid> {
        match self.mode {
            Mode::Drag { uid } | Mode::Held { uid } | Mode::Aim { source: Source::Card(uid, _), .. } => self.hand_card(uid).map(|c| c.uid),
            _ => None,
        }
    }

    /// The hand card shown large in its place.
    pub fn focus(&self) -> Option<Uid> {
        match self.mode {
            Mode::Browse { uid, .. } => Some(uid),
            Mode::Idle if !self.touch && self.deal.is_empty() && !self.blocked() => self.pointer.and_then(|(x, y)| self.card_at(x, y)),
            _ => None,
        }
    }

    /// A window is open over the table.
    fn blocked(&self) -> bool { self.ask_quit || self.over.is_some() }

    pub fn targets(&self) -> Vec<Ref> {
        let Mode::Aim { source, .. } = self.mode else { return Vec::new() };
        let s = &self.view;
        let all = match source {
            Source::Unit(u) => s.unit(u).map(|u| game::attack_targets(s, u)),
            Source::Power => s.players[ME].hero.def().power.target.map(|t| game::valid_targets(s, ME, &t)),
            Source::Card(u, _) => self.hand_card(u).and_then(|c| c.card.def().target).map(|t| game::valid_targets(s, ME, &t)),
        };
        let ok = |r: &Ref| self.lesson().is_none_or(|l| l.allows(s, aimed(source, *r)));
        all.unwrap_or_default().into_iter().filter(ok).collect()
    }

    /// The valid target under the pointer.
    pub fn aimed_at(&self) -> Option<Ref> {
        let (x, y) = self.pointer?;
        self.piece_at(x, y).filter(|r| self.targets().contains(r))
    }

    fn card_at(&self, x: f32, y: f32) -> Option<Uid> {
        let hand = &self.view.players[ME].hand;
        let at = |i: usize| self.l.hand(i, hand.len());
        (0..hand.len()).filter(|&i| (x - at(i).0).abs() < 44.0 && y > at(i).1 - 66.0)
            .min_by(|&a, &b| (x - at(a).0).abs().total_cmp(&(x - at(b).0).abs())).map(|i| hand[i].uid)
    }

    fn piece_at(&self, x: f32, y: f32) -> Option<Ref> {
        for p in [ME, FOE] {
            let board = &self.view.players[p].board;
            for (i, u) in board.iter().enumerate() {
                let (ux, uy) = self.l.unit(p, i, board.len(), self.gap.filter(|_| p == ME));
                if (x - ux).abs() < 36.0 && (y - uy).abs() < 44.0 { return Some(Ref::Unit(u.uid)) }
            }
            if near(self.l.hero[p], x, y, 42.0) { return Some(Ref::Hero(p)) }
        }
        None
    }

    fn look_at(&self, x: f32, y: f32) -> Option<Look> {
        match self.piece_at(x, y) {
            Some(Ref::Hero(p)) => return Some(Look::Hero(p)),
            Some(Ref::Unit(u)) => return self.view.unit(u).map(|q| Look::Card(q.card, Some(u))),
            None => {}
        }
        let place = |p: PlayerId| self.view.players[p].location.filter(|_| near(self.l.place[p], x, y, 26.0)).map(|q| Look::Card(q.card, None));
        let power = |p: PlayerId| near(self.l.power[p], x, y, 24.0).then_some(Look::Hero(p));
        let past = || self.history.iter().enumerate().find(|(i, _)| inside(self.past_rect(*i), x, y)).map(|(_, h)| Look::Card(h.1, None));
        place(ME).or_else(|| place(FOE)).or_else(|| power(ME)).or_else(|| power(FOE)).or_else(past)
    }

    /// The cards played last, in a column at the left edge.
    pub fn past_rect(&self, i: usize) -> Rect { [4.0 + self.l.inset[0], 106.0 + i as f32 * 29.0, 22.0, 27.0] }

    // ─── pointer ────────────────────────────────────────────

    pub fn press(&mut self, x: f32, y: f32, touch: bool) {
        (self.pointer, self.touch) = (Some((x, y)), touch);
        // a second tap on a hero puts the note away
        if let Some(was) = self.look.take() && touch && matches!(was, Look::Hero(_)) && self.look_at(x, y) == Some(was) { return }
        self.hovering = None;
        if let Some(b) = self.buttons().into_iter().find(|b| inside(crate::layout::grow(b.rect, 3.0), x, y)) { return self.push_button(b.act) }
        if self.blocked() { return }
        if !self.deal.is_empty() { self.hurry = true; return }
        match self.mode {
            Mode::Aim { source, .. } => {
                match self.aimed_at() {
                    Some(r) => { self.fire(source, r) }
                    None => {
                        if self.piece_at(x, y).is_some() && !self.barred(|_| true) { self.say("올바른 대상이 아닙니다") }
                        self.to_idle();
                    }
                }
                return;
            }
            // placed on release, so that a double click does not drop the card at once
            Mode::Held { .. } => return,
            _ => {}
        }
        if inside(crate::layout::grow(self.l.menu, 6.0), x, y) {
            self.sound(Sfx::Click, 1.0);
            self.ask_quit = true;
        } else if let Some(uid) = self.card_at(x, y) {
            self.mode = Mode::Browse { uid, from: (x, y) };
            self.sound(Sfx::Click, 0.4);
        } else if let Some(Ref::Unit(u)) = self.piece_at(x, y) {
            self.press_unit(u, (x, y));
        } else if self.piece_at(x, y).is_none() && near(self.l.power[ME], x, y, 26.0) && self.my_turn() {
            self.press_power((x, y));
        } else if inside(self.l.end, x, y) {
            self.end_turn();
        } else {
            self.look = self.look_at(x, y);
        }
    }

    fn press_unit(&mut self, uid: Uid, from: (f32, f32)) {
        let Some(u) = self.view.unit(uid).copied() else { return };
        if u.owner == ME && self.my_turn() {
            if game::can_attack(&self.view, &u) {
                if self.barred(|a| matches!(a, Action::Attack { attacker, .. } if attacker == uid)) { return self.say_hint() }
                self.sound(Sfx::Click, 1.0);
                self.mode = Mode::Aim { source: Source::Unit(uid), from, far: false };
                return;
            }
            self.say(why_not(&u));
        }
        self.look = Some(Look::Card(u.card, Some(uid)));
    }

    fn press_power(&mut self, from: (f32, f32)) {
        let me = &self.view.players[ME];
        let power = &me.hero.def().power;
        if !game::can_use_power(&self.view, ME) {
            let why = if me.hero.power_used { "이번 턴에 이미 사용했습니다" } else if me.hope < power.cost { "희망이 부족합니다" } else { "사용할 대상이 없습니다" };
            return self.say(why);
        }
        if self.barred(|a| matches!(a, Action::Power { .. })) { return self.say_hint() }
        self.sound(Sfx::Click, 1.0);
        if power.target.is_some_and(|t| !game::valid_targets(&self.view, ME, &t).is_empty()) {
            self.mode = Mode::Aim { source: Source::Power, from, far: false };
        } else {
            self.dispatch(Action::Power { target: None });
        }
    }

    pub fn end_turn(&mut self) {
        if !self.my_turn() || self.blocked() { return }
        if self.barred(|a| a == Action::End) { return self.say_hint() }
        self.to_idle();
        self.sound(Sfx::Click, 1.0);
        self.out.push(Out::Haptic(Haptic::Light));
        self.dispatch(Action::End);
    }

    pub fn moved(&mut self, x: f32, y: f32) {
        self.pointer = Some((x, y));
        match self.mode {
            Mode::Browse { uid, from } => {
                if from.1 - y > 22.0 || (!self.touch && (x - from.0).hypot(y - from.1) > 14.0) {
                    self.mode = Mode::Drag { uid };
                    self.sound(Sfx::Whoosh, 0.4);
                    self.carry(uid, x, y);
                } else if let Some(other) = self.card_at(x, y).filter(|u| *u != uid && y > H - 90.0) {
                    self.mode = Mode::Browse { uid: other, from };
                    self.sound(Sfx::Click, 0.25);
                }
            }
            Mode::Drag { uid } | Mode::Held { uid } => self.carry(uid, x, y),
            Mode::Aim { source, from, far } => {
                // pulled back into the hand: carry it again
                if let Source::Card(uid, None) = source && far && y > H - 70.0 { self.mode = Mode::Drag { uid }; return }
                self.mode = Mode::Aim { source, from, far: far || (x - from.0).hypot(y - from.1) > 14.0 };
            }
            Mode::Idle => {}
        }
    }

    fn carry(&mut self, uid: Uid, x: f32, y: f32) {
        let Some(c) = self.hand_card(uid) else { return self.to_idle() };
        let (def, over) = (c.card.def(), y < self.l.bottom() + 6.0);
        let playable = self.my_turn() && game::can_play(&self.view, ME, uid) && !self.barred(|a| matches!(a, Action::Play { uid: u, .. } if u == uid));
        self.gap = (def.is_unit() && over && playable).then(|| self.l.slot(x, self.view.players[ME].board.len()));
        // a spell over the table takes aim by itself
        if def.is_spell() && over && playable && matches!(self.mode, Mode::Drag { .. }) && game::needs_target(&self.view, ME, c.card) {
            self.mode = Mode::Aim { source: Source::Card(uid, None), from: (x, y), far: true };
        }
    }

    pub fn release(&mut self, x: f32, y: f32) {
        self.pointer = Some((x, y));
        match self.mode {
            Mode::Browse { uid, from } => {
                // a quick flick can end before any move was seen
                if from.1 - y > 40.0 { self.carry(uid, x, y); self.place(uid, x, y) }
                else if self.touch || !self.my_turn() { self.to_idle() }
                else { self.mode = Mode::Held { uid } }
            }
            Mode::Drag { uid } => self.place(uid, x, y),
            Mode::Held { uid } => if y > self.l.bottom() + 10.0 { self.to_idle() } else { self.place(uid, x, y) },
            Mode::Aim { source, far: true, .. } => match (self.aimed_at(), source) {
                (Some(r), _) => self.fire(source, r),
                // let go of a card over nothing: the target can still be pressed
                (None, Source::Card(..)) => {}
                (None, _) => {
                    if self.piece_at(x, y).is_some() { self.say("올바른 대상이 아닙니다") }
                    self.to_idle();
                }
            },
            _ => {}
        }
        if self.touch { self.pointer = None }
    }

    /// A card is let go at x, y.
    fn place(&mut self, uid: Uid, x: f32, y: f32) {
        let gap = self.gap;
        let Some(c) = self.hand_card(uid).filter(|_| y <= self.l.bottom() + 10.0) else { return self.to_idle() };
        let def = c.card.def();
        let refuse = |b: &mut Self, why: &str| { b.to_idle(); b.sound(Sfx::Block, 0.5); b.say(why); b.out.push(Out::Haptic(Haptic::Bad)) };
        if !self.my_turn() { return refuse(self, "상대의 턴입니다") }
        if !game::can_play(&self.view, ME, uid) {
            return refuse(self, if c.cost() > self.view.players[ME].hope { "희망이 부족합니다" } else if def.is_unit() { "전장이 가득 찼습니다" } else { "사용할 대상이 없습니다" });
        }
        if self.barred(|a| matches!(a, Action::Play { uid: u, .. } if u == uid)) { self.to_idle(); return self.say_hint() }
        let at = def.is_unit().then(|| gap.unwrap_or_else(|| self.l.slot(x, self.view.players[ME].board.len())));
        if game::needs_target(&self.view, ME, c.card) {
            self.mode = Mode::Aim { source: Source::Card(uid, at), from: (x, y), far: false };
            self.gap = at;
            return;
        }
        self.arrange(); // so the unit comes from where the card was let go
        self.to_idle();
        self.out.push(Out::Haptic(Haptic::Light));
        self.dispatch(Action::Play { uid, target: None, at });
    }

    fn fire(&mut self, source: Source, r: Ref) {
        self.to_idle();
        self.out.push(Out::Haptic(Haptic::Medium));
        self.dispatch(aimed(source, r));
    }

    /// The mouse left the window.
    pub fn away(&mut self) { if matches!(self.mode, Mode::Idle) { self.pointer = None } }

    pub fn cancel(&mut self) { self.to_idle(); self.look = None }

    pub fn key(&mut self, k: Key) {
        match k {
            Key::Space => self.end_turn(),
            Key::Escape if self.over.is_some() => {}
            Key::Escape if self.ask_quit => self.ask_quit = false,
            Key::Escape if self.mode == Mode::Idle && self.look.is_none() => self.ask_quit = true,
            Key::Escape => self.cancel(),
        }
    }

    /// With a mouse, resting on a piece shows it large.
    pub(super) fn dwell(&mut self, dt: f32) {
        if self.touch { return }
        let at = self.pointer.filter(|_| self.mode == Mode::Idle && !self.blocked() && self.deal.is_empty() && self.cast.is_none());
        let now = at.and_then(|(x, y)| self.look_at(x, y));
        match (now, self.hovering) {
            (Some(n), Some((was, t))) if n == was => {
                self.hovering = Some((n, t + dt));
                if t > 0.35 { self.look = Some(n) }
            }
            (n, _) => {
                if self.hovering.is_some() || n.is_some() { self.look = None }
                self.hovering = n.map(|n| (n, 0.0));
            }
        }
    }

    // ─── windows ────────────────────────────────────────────

    pub fn buttons(&self) -> Vec<Button> {
        let pair = |a: (&'static str, Do), b: (&'static str, Do), y: f32| {
            let x = self.l.w / 2.0;
            vec![Button { rect: [x - 128.0, y, 120.0, 34.0], label: a.0, act: a.1 }, Button { rect: [x + 8.0, y, 120.0, 34.0], label: b.0, act: b.1 }]
        };
        if self.over.is_some() { return if self.over_age > 0.4 { pair(("다시 하기", Do::Again), ("메뉴로", Do::Leave), 252.0) } else { Vec::new() } }
        if self.ask_quit { return pair(("계속 싸우기", Do::Stay), ("나가기", Do::Quit), 222.0) }
        let (Some(step), Some([x, y, w, h])) = (self.coach(), self.coach_rect()) else { return Vec::new() };
        let mut out = vec![Button { rect: [x + w - 48.0, y + 5.0, 42.0, 13.0], label: "그만두기", act: Do::Skip }];
        let next = |label, act| Button { rect: [x + w - 74.0, y + h - 26.0, 66.0, 20.0], label, act };
        match step.wait {
            Wait::Tap => out.push(next("다음", Do::Next)),
            Wait::Free => out.push(next("알겠어요", Do::Close)),
            Wait::Act { .. } => {}
        }
        out
    }

    /// The coach's note: beside the thing it talks about, never over it.
    pub fn coach_rect(&self) -> Option<Rect> {
        let step = self.coach()?;
        let x = self.l.cx + 100.0;
        let w = (self.l.w - x - self.l.inset[1].max(8.0)).min(330.0);
        let h = 42.0 + crate::sprites::coach_text(step.text, w).height(&crate::assets::fonts().text) + 26.0;
        let low = self.spotlight().is_none_or(|[_, sy, _, sh]| sy + sh / 2.0 > 200.0) || step.focus == Focus::EndButton;
        Some([x, if low { 6.0 } else { H - 6.0 - h }, w, h])
    }

    fn push_button(&mut self, act: Do) {
        self.sound(if act == Do::Next { Sfx::Page } else { Sfx::Click }, 1.0);
        match act {
            Do::Stay => self.ask_quit = false,
            Do::Skip => { self.to_idle(); self.ask_quit = true }
            Do::Quit => self.exit = Some(Exit { outcome: None, again: false }),
            Do::Again | Do::Leave => self.exit = Some(Exit { outcome: self.over, again: act == Do::Again }),
            Do::Next => self.next_step(),
            Do::Close => self.coach_closed = true,
        }
    }
}

fn near(c: (f32, f32), x: f32, y: f32, r: f32) -> bool { (x - c.0).hypot(y - c.1) < r }

fn aimed(source: Source, target: Ref) -> Action {
    match source {
        Source::Unit(attacker) => Action::Attack { attacker, target },
        Source::Power => Action::Power { target: Some(target) },
        Source::Card(uid, at) => Action::Play { uid, target: Some(target), at },
    }
}

fn why_not(u: &Unit) -> &'static str {
    if u.stunned { "기절 상태입니다" }
    else if u.attacks_made > 0 { "이미 공격했습니다" }
    else if u.sleeping && !u.has(Keyword::Charge) && !u.has(Keyword::Rush) { "이번 턴에 소환되어 아직 공격할 수 없습니다" }
    else if u.atk <= 0 { "공격력이 없습니다" }
    else { "공격할 대상이 없습니다" }
}
