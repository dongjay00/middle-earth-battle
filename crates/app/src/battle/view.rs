//! Paints a battle. Reads the state and changes nothing.
use super::*;
use crate::paint::Canvas;
use crate::sprites::{Face, Key as Pic, Shape, Skin, boxed, label};
use crate::words;
use meb_domain::{Faction, Keyword, Unit};
use meb_render::Tf;

const READY: [f32; 3] = [0.49, 1.0, 0.54];
const TARGET: [f32; 3] = [1.0, 0.35, 0.23];
const AIMED: [f32; 3] = [1.0, 0.84, 0.42];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const GOOD: [f32; 3] = [0.62, 1.0, 0.67];
const HURT: [f32; 3] = [1.0, 0.6, 0.53];

fn banner_label(text: &str) -> crate::sprites::Label { label(text, 29.0, 0xf3d98bff).stroke(0x000000ff, 4.0).spacing(3.0) }
fn tf(p: Pose) -> Tf { Tf::at(p.x, p.y).scale(p.s).rot(p.r) }

impl Battle {
    /// Every picture this battle is likely to need, so that none has to be made in the middle of it.
    pub fn pictures(&self) -> Vec<Pic> {
        let s = &self.real;
        let factions = [ME, FOE].map(|p| s.players[p].hero.def().faction);
        let mut cards: Vec<CardId> = s.players.iter().flat_map(|p| {
            p.deck.iter().chain(&p.hand).map(|c| c.card).chain(p.board.iter().map(|u| u.card)).chain(p.location.map(|l| l.card))
        }).collect();
        let used: Vec<Faction> = cards.iter().map(|c| c.def().faction).chain(factions).collect();
        cards.extend(CardId::all().filter(|c| c.def().token && used.contains(&c.def().faction)));
        cards.sort();
        cards.dedup();
        let mut out = vec![Pic::Table, Pic::Mat(factions), Pic::Back];
        for c in cards {
            let d = c.def();
            out.push(Pic::Card(c));
            if d.is_unit() { out.push(Pic::Token(c, d.keywords.has(Keyword::Guard))) }
            if d.is_location() { out.push(Pic::Place(c)) }
        }
        for p in [ME, FOE] { let h = s.players[p].hero.id; out.extend([Pic::Hero(h, p == ME), Pic::Power(h, false), Pic::Power(h, true)]) }
        for s in [Shape::Arch, Shape::Shield, Shape::Hero, Shape::Power, Shape::Place, Shape::Card, Shape::End] { out.extend([Pic::Shade(s), Pic::Glow(s)]) }
        out.extend([Pic::Gem(true), Pic::Gem(false), Pic::HopeBar(true), Pic::HopeBar(false), Pic::End(true), Pic::End(false), Pic::Soft, Pic::Dot, Pic::Band]);
        out.extend([Pic::Plain, Pic::Fill(Shape::Arch), Pic::Fill(Shape::Shield), Pic::Counter, Pic::NoPlace, Pic::Armor, Pic::Head, boxed(Skin::Plate, self.l.menu[2], self.l.menu[3])]);
        out.extend((1..=10).map(Pic::Corruption));
        out.extend(["당신의 차례", "상대의 차례", "당신이 먼저 시작합니다", "상대가 먼저 시작합니다"].map(|t| Pic::Label(banner_label(t))));
        out.extend("0123456789-+/".chars().map(Pic::Digit));
        // baked from the end: large pictures first, so that the small ones fill the gaps they leave
        out.sort_by_key(|k| match k { Pic::Table | Pic::Mat(_) => 3, Pic::Card(_) => 2, Pic::Token(..) | Pic::Hero(..) | Pic::Place(_) | Pic::Band => 1, _ => 0 });
        out
    }

    pub fn draw(&self, c: &mut Canvas) {
        let (l, v) = (&self.l, &self.view);
        let targets = self.targets();
        let aimed = self.aimed_at();
        let ring = |r: Ref| if aimed == Some(r) { Some(AIMED) } else if targets.contains(&r) { Some(TARGET) } else { None };
        let mine = self.my_turn();
        let pulse = 0.72 + 0.28 * (self.t * 4.2).sin();

        c.put(&Pic::Table, Tf::at(0.0, 0.0), 1.0);
        let shaken = c.mark();
        c.put(&Pic::Mat([ME, FOE].map(|p| v.players[p].hero.def().faction)), Tf::at(0.0, 0.0), 1.0);
        for p in [ME, FOE] { self.draw_deck(c, p); self.draw_place(c, p) }
        for p in [FOE, ME] { self.draw_hero(c, p, ring(Ref::Hero(p)).map(|x| (x, pulse)), mine) }

        let formation = self.gap.filter(|_| self.held().and_then(|u| v.players[ME].hand.iter().find(|h| h.uid == u)).is_some_and(|h| h.card.def().positional));
        let mut last = None;
        for p in [FOE, ME] {
            for (i, u) in v.players[p].board.iter().enumerate() {
                let aiming = matches!(self.mode, Mode::Aim { source: Source::Unit(x), .. } if x == u.uid);
                let beside = p == ME && formation.is_some_and(|g| i + 1 == g || i == g);
                let glow = ring(Ref::Unit(u.uid)).or((aiming || beside).then_some(AIMED))
                    .or((mine && p == ME && self.mode == Mode::Idle && game::can_attack(v, u)).then_some(READY));
                if self.movers.get(&Id::Unit(u.uid)).is_some_and(Mover::lunging) { last = Some((u, glow)) } else { self.draw_unit(c, u, glow, pulse) }
            }
        }
        if let Some((u, g)) = last { self.draw_unit(c, u, g, pulse) }
        let k = self.quake;
        c.shift(shaken, k * (self.t * 71.0).sin(), k * 0.7 * (self.t * 57.0).cos());

        for (i, (p, card)) in self.history.iter().enumerate() {
            let [x, y, w, h] = self.past_rect(i);
            let edge = if *p == ME { [0.35, 0.6, 0.95, 0.9] } else { [0.85, 0.3, 0.2, 0.9] };
            c.rect([x - 1.2, y - 1.2, w + 2.4, h + 2.4], edge);
            c.rect([x, y, w, h], [0.0, 0.0, 0.0, 1.0]);
            c.put(&Pic::Card(*card), Tf::at(x + w / 2.0, y + h / 2.0).scale(w / 176.0), 1.0);
        }
        for p in [ME, FOE] { self.draw_hope(c, p) }
        for h in &v.players[FOE].hand { if let Some(m) = self.movers.get(&Id::Back(h.uid)) { c.put(&Pic::Back, tf(m.pose()), m.pose().o) } }
        self.draw_end(c, mine, pulse);
        let [x, y, w, h] = l.menu;
        c.put(&boxed(Skin::Plate, w, h), Tf::at(x, y), 1.0);
        c.label(label("나가기", 11.0, 0xf3d98bff).stroke(0x000000ff, 2.0), x + w / 2.0, y + h / 2.0);
        self.draw_objective(c);

        // my hand; the card looked at and the card in the air go on top
        let hot = self.held().or(self.focus());
        let hand = &v.players[ME].hand;
        for h in hand.iter().filter(|h| Some(h.uid) != hot).chain(hand.iter().filter(|h| Some(h.uid) == hot)) {
            let Some(m) = self.movers.get(&Id::Card(h.uid)) else { continue };
            let p = m.pose();
            // turning over: squashed to a line half way
            let turn = (m.face * std::f32::consts::PI).cos();
            let t = tf(p).squash(turn.abs());
            c.put(&Pic::Shade(Shape::Card), t, p.o);
            if turn > 0.0 { c.put(&Pic::Back, t, p.o); continue }
            if mine && self.held().is_none() && game::can_play(v, ME, h.uid) { c.tint(&Pic::Glow(Shape::Card), t, READY, p.o * pulse) }
            c.card(h.card, Some(h.cost()), t, p.o);
            if self.deal.contains(&h.uid) && m.face > 0.9 && h.card.def().id == game::COIN {
                c.label(label("후공 보상", 13.0, 0xf3d98bff).stroke(0x000000ff, 3.0), p.x, p.y + 98.0);
            }
        }

        self.draw_arrow(c, aimed.is_some());
        self.draw_effects(c);
        if let Some(cast) = self.cast && let Some(m) = self.movers.get(&Id::Cast) {
            let p = m.pose();
            c.put(&Pic::Shade(Shape::Card), tf(p), p.o);
            c.tint(&Pic::Glow(Shape::Card), tf(p), if cast.player == ME { [0.5, 0.75, 1.0] } else { TARGET }, p.o * 0.8);
            c.card(cast.card, None, tf(p), p.o);
        }
        if let (Some(look), Mode::Idle, None, None) = (self.look, self.mode, &self.cast, self.over) { self.draw_look(c, look) }
        if matches!(self.mode, Mode::Aim { .. }) {
            c.label(label("대상을 선택하세요.\n빈 곳을 누르면 취소합니다.", 9.6, 0xf3d98bff).left().stroke(0x000000ff, 2.8), l.mat[0], H - 70.0);
        }
        self.draw_hint(c, mine);
        if let Some(b) = &self.banner { self.draw_banner(c, b) }
        if let Some((text, age)) = &self.toast {
            let k = hold(*age, 1.5, 0.15);
            c.label_with(label(text, 15.0, 0xffe2d0ff).stroke(0x3a0a04ff, 4.0), l.cx, l.bottom() - 20.0 - 4.0 * k, k);
        }
        self.draw_coach(c);
        self.draw_window(c);
    }

    fn draw_deck(&self, c: &mut Canvas, p: PlayerId) {
        let (n, (x, y)) = (self.view.players[p].deck.len(), self.l.deck[p]);
        for i in 0..n.div_ceil(8).min(4) { let d = i as f32 * 1.4; c.put(&Pic::Back, Tf::at(x + d, y + d).scale(size::PILE), 1.0) }
        c.put(&Pic::Counter, Tf::at(x - 34.0, y + 26.0), 1.0);
        c.number(n as i32, x - 34.0, y + 26.0, 11.0, WHITE, 1.0);
    }

    fn draw_place(&self, c: &mut Canvas, p: PlayerId) {
        let (x, y) = self.l.place[p];
        let (Some(q), Some(m)) = (self.view.players[p].location, self.movers.get(&Id::Place(p))) else { return c.put(&Pic::NoPlace, Tf::at(x, y), 1.0) };
        let (pose, t) = (m.pose(), tf(m.pose()));
        c.put(&Pic::Shade(Shape::Place), t, pose.o);
        c.put(&Pic::Place(q.card), t, pose.o);
        let (nx, ny) = t.point(36.0, -43.5);
        c.number(q.turns_left, nx, ny, 12.0 * pose.s * 1.25, WHITE, pose.o);
    }

    fn draw_hero(&self, c: &mut Canvas, p: PlayerId, ring: Option<([f32; 3], f32)>, mine: bool) {
        let pl = &self.view.players[p];
        let h = &pl.hero;
        if let Some(pose) = self.movers.get(&Id::Hero(p)).map(Mover::pose) {
            let t = tf(pose);
            c.put(&Pic::Shade(Shape::Hero), t, pose.o);
            if let Some((color, k)) = ring { c.tint(&Pic::Glow(Shape::Hero), t, color, k * pose.o) }
            c.put(&Pic::Hero(h.id, p == ME), t, pose.o);
            let (x, y) = t.point(65.0, 50.0);
            c.number(h.hp.max(0), x, y, 22.0 * pose.s, if h.hp < h.max_hp { [1.0, 0.83, 0.8] } else { WHITE }, pose.o);
            if h.armor > 0 {
                let (x, y) = t.point(-65.0, 47.0);
                c.put(&Pic::Armor, Tf::at(x, y).scale(pose.s * 1.3), pose.o);
                c.number(h.armor, x, y, 17.0 * pose.s, WHITE, pose.o);
            }
            if pl.corruption > 0 {
                c.put(&Pic::Corruption(pl.corruption.min(10) as u8), t, pose.o);
                let (x, y) = t.point(-63.0, -45.0);
                c.number(pl.corruption, x, y, 15.0 * pose.s, [0.91, 0.83, 1.0], pose.o);
            }
        }
        if let Some(pose) = self.movers.get(&Id::Power(p)).map(Mover::pose) {
            c.put(&Pic::Shade(Shape::Power), tf(pose), 1.0);
            if p == ME && mine && game::can_use_power(&self.view, ME) { c.tint(&Pic::Glow(Shape::Power), tf(pose), READY, 0.9) }
            c.put(&Pic::Power(h.id, h.power_used), tf(pose), 1.0);
        }
    }

    fn draw_unit(&self, c: &mut Canvas, u: &Unit, glow: Option<[f32; 3]>, pulse: f32) {
        let Some(pose) = self.movers.get(&Id::Unit(u.uid)).map(Mover::pose) else { return };
        let (t, o, def) = (tf(pose), pose.o, u.def());
        let guard = u.has(Keyword::Guard);
        let shape = if guard { Shape::Shield } else { Shape::Arch };
        c.put(&Pic::Shade(shape), t, o);
        if let Some(g) = glow { c.tint(&Pic::Glow(shape), t, g, o * pulse) }
        c.put(&Pic::Token(u.card, guard), t, if u.has(Keyword::Stealth) { o * 0.55 } else { o });
        if u.has(Keyword::Ward) { c.tint(&Pic::Glow(shape), t, [1.0, 0.91, 0.63], o * (0.55 + 0.15 * (self.t * 2.0 + u.uid as f32).sin())) }
        if u.has(Keyword::Poison) { let (x, y) = t.point(0.0, 62.0); c.tint(&Pic::Soft, Tf::at(x, y).scale(9.0), [0.35, 0.95, 0.35], o * 0.8) }
        let mark = |c: &mut Canvas, text: &str, color: u32, x: f32, y: f32| { let (x, y) = t.point(x, y); c.label_with(label(text, 10.0, color).stroke(0x000000ff, 2.4), x, y, o) };
        if u.stunned {
            c.tint(&Pic::Fill(shape), t, [0.42, 0.71, 1.0], o * 0.35);
            mark(c, "기절", 0xdff1ffff, 0.0, -10.0);
        } else if u.sleeping && !u.has(Keyword::Charge) && !u.has(Keyword::Rush) { mark(c, "z z", 0xf3e8c8ff, 24.0, -38.0) }
        let (x, y) = t.point(-44.0, 56.5);
        c.number(u.atk, x, y, 17.0 * pose.s, if u.atk > def.attack() { GOOD } else if u.atk < def.attack() { HURT } else { WHITE }, o);
        let (x, y) = t.point(44.0, 53.0);
        c.number(u.hp.max(0), x, y, 17.0 * pose.s, if u.hp < u.max_hp { HURT } else if u.max_hp > def.health() { GOOD } else { WHITE }, o);
    }

    fn draw_hope(&self, c: &mut Canvas, p: PlayerId) {
        let (pl, (x, y)) = (&self.view.players[p], self.l.hope[p]);
        let (step, s) = if p == ME { (19.0, 0.85) } else { (16.0, 0.7) };
        c.put(&Pic::HopeBar(p == ME), Tf::at(x, y), 1.0);
        for i in 0..10 {
            let lit = i < pl.hope;
            c.put(&Pic::Gem(lit), Tf::at(x + 46.0 + i as f32 * step, y).scale(s), if lit { 1.0 } else if i < pl.max_hope { 0.5 } else { 0.16 });
        }
        c.digits(&format!("{}/{}", pl.hope, pl.max_hope), x + 14.0, y, if p == ME { 12.0 } else { 10.0 }, WHITE, 1.0);
    }

    fn draw_end(&self, c: &mut Canvas, mine: bool, pulse: f32) {
        let [x, y, w, h] = self.l.end;
        let t = Tf::at(x + w / 2.0, y + h / 2.0);
        if mine && !self.any_move() { c.tint(&Pic::Glow(Shape::End), t, READY, pulse) }
        c.put(&Pic::End(self.view.active == ME && self.over.is_none()), t, 1.0);
    }

    fn draw_objective(&self, c: &mut Canvas) {
        let Some(title) = self.cfg.title else { return };
        let (x, left) = (self.l.menu[0] + self.l.menu[2] + 8.0, self.turns_left());
        c.put(&boxed(Skin::Dark, 186.0, 52.0), Tf::at(x, 8.0), 1.0);
        c.label(label(title, 11.0, 0xf3d98bff).left(), x + 8.0, 19.0);
        c.label(label(self.cfg.goal, 8.6, 0xe6d3a8ff).face(Face::Plain).left().top().width(if left.is_some() { 130.0 } else { 170.0 }).line_height(1.2), x + 8.0, 28.0);
        if let Some(n) = left {
            c.label(label("남은 턴", 7.5, 0xc9b48aff), x + 162.0, 32.0);
            c.number(n as i32, x + 162.0, 46.0, 15.0, [0.95, 0.85, 0.55], 1.0);
        }
    }

    fn draw_arrow(&self, c: &mut Canvas, locked: bool) {
        let (Mode::Aim { source, .. }, Some(to)) = (self.mode, self.pointer) else { return };
        let from = match source {
            Source::Unit(u) => self.spot(Ref::Unit(u)),
            Source::Power => self.l.power[ME],
            Source::Card(_, Some(_)) => (self.l.unit(ME, self.gap.unwrap_or(0), self.view.players[ME].board.len() + 1, None).0, self.l.row[ME]),
            Source::Card(_, None) => self.l.hero[ME],
        };
        if (to.0 - from.0).hypot(to.1 - from.1) < 16.0 { return }
        let bend = ((from.0 + to.0) / 2.0, from.1.min(to.1) - 40.0);
        let at = |k: f32| { let j = 1.0 - k; (j * j * from.0 + 2.0 * j * k * bend.0 + k * k * to.0, j * j * from.1 + 2.0 * j * k * bend.1 + k * k * to.1) };
        const N: usize = 28;
        for (width, color) in [(11.0, [1.0, 0.35, 0.22, 0.28]), (3.4, if locked { [1.0, 0.87, 0.5, 1.0] } else { [1.0, 0.75, 0.6, 1.0] })] {
            for i in 0..N { c.line(at(i as f32 / N as f32), at((i as f32 + 1.0) / N as f32), width, color) }
        }
        let back = at(0.94);
        c.put(&Pic::Head, Tf::at(to.0, to.1).rot((to.1 - back.1).atan2(to.0 - back.0).to_degrees()).scale(if locked { 1.25 } else { 1.0 }), 1.0);
    }

    fn draw_effects(&self, c: &mut Canvas) {
        if let Some(f) = self.flash {
            let k = (f.age / 0.55 * std::f32::consts::PI).sin() * 0.55;
            c.glow(&Pic::Soft, Tf::at(self.l.cx, f.y).scale(self.l.w * 0.62), f.color, k);
        }
        for p in &self.sparks.all {
            let (k, [r, g, b]) = (p.left(), p.look.color());
            if p.look.glows() { c.glow(&Pic::Soft, Tf::at(p.x, p.y).scale(p.radius() * 3.2), [r, g, b], 0.42 * k) }
            c.tint(&Pic::Dot, Tf::at(p.x, p.y).scale(p.radius()), [r, g, b], k);
        }
        for b in &self.bolts {
            let k = (b.age / BOLT_TIME).powi(2);
            let at = |k: f32| (b.from.0 + (b.to.0 - b.from.0) * k, b.from.1 + (b.to.1 - b.from.1) * k - (k * std::f32::consts::PI).sin() * 40.0);
            let ((x, y), color) = (at(k), b.look.color());
            for i in 1..7 { let t = (k - i as f32 * 0.035).max(0.0); let q = at(t); c.glow(&Pic::Soft, Tf::at(q.0, q.1).scale(12.0 - i as f32), color, 0.5 - i as f32 * 0.07) }
            if b.arrow {
                let tail = at((k - 0.1).max(0.0));
                c.line(tail, (x, y), 2.2, [0.42, 0.28, 0.14, 1.0]);
                c.put(&Pic::Head, Tf::at(x, y).rot((y - tail.1).atan2(x - tail.0).to_degrees()).scale(0.42), 1.0);
            } else {
                c.glow(&Pic::Soft, Tf::at(x, y).scale(20.0), color, 0.8);
                c.tint(&Pic::Dot, Tf::at(x, y).scale(4.5), [1.0, 0.97, 0.88], 1.0);
            }
        }
        for f in &self.floats {
            let k = if f.age < 0.75 { 1.0 } else { (1.1 - f.age) / 0.35 };
            let s = if f.age < 0.14 { 0.6 + f.age * 4.6 } else { 1.24 - (f.age - 0.14) * 0.25 };
            let plain = f.text.is_ascii();
            let t = label(&f.text, if plain { 26.0 } else { 17.0 }, f.color).face(if plain { Face::Number } else { Face::Bold }).stroke(0x000000ff, if plain { 5.0 } else { 3.6 });
            c.put_label(t, Tf::at(f.x, f.y - 36.0 * crate::motion::out(f.age)).scale(s), k);
        }
    }

    fn draw_look(&self, c: &mut Canvas, look: Look) {
        let l = &self.l;
        match look {
            Look::Card(card, uid) => {
                let x = uid.map_or(l.cx - 150.0, |u| self.spot(Ref::Unit(u)).0);
                let right = x < l.w / 2.0;
                let x = if right { x + 135.0 } else { x - 135.0 };
                let t = Tf::at(x, H / 2.0 - 4.0).scale(size::CAST);
                c.put(&Pic::Shade(Shape::Card), t, 1.0);
                c.card(card, None, t, 1.0);
                // what its keywords mean, those gained in battle included
                let kws = uid.and_then(|u| self.view.unit(u)).map_or(card.def().keywords, |u| u.keywords);
                let (hx, mut y) = (if right { x + 106.0 } else { x - 106.0 - 150.0 }, 78.0);
                let mut help = |c: &mut Canvas, title: &str, text: &str| {
                    let body = label(text, 9.6, 0x2a1c0cff).face(Face::Plain).left().top().width(134.0).line_height(1.35);
                    let h = 25.0 + body.high();
                    c.put(&boxed(Skin::Parchment, 150.0, h), Tf::at(hx, y), 1.0);
                    c.label(label(title, 11.5, 0x8e1b17ff).left(), hx + 8.0, y + 12.0);
                    c.label(body, hx + 8.0, y + 20.0);
                    y += h + 12.0;
                };
                for k in kws.iter() { let (name, text) = words::keyword(k); help(c, name, text) }
                if card.def().positional { help(c, "대열", "놓는 자리에 따라 효과가 달라집니다.") }
                if !card.def().flavor.is_empty() && kws.is_empty() { help(c, if card.def().title.is_empty() { card.def().name } else { card.def().title }, card.def().flavor) }
            }
            Look::Hero(p) => {
                let pl = &self.view.players[p];
                let h = pl.hero.def();
                let text = label(h.power.text, 12.0, 0x2a1c0cff).face(Face::Plain).left().top().width(270.0).line_height(1.4);
                let (w, high) = (300.0, 116.0 + text.high());
                let (x, y) = (l.cx - w / 2.0, 191.0 - high / 2.0);
                c.put(&boxed(Skin::Parchment, w, high), Tf::at(x, y), 1.0);
                c.label(label(h.name, 18.0, 0x2a1c0cff).left(), x + 15.0, y + 20.0);
                c.label(label(h.title, 10.5, 0x5b4322ff).face(Face::Plain).left(), x + 15.0, y + 37.0);
                c.label(label(format!("{} ({})", h.power.name, h.power.cost), 13.0, 0x1f4f8cff).left(), x + 15.0, y + 58.0);
                c.label(text.clone(), x + 15.0, y + 68.0);
                let armor = if pl.hero.armor > 0 { format!(" · 방어도 {}", pl.hero.armor) } else { String::new() };
                let y = y + 80.0 + text.high();
                c.label(label(format!("체력 {}/{}{armor} · 타락 {}/10 · 덱 {}장 · 손패 {}장", pl.hero.hp.max(0), pl.hero.max_hp, pl.corruption, pl.deck.len(), pl.hand.len()), 10.0, 0x3b2a12ff).left(), x + 15.0, y);
                c.label(label("타락이 10에 이르면 반지가 주인을 삼켜 8의 피해를 입습니다.", 9.2, 0x6b4a1dff).face(Face::Plain).left(), x + 15.0, y + 17.0);
            }
        }
    }

    fn draw_hint(&self, c: &mut Canvas, mine: bool) {
        if self.cfg.tutorial || !mine || self.view.turns_taken[ME] > 2 || self.mode != Mode::Idle || self.look.is_some() || self.toast.is_some() { return }
        let text = if self.view.turns_taken[ME] == 1 { "손패를 위로 끌어 전장에 놓으세요.\n옆으로 밀면 카드를 훑어봅니다." } else { "내 하수인에서 적에게 끌어 공격하세요.\n무엇이든 누르면 자세히 봅니다." };
        c.label(label(text, 9.6, 0xf3e6c4ff).left().stroke(0x000000ff, 2.8), self.l.mat[0], H - 70.0);
    }

    fn draw_banner(&self, c: &mut Canvas, b: &Banner) {
        let (k, y) = (crate::motion::out(b.age / 0.26), H / 2.0 - 9.0);
        c.put(&Pic::Band, Tf::at(self.l.w / 2.0, y), k);
        c.put_label(banner_label(&b.text), Tf::at(self.l.w / 2.0, y - if b.sub.is_empty() { 0.0 } else { 9.0 }).scale(0.7 + 0.3 * k), k);
        if !b.sub.is_empty() { c.label_with(label(b.sub, 12.5, 0xe6d3a8ff).face(Face::Plain), self.l.w / 2.0, y + 20.0, k) }
    }

    fn draw_coach(&self, c: &mut Canvas) {
        let (Some(step), Some([x, y, w, h])) = (self.coach(), self.coach_rect()) else { return };
        let dim = matches!(step.wait, Wait::Tap).then_some([0.0, 0.0, 0.0, 0.6]);
        let full = self.l.w;
        match (self.spotlight(), dim) {
            (Some([sx, sy, sw, sh]), dim) => {
                if let Some(d) = dim {
                    let top = sy.max(0.0);
                    for r in [[0.0, 0.0, full, top], [0.0, sy + sh, full, (H - sy - sh).max(0.0)], [0.0, top, sx.max(0.0), sy + sh - top], [sx + sw, top, (full - sx - sw).max(0.0), sy + sh - top]] { c.rect(r, d) }
                }
                let k = 0.7 + 0.3 * (self.t * 4.0).sin();
                for (d, t, a) in [(2.0, 5.0, 0.3), (0.0, 2.0, 1.0)] {
                    let [x, y, w, h] = crate::layout::grow([sx, sy, sw, sh], d);
                    let g = [1.0, 0.84, 0.42, a * k];
                    for r in [[x, y, w, t], [x, y + h - t, w, t], [x, y + t, t, h - 2.0 * t], [x + w - t, y + t, t, h - 2.0 * t]] { c.rect(r, g) }
                }
            }
            (None, Some(d)) => c.rect([0.0, 0.0, full, H], d),
            _ => {}
        }
        c.put(&boxed(Skin::Parchment, w, h), Tf::at(x, y), 1.0);
        c.label(label(format!("튜토리얼 {}/{}", self.lesson_number(), tutorial::STEPS.len()), 9.0, 0x7a5420ff).left().spacing(1.0), x + 11.0, y + 12.0);
        c.label(label(step.title, 13.5, 0x3b2208ff).left(), x + 11.0, y + 28.0);
        c.label(label(step.text, 10.5, 0x2a1c0cff).face(Face::Plain).left().top().width(w - 22.0).line_height(1.38).strong(0x8e1b17ff), x + 11.0, y + 40.0);
        if matches!(step.wait, Wait::Act { .. }) { c.label(label("직접 해 보세요", 10.5, 0x2e6b2eff).left(), x + 11.0, y + h - 14.0) }
        for b in self.buttons() {
            let [x, y, w, h] = b.rect;
            if b.act == Do::Skip { c.label(label(b.label, 9.5, 0x7a5420ff).face(Face::Plain), x + w / 2.0, y + h / 2.0); continue }
            c.put(&boxed(Skin::Brown, w, h), Tf::at(x, y), 1.0);
            c.label(label(b.label, 11.0, 0xfff3c4ff), x + w / 2.0, y + h / 2.0);
        }
    }

    /// Leaving, and the result.
    fn draw_window(&self, c: &mut Canvas) {
        let mid = self.l.w / 2.0;
        let k = if let Some(o) = self.over {
            let k = crate::motion::out(self.over_age / 0.5);
            c.rect([0.0, 0.0, self.l.w, H], [0.0, 0.0, 0.0, 0.72 * k]);
            let (text, color) = match o { Outcome::Win => ("승리", 0xf3d98bff), Outcome::Lose => ("패배", 0xe0a090ff), Outcome::Draw => ("무승부", 0xe6d3a8ff) };
            c.put_label(label(text, 60.0, color).stroke(0x000000ff, 7.0).spacing(14.0), Tf::at(mid, 150.0).scale(1.5 - 0.5 * k), k);
            c.label_with(label(self.result_text(), 15.0, 0xe6d3a8ff).face(Face::Plain), mid, 208.0, k);
            k
        } else if self.ask_quit {
            c.rect([0.0, 0.0, self.l.w, H], [0.0, 0.0, 0.0, 0.72]);
            c.label(label("전투를 그만두시겠습니까?", 24.0, 0xf3d98bff).stroke(0x000000ff, 4.0).spacing(2.0), mid, 156.0);
            let sub = if self.cfg.tutorial { "튜토리얼은 메뉴에서 언제든 다시 할 수 있습니다." } else if self.view.story.is_some() { "이 장은 다시 도전할 수 있습니다." } else { "패배로 기록됩니다." };
            c.label(label(sub, 13.0, 0xe6d3a8ff).face(Face::Plain), mid, 188.0);
            1.0
        } else { return };
        for b in self.buttons() {
            let [x, y, w, h] = b.rect;
            c.put(&boxed(Skin::Plate, w, h), Tf::at(x, y), k);
            c.label_with(label(b.label, 14.0, 0xf3d98bff).spacing(1.0), x + w / 2.0, y + h / 2.0, k);
        }
    }
}

use crate::motion::hold;
