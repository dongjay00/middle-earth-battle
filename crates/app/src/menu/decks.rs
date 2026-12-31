//! 덱 편집기: thirty cards of one faction and the neutral ones.
use super::versus::thumb;
use super::*;
use crate::ui::{INK, INK2};
use crate::words;
use meb_domain::{Rarity, deck::{DECK_SIZE, DECKS, max_copies, pool_for, problems}};

impl Menus {
    pub(super) fn copies(&self, c: CardId) -> usize { self.deck.cards.iter().filter(|x| **x == c).count() }

    pub(super) fn deck_act(&mut self, a: Act) {
        match a {
            Act::Open(id) => if let Some(d) = self.data.decks.iter().find(|d| d.id == id) { self.deck = d.clone() },
            Act::NewDeck => { let id = self.fresh(); self.deck = blank(self.deck.faction, id) }
            Act::Rename => self.out.push(Out::Ask(self.deck.name.clone())),
            Act::Factions => self.factions = true,
            Act::Take(f) => {
                self.factions = false;
                if f != self.deck.faction {
                    // a name the player has not touched follows the faction
                    if self.deck.name == blank(self.deck.faction, 0).name { self.deck.name = blank(f, 0).name }
                    (self.deck.faction, self.deck.hero) = (f, deck_of(f).hero());
                    self.deck.cards.retain(|c| c.def().faction == Faction::Neutral);
                    self.scrolls.clear();
                }
            }
            Act::Hero(h) => self.deck.hero = h,
            Act::Own(o) => { self.own = o; self.scrolls.remove(&4); }
            Act::Cost(c) => { self.cost = c; self.scrolls.remove(&4); }
            Act::Add(c) => {
                if self.deck.cards.len() >= DECK_SIZE { self.say("덱이 가득 찼습니다") }
                else if self.copies(c) >= max_copies(c.def()) { self.say(if c.def().rarity == Rarity::Legendary { "전설 카드는 1장까지" } else { "같은 카드는 2장까지" }) }
                else { self.deck.cards.push(c); self.sound(Sfx::Draw) }
            }
            Act::Remove(c) => if let Some(i) = self.deck.cards.iter().rposition(|x| *x == c) { self.deck.cards.remove(i); },
            Act::Fill => self.deck.cards = deck_of(self.deck.faction).cards(),
            Act::Delete => {
                self.data.decks.retain(|d| d.id != self.deck.id);
                if self.versus.deck.as_ref() == Some(&self.deck.id) { self.versus.deck = None }
                let id = self.fresh();
                self.deck = self.data.decks.first().cloned().unwrap_or_else(|| blank(self.deck.faction, id));
                self.save();
                self.say("삭제했습니다");
            }
            Act::Save => {
                self.sound(Sfx::Horn);
                match self.data.decks.iter_mut().find(|d| d.id == self.deck.id) { Some(d) => *d = self.deck.clone(), None => self.data.decks.push(self.deck.clone()) }
                self.save();
                self.say(if self.deck.ready() { "저장했습니다" } else { "저장했습니다 (완성되지 않은 덱은 대전에 쓸 수 없습니다)" });
            }
            _ => {}
        }
    }
    /// A number no deck has yet.
    fn fresh(&mut self) -> u32 {
        loop { self.chance(1); if self.data.decks.iter().all(|d| d.id != format!("d{}", self.seed)) { return self.seed } }
    }

    /// The cards on offer, by the filters.
    pub(super) fn pool(&self) -> Vec<CardId> {
        pool_for(self.deck.faction).into_iter().filter(|c| {
            let c = c.def();
            self.cost.is_none_or(|n| c.cost.min(7) == n) && self.own.is_none_or(|own| own == (c.faction != Faction::Neutral))
        }).collect()
    }

    pub(super) fn deck_page(&self, p: &mut Page<Act>) {
        let d = &self.deck;
        let [x, y, w, h] = p.sheet(&self.l, "덱 편집기", "누르면 추가 · 길게 누르면 크게 보기", Act::Back);
        let side = 232.0;
        let gw = w - side - 14.0;
        let mut top = y + 2.0;
        top += p.seg(x, top, gw, 10.8, [(None, "전체"), (Some(true), words::faction(d.faction)), (Some(false), "중립")].map(|(o, n)| (n.to_string(), self.own == o, Act::Own(o)))) + 5.0;
        top += p.seg(x, top, gw, 10.8, std::iter::once(("모든 비용".to_string(), self.cost.is_none(), Act::Cost(None)))
            .chain((0..8).map(|c| (if c == 7 { "7+".into() } else { c.to_string() }, self.cost == Some(c), Act::Cost(Some(c)))))) + 6.0;
        let pool = self.pool();
        p.scroll(4, [x, top, gw, y + h - top - 4.0], false, self.scrolled(4), |p, from| grid(p, x, gw - 6.0, from, 92.0, &pool, |p, c, r| {
            let (n, max) = (self.copies(c), max_copies(c.def()));
            thumb(p, c, r, if n >= max { 0.45 } else { 1.0 }, (n > 0).then(|| format!("{n}/{max}")));
            p.hit_or(r, c.def().name, Act::Add(c), Some(Act::Look(c)));
        }));

        // the deck itself
        let (sx, sw) = (x + gw + 14.0, side);
        p.boxed(Skin::Groove, [sx, y, sw, h - 4.0]);
        let (sx, sw) = (sx + 9.0, sw - 18.0);
        let mut y0 = y + 8.0;
        p.scroll(5, [sx, y0, sw, 24.0], true, self.scrolled(5), |p, from| {
            let mut at = from;
            for (name, on, act) in self.data.decks.iter().map(|k| (k.name.as_str(), k.id == d.id, Act::Open(k.id.clone()))).chain([("+ 새 덱", false, Act::NewDeck)]) {
                let l = label(name, 10.5, if on { GOLD } else { INK });
                let r = [at, y0, (l.wide() + 16.0).round(), 21.0];
                p.boxed(if on { Skin::Raised } else { Skin::Tab }, r);
                p.text(l, r[0] + r[2] / 2.0, r[1] + 10.5);
                p.hit(r, name, act);
                at += r[2] + 5.0;
            }
            at
        });
        y0 += 28.0;
        p.boxed(Skin::Paper, [sx, y0, sw, 24.0]);
        p.text(label(&d.name, 12.5, INK).left(), sx + 8.0, y0 + 12.0);
        p.text(plain("이름 바꾸기", 8.6, INK2), sx + sw - 30.0, y0 + 12.0);
        p.hit([sx, y0, sw, 24.0], "이름", Act::Rename);
        y0 += 29.0;
        p.boxed(Skin::Enamel(d.faction), [sx, y0, sw, 25.0]);
        p.tint(Pic::Emblem(d.faction), Tf::at(sx + 15.0, y0 + 12.5).scale(0.17), [0.95, 0.85, 0.55], 1.0);
        p.text(label(words::faction(d.faction), 12.0, GOLD).left(), sx + 29.0, y0 + 12.5);
        p.text(label("진영 바꾸기", 9.0, 0xf3d98bcc), sx + sw - 32.0, y0 + 12.5);
        p.hit([sx, y0, sw, 25.0], "진영 바꾸기", Act::Factions);
        y0 += 30.0;
        y0 += p.seg(sx, y0, sw, 10.5, deck_of(d.faction).heroes.map(HeroId::of).map(|h| (h.def().name.to_string(), h == d.hero, Act::Hero(h)))) + 6.0;
        for i in 0..8 {
            let n = d.cards.iter().filter(|c| c.def().cost.min(7) == i).count() as f32;
            let (bx, high) = (sx + i as f32 * 19.0, (n * 2.6).min(22.0));
            p.rect([bx, y0 + 22.0 - high, 13.0, high], [0.54, 0.35, 0.11, 1.0]);
            p.rect([bx, y0 + 22.0, 13.0, 0.8], [0.29, 0.16, 0.05, 0.8]);
            p.text(plain(if i == 7 { "7+".into() } else { i.to_string() }, 7.5, INK2), bx + 6.5, y0 + 28.0);
        }
        let full = d.cards.len() == DECK_SIZE;
        p.text(label(format!("{}/{DECK_SIZE}", d.cards.len()), 16.0, if full { 0x2f6a2cff } else { INK }), sx + sw - 26.0, y0 + 14.0);
        y0 += 37.0;
        let foot = y + h - 40.0;
        let problem = problems(d.faction, &d.cards).first().filter(|_| !d.cards.is_empty()).map(|x| x.to_string());
        let end = foot - if problem.is_some() { 15.0 } else { 3.0 };
        p.scroll(6, [sx, y0, sw, end - y0], false, self.scrolled(6), |p, from| {
            let list = counted(&d.cards);
            for (i, (c, n)) in list.iter().enumerate() {
                let r = [sx, from + i as f32 * 23.0, sw - 5.0, 21.0];
                if !p.sees(r) { continue }
                let c0 = c.def();
                p.boxed(Skin::Dark, r);
                p.tint(Pic::Dot, Tf::at(r[0] + 12.0, r[1] + 10.5).scale(8.0), [0.12, 0.31, 0.54], 1.0);
                p.text(label(c0.cost.to_string(), 10.5, 0xffffffff), r[0] + 12.0, r[1] + 10.5);
                p.text(label(c0.name, 10.8, if c0.rarity == Rarity::Legendary { 0xffd27aff } else { 0xf3e8ccff }).left(), r[0] + 26.0, r[1] + 10.5);
                if *n > 1 { p.text(label(format!("×{n}"), 10.5, GOLD), r[0] + r[2] - 14.0, r[1] + 10.5) }
                p.hit_or(r, format!("빼기 {}", c0.name), Act::Remove(*c), Some(Act::Look(*c)));
            }
            if list.is_empty() { p.text(plain("왼쪽에서 카드를 눌러 덱을 채우세요.\n여기서 누르면 뺍니다.", 10.2, INK2).left().top().line_height(1.5), sx, from + 6.0) }
            from + list.len() as f32 * 23.0
        });
        if let Some(t) = problem { p.text(label(t, 9.2, 0x8e1b17ff).left(), sx, foot - 7.0) }
        p.button([sx, foot, 60.0, 27.0], "기본 덱", Style::Tab, Act::Fill);
        p.button([sx + 65.0, foot, 46.0, 27.0], "삭제", Style::Tab, Act::Delete);
        p.button([sx + 116.0, foot, sw - 116.0, 27.0], "저장", Style::Gold, Act::Save);

        if self.factions {
            let mid = self.l.w / 2.0;
            p.cover(&self.l, 0.82, Act::Close);
            p.text(label("진영 선택", 19.0, GOLD).spacing(4.0), mid, 74.0);
            p.text(plain("진영을 바꾸면 중립 카드만 덱에 남습니다", 10.5, PALE), mid, 97.0);
            for (i, k) in DECKS.iter().enumerate() {
                let r = [mid - 235.0 + (i % 3) as f32 * 160.0, 118.0 + (i / 3) as f32 * 104.0, 150.0, 94.0];
                if k.faction == d.faction { p.rect(crate::layout::grow(r, 2.5), [0.95, 0.85, 0.55, 1.0]) }
                p.boxed(Skin::Enamel(k.faction), r);
                p.tint(Pic::Emblem(k.faction), Tf::at(r[0] + 75.0, r[1] + 28.0).scale(0.3), [0.95, 0.85, 0.55], 1.0);
                p.text(label(words::faction(k.faction), 13.5, GOLD), r[0] + 75.0, r[1] + 59.0);
                p.text(plain(k.name, 10.0, 0xe6d3a8ff), r[0] + 75.0, r[1] + 77.0);
                p.hit(r, words::faction(k.faction), Act::Take(k.faction));
            }
        }
    }
}

/// Cards in rows, as many across as fit. Returns where they end.
pub(super) fn grid(p: &mut Page<Act>, x: f32, w: f32, from: f32, least: f32, cards: &[CardId], mut each: impl FnMut(&mut Page<Act>, CardId, crate::layout::Rect)) -> f32 {
    let cols = (w / least).floor().max(2.0);
    let (cw, ch) = (w / cols, w / cols * 1.375);
    for (i, c) in cards.iter().enumerate() {
        let r = [x + (i as f32 % cols) * cw + 3.0, from + (i as f32 / cols).floor() * ch + 3.0, cw - 6.0, ch - 6.0];
        if p.sees(r) { each(p, *c, r) }
    }
    from + (cards.len() as f32 / cols).ceil() * ch
}
