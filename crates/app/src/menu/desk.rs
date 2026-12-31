//! The pages as a mouse on a monitor wants them: everything of a page in sight at once, small type, and what is under
//! the pointer answering to it. Places are those of 1.x's 1600 × 900 page at 4/9 of their size.
use super::*;
use super::library::{NOTE, TABS, by_painter, spelled};
use super::versus::level;
use crate::assets::CREDITS;
use crate::layout::{DESK, Rect};
use crate::sprites::Face;
use crate::ui::{BANNER, INK, INK2};
use crate::words;
use meb_domain::{Rarity, deck::{DECK_SIZE, DECKS, max_copies, problems}};

const SMALL: f32 = 6.7;
/// The size of a card in a row, and the room it takes.
type Cell = (f32, f32, f32);
const POOL: Cell = (0.364, 60.4, 86.0);
const SHELF: Cell = (0.444, 81.0, 105.0);

fn section(p: &mut Page<Act>, text: &str, x: f32, y: f32) { p.text(label(text, 8.0, INK2).left().spacing(1.3), x, y) }

/// Cards in rows across `r`, in the middle of it.
fn rows(p: &mut Page<Act>, (s, cw, ch): Cell, r: Rect, from: f32, cards: &[CardId], mut each: impl FnMut(&mut Page<Act>, CardId, Rect, f32)) -> f32 {
    let cols = ((r[2] - 6.0) / cw).floor().max(1.0);
    let left = r[0] + (r[2] - 6.0 - cols * cw) / 2.0;
    let (w, h) = (150.0 * s, 210.0 * s);
    for (i, c) in cards.iter().enumerate() {
        let (x, y) = (left + (i as f32 % cols) * cw + (cw - w) / 2.0, from + (i as f32 / cols).floor() * ch + 5.0);
        let r = [x, y, w, h];
        if !p.sees([x, y - 6.0, w, h + 12.0]) { continue }
        let lift = if p.hot(r) { 2.8 } else { 0.0 };
        each(p, *c, r, lift);
    }
    from + (cards.len() as f32 / cols).ceil() * ch + 4.0
}
/// How many there are of a card, at its right edge.
fn badge(p: &mut Page<Act>, text: String, [x, y, w, h]: Rect) {
    let l = label(text, 6.2, GOLD);
    let bw = (l.wide() + 7.0).round();
    let r = [x + w - bw + 2.0, y + h * 0.46, bw, 10.0];
    p.boxed(Skin::Dark, r);
    p.text(l, r[0] + bw / 2.0, r[1] + 5.0);
}

impl Menus {
    fn left(&self) -> f32 { self.l.inset[0] }

    pub(super) fn desk_title(&self, p: &mut Page<Act>) {
        let (l, mid) = (&self.l, self.l.w / 2.0);
        p.pic(Pic::Art("bg_menu", l.w.ceil() as u16, H as u16, 0), Tf::at(0.0, 0.0), 1.0);
        p.rect([0.0, 0.0, l.w, H], [0.05, 0.035, 0.024, 0.76]);
        for e in &self.embers.all { p.tint(Pic::Dot, Tf::at(e.x, e.y).scale(e.radius()), e.look.color(), e.left().min(0.8)) }
        let rise = 13.0 * (1.0 - crate::motion::out(self.t / 0.7));
        p.text(label("THE WAR OF THE RING", 8.0, 0xc9a24aff).face(Face::Number).spacing(4.0), mid, 47.5 + rise);
        p.text(label("가운데땅 전투", 45.0, 0xefcf7dff).stroke(0x1a0d05ff, 3.0).spacing(4.5), mid, 86.0 + rise);
        p.pic(Pic::Rule, Tf::at(mid, 123.0 + rise).scale(0.7), 1.0);
        p.text(label("반지 전쟁의 카드 연대기", 10.7, 0xe6d3a8ff).spacing(3.6), mid, 137.5 + rise);

        let done = CHAPTERS.iter().filter(|c| self.data.has_cleared(c.id)).count();
        let items = [
            ("튜토리얼", if self.data.has_cleared(TUTORIAL) { "규칙 다시 익히기 · 완료".into() } else { "처음이라면 여기부터".to_string() }, Act::Tutorial),
            ("스토리", format!("『호빗』에서 『반지의 제왕』까지 · {done}/{}장", CHAPTERS.len()), Act::Go(Place::Story)),
            ("1인 대전", "컴퓨터와 겨루기".into(), Act::Go(Place::Versus)),
            ("덱 편집", "나만의 30장 덱 만들기".into(), Act::Go(Place::Decks)),
            ("카드 도감", format!("{}장의 카드", library::shown().count()), Act::Go(Place::Collection)),
            ("온라인 대전", "준비 중".into(), Act::Nothing),
        ];
        let (w, h) = (147.0, 46.0);
        for (i, (name, sub, act)) in items.into_iter().enumerate() {
            let r = [mid - 1.5 * w - 8.0 + (i % 3) as f32 * (w + 8.0), 209.0 + (i / 3) as f32 * (h + 7.0) + rise * 1.4, w, h];
            let on = act != Act::Nothing;
            let hot = on && p.hot(r);
            let y = r[1] - if hot { 1.8 } else { 0.0 } + if hot && p.down.is_some() { 1.0 } else { 0.0 };
            p.boxed(Skin::Door(hot), [r[0], y, w, h]);
            let dim = |c: u32| if on { c } else { c & 0xffffff00 | 0x80 };
            p.text(label(name, 13.4, dim(GOLD)).spacing(1.4), r[0] + w / 2.0, y + 17.5);
            p.text(plain(sub, 6.2, dim(PALE)), r[0] + w / 2.0, y + 32.5);
            if on { p.hit(r, name, act) }
        }
        let right = self.left() + DESK - 11.5;
        p.button([right - 38.0, 9.8, 38.0, 15.0], "그림 출처", Style::Leather, Act::Go(Place::Credits));
        p.button([right - 87.0, 9.8, 45.0, 15.0], if self.data.sound { "♪ 소리 켜짐" } else { "♪ 소리 꺼짐" }, Style::Leather, Act::Sound);
        if let Some(name) = self.offer_name() { p.button([self.left() + 11.5, 9.8, 82.0, 16.0], &name, Style::Gold, Act::Update) }
        p.text(plain(self.footer(), 5.8, 0xa8916aff), mid, 384.0);
    }

    pub(super) fn desk_versus(&self, p: &mut Page<Act>) {
        let (v, x0) = (&self.versus, self.left());
        if self.peek { p.over = None }
        p.sheet(&self.l, "1인 대전", "진영과 영웅을 고르고 컴퓨터와 겨루세요", Act::Back);
        section(p, "나의 진영", x0 + 27.0, 43.5);
        for (i, d) in DECKS.iter().enumerate() {
            let on = i == v.mine;
            let r = [x0 + 20.0 + i as f32 * (BANNER.0 + 6.2), 57.0, BANNER.0, BANNER.1];
            let lift = if on { 4.4 } else if p.hot(r) { 2.7 } else { 0.0 };
            p.pic(Pic::Banner(if on { v.hero } else { d.hero() }, i as u8, on), Tf::at(r[0], r[1] - lift), 1.0);
            p.hit(r, d.name, Act::Mine(i));
        }
        let mid = x0 + DESK / 2.0;
        for (a, b) in [(x0 + 60.0, mid - 6.0), (mid + 6.0, x0 + DESK - 60.0)] { p.rect([a, 242.3, b - a, 0.5], [0.42, 0.27, 0.07, 0.6]) }
        p.tint(Pic::Dot, Tf::at(mid, 242.5).scale(1.4), [0.42, 0.27, 0.07], 1.0);
        for x in [289.2, 505.0] { p.rect([x0 + x, 250.0, 0.4, 138.0], [0.42, 0.27, 0.07, 0.25]) }

        // mine
        let x = x0 + 22.0;
        section(p, "영웅", x, 255.0);
        for (i, id) in DECKS[v.mine].heroes.map(HeroId::of).into_iter().enumerate() {
            let (h, on, r) = (id.def(), id == v.hero, [x + i as f32 * 128.0, 263.0, 124.0, 36.0]);
            p.boxed(Skin::Ghost, r);
            if on { p.boxed(Skin::Chosen, r) } else if p.hot(r) { p.rect(r, [0.42, 0.27, 0.07, 0.14]) }
            p.pic(Pic::Medal(h.art), Tf::at(r[0] + 17.5, r[1] + 18.0).scale(0.56), 1.0);
            p.text(label(h.name, 7.4, if on { GOLD } else { INK }).left(), r[0] + 36.0, r[1] + 8.5);
            p.text(plain(format!("{} ({}) · {}", h.power.name, h.power.cost, h.power.text), 5.6, if on { 0xe6d3a8ff } else { INK2 }).left().top().width(84.0).line_height(1.3), r[0] + 36.0, r[1] + 14.0);
            p.hit(r, h.name, Act::MyHero(id));
        }
        section(p, "덱", x, 311.0);
        let own = self.data.decks.iter().filter(|d| d.faction == DECKS[v.mine].faction && d.ready());
        let choices: Vec<_> = std::iter::once(("기본 덱".to_string(), v.deck.is_none(), Act::MyDeck(None)))
            .chain(own.map(|d| (d.name.clone(), v.deck.as_ref() == Some(&d.id), Act::MyDeck(Some(d.id.clone())))))
            .chain([("+ 덱 편집기".to_string(), false, Act::Go(Place::Decks))]).collect();
        let mut end = 0.0;
        p.scroll(2, [x, 319.0, 258.0, 50.0], false, self.scrolled(2), |p, from| { end = from + p.seg(x, from, 250.0, SMALL, choices); end });
        p.button([x, (end + 5.0).min(373.0), 34.0, 13.0], "덱 보기", Style::Leather, Act::Peek);

        // theirs
        let (x, w) = (x0 + 301.0, 192.0);
        section(p, "상대", x, 255.0);
        let (first, cw, ch) = (39.0, (w - 39.0) / 3.0, 16.0);
        p.boxed(Skin::Ghost, [x, 263.0, w, ch * 2.0]);
        p.cell([x, 263.0, first, ch * 2.0], "무작위".into(), SMALL, v.foe.is_none(), Act::Foe(None));
        for (i, d) in DECKS.iter().enumerate() {
            p.cell([x + first + (i % 3) as f32 * cw, 263.0 + (i / 3) as f32 * ch, cw, ch], words::faction(d.faction).into(), SMALL, v.foe == Some(i), Act::Foe(Some(i)));
        }
        let mut y = 300.0;
        if let Some(f) = v.foe {
            y += p.seg(x, y, w, SMALL, std::iter::once(("영웅 무작위".to_string(), v.foe_hero.is_none(), Act::FoeHero(None)))
                .chain(DECKS[f].heroes.map(HeroId::of).map(|h| (h.def().name.to_string(), v.foe_hero == Some(h), Act::FoeHero(Some(h)))))) + 5.0;
        }
        section(p, "난이도", x, y + 7.0);
        p.seg(x, y + 15.0, w, SMALL, [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard].map(|d| (level(d).to_string(), v.level == d, Act::Level(d))));

        // the rest
        let x = x0 + 517.0;
        section(p, "선공", x, 255.0);
        p.seg(x, 263.0, 172.0, SMALL, [(None, "무작위"), (Some(0), "내가 먼저"), (Some(1), "상대가 먼저")].map(|(f, n)| (n.to_string(), v.first == f, Act::First(f))));
        section(p, "시작 체력", x, 291.0);
        p.seg(x, 299.0, 172.0, SMALL, [20, 30, 40].map(|n| (n.to_string(), v.hp == n, Act::Hp(n))));
        p.button([x, 357.0, 172.0, 30.0], "전투 시작", Style::Gold, Act::Fight);

        if self.peek {
            let cards = self.own_cards();
            let name = v.deck.as_ref().and_then(|id| self.data.decks.iter().find(|d| d.id == *id)).map_or(DECKS[v.mine].name, |d| &d.name);
            p.cover(&self.l, 0.66, Act::Close);
            p.over = self.pointer;
            let r = [mid - 290.0, 14.0, 580.0, 372.0];
            p.boxed(Skin::Parchment, r);
            p.hit(r, "덱", Act::Nothing);
            p.text(label(name, 12.4, INK).spacing(1.0), mid, 30.0);
            p.text(plain(format!("{} · {}장", v.hero.def().name, cards.len()), 7.0, INK2), mid, 43.0);
            let list = counted(&cards);
            let ids: Vec<CardId> = list.iter().map(|c| c.0).collect();
            let inner = [r[0] + 10.0, 52.0, r[2] - 20.0, 306.0];
            p.scroll(3, inner, false, self.scrolled(3), |p, from| rows(p, (0.444, 78.0, 100.0), inner, from, &ids, |p, c, r, _| {
                p.card(c, r[0] + r[2] / 2.0, r[1] + r[3] / 2.0, 0.444, 1.0);
                let n = list.iter().find(|x| x.0 == c).map_or(1, |x| x.1);
                if n > 1 { badge(p, format!("×{n}"), r) }
            }));
            p.button([mid - 32.0, 363.0, 64.0, 17.0], "닫기", Style::Gold, Act::Close);
        }
    }

    pub(super) fn desk_decks(&self, p: &mut Page<Act>) {
        let d = &self.deck;
        if self.big.is_some() { p.over = None }
        let [x, y, w, h] = p.sheet(&self.l, "덱 편집기", "같은 카드는 2장, 전설은 1장까지 · 30장", Act::Back);
        let side = 182.0;
        let gw = w - side - 13.0;
        let filters = [(None, "전체"), (Some(true), words::faction(d.faction)), (Some(false), "중립")].map(|(o, n)| (n.to_string(), self.own == o, Act::Own(o)));
        let wide = filters.iter().map(|f| (label(&f.0, SMALL, INK).wide() + SMALL * 2.1).round()).sum::<f32>();
        p.seg(x, y, gw, SMALL, filters);
        let top = y + 5.0 + p.seg(x + wide + 6.0, y, gw, SMALL, std::iter::once(("비용".to_string(), self.cost.is_none(), Act::Cost(None)))
            .chain((0..8).map(|c| (if c == 7 { "7+".into() } else { c.to_string() }, self.cost == Some(c), Act::Cost(Some(c))))));
        let area = [x, top, gw, y + h - top - 11.0];
        let pool = self.pool();
        p.scroll(4, area, false, self.scrolled(4), |p, from| rows(p, POOL, area, from, &pool, |p, c, r, lift| {
            let (n, max) = (self.copies(c), max_copies(c.def()));
            let at = [r[0], r[1] - lift, r[2], r[3]];
            p.card(c, at[0] + r[2] / 2.0, at[1] + r[3] / 2.0, POOL.0, if n >= max { 0.45 } else { 1.0 });
            if n > 0 { badge(p, format!("{n}/{max}"), at) }
            p.hit_or(r, c.def().name, Act::Add(c), Some(Act::Look(c)));
        }));
        p.text(plain("클릭: 덱에 추가 · 오른쪽 클릭: 크게 보기", 5.9, INK2), x + gw / 2.0, y + h - 4.0);

        // the deck itself
        let sx = x + gw + 13.0;
        p.boxed(Skin::Pane, [sx, y, side, h]);
        let (sx, sw, mut y0) = (sx + 5.5, side - 11.0, y + 5.5);
        let mut end = 0.0;
        p.scroll(5, [sx, y0, sw, 32.0], false, self.scrolled(5), |p, from| {
            end = from + p.seg(sx, from, sw - 6.0, SMALL, std::iter::once(("+ 새 덱".to_string(), false, Act::NewDeck)).chain(self.data.decks.iter().map(|k| (k.name.clone(), k.id == d.id, Act::Open(k.id.clone())))));
            end
        });
        y0 = end.min(y0 + 32.0) + 4.0;
        let name = [sx, y0, sw, 17.0];
        p.boxed(Skin::Paper, name);
        if p.hot(name) { p.rect(name, [1.0, 1.0, 1.0, 0.25]) }
        p.text(label(&d.name, 8.8, INK).left(), sx + 5.0, y0 + 8.5);
        p.text(plain("이름 바꾸기", 5.4, INK2), sx + sw - 18.0, y0 + 8.5);
        p.hit(name, "이름", Act::Rename);
        y0 += 21.0;
        y0 += p.seg(sx, y0, sw, 6.4, DECKS.iter().map(|k| (words::faction(k.faction).to_string(), k.faction == d.faction, Act::Take(k.faction)))) + 4.0;
        y0 += p.seg(sx, y0, sw, 6.4, deck_of(d.faction).heroes.map(HeroId::of).map(|h| (h.def().name.to_string(), h == d.hero, Act::Hero(h)))) + 5.0;
        for i in 0..8 {
            let n = d.cards.iter().filter(|c| c.def().cost.min(7) == i).count() as f32;
            let (bx, high) = (sx + i as f32 * 14.2, (n * 2.6).min(22.0));
            p.rect([bx, y0 + 22.0 - high, 11.4, high], [0.46, 0.29, 0.1, 1.0]);
            p.rect([bx, y0 + 22.0, 11.4, 0.4], [0.29, 0.16, 0.05, 0.5]);
            p.text(plain(if i == 7 { "7+".into() } else { i.to_string() }, 5.2, INK2), bx + 5.7, y0 + 27.0);
        }
        let full = d.cards.len() == DECK_SIZE;
        p.text(label(format!("{}/{DECK_SIZE}", d.cards.len()), 13.0, if full { 0x2e7a3eff } else { 0x8e1b17ff }), sx + sw - 23.0, y0 + 16.0);
        y0 += 34.0;
        let foot = y + h - 22.5;
        let problem = problems(d.faction, &d.cards).first().filter(|_| !d.cards.is_empty()).map(|x| x.to_string());
        let end = foot - if problem.is_some() { 11.0 } else { 4.0 };
        p.scroll(6, [sx, y0, sw, end - y0], false, self.scrolled(6), |p, from| {
            let list = counted(&d.cards);
            for (i, (c, n)) in list.iter().enumerate() {
                let r = [sx, from + i as f32 * 14.5, sw - 6.0, 13.2];
                if !p.sees(r) { continue }
                let (c0, mid) = (c.def(), r[1] + 6.6);
                p.boxed(Skin::Strip, r);
                if p.hot(r) { p.rect(r, [1.0, 0.85, 0.5, 0.14]) }
                let edge = match c0.rarity { Rarity::Rare => [0.18, 0.45, 0.78, 1.0], Rarity::Epic => [0.54, 0.23, 0.82, 1.0], Rarity::Legendary => [0.91, 0.54, 0.07, 1.0], _ => [0.6, 0.6, 0.6, 1.0] };
                p.rect([r[0], r[1], 1.8, r[3]], edge);
                p.tint(Pic::Dot, Tf::at(r[0] + 10.0, mid).scale(5.0), [0.2, 0.45, 0.72], 1.0);
                p.text(label(c0.cost.to_string(), 6.2, 0xffffffff), r[0] + 10.0, mid);
                p.text(label(c0.name, 6.5, 0xf4e2b4ff).left(), r[0] + 19.0, mid);
                if *n > 1 { p.text(label(format!("×{n}"), 6.4, GOLD), r[0] + r[2] - 9.0, mid) }
                p.hit_or(r, format!("빼기 {}", c0.name), Act::Remove(*c), Some(Act::Look(*c)));
            }
            if list.is_empty() { p.text(plain("왼쪽에서 카드를 골라 덱을 채우세요", 6.8, INK2), sx + sw / 2.0, from + 22.0) }
            from + list.len() as f32 * 14.5
        });
        if let Some(t) = problem { p.text(label(t, 5.9, 0x8e1b17ff).left(), sx, foot - 5.0) }
        p.button([sx + sw - 38.0, foot, 38.0, 17.0], "저장", Style::Gold, Act::Save);
        p.button([sx + sw - 71.0, foot, 29.0, 17.0], "삭제", Style::Tab, Act::Delete);
        p.button([sx + sw - 145.0, foot, 70.0, 17.0], "기본 덱 불러오기", Style::Tab, Act::Fill);
    }

    pub(super) fn desk_collection(&self, p: &mut Page<Act>) {
        let list = self.listed();
        if self.big.is_some() { p.over = None }
        let [x, y, w, h] = p.sheet(&self.l, "카드 도감", &format!("{}장", list.len()), Act::Back);
        let tabs = TABS.map(|t| (t.map_or("전체", words::faction).to_string(), self.tab == t, Act::Tab(t)));
        let wide = tabs.iter().map(|t| (label(&t.0, SMALL, INK).wide() + SMALL * 2.1).round()).sum::<f32>();
        p.seg(self.l.w / 2.0 - wide / 2.0, y, w, SMALL, tabs);
        let area = [x, y + 22.0, w, h - 22.0];
        p.scroll(7, area, false, self.scrolled(7), |p, from| rows(p, SHELF, area, from, &list, |p, c, r, lift| {
            p.card(c, r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - lift, if lift > 0.0 { SHELF.0 * 1.04 } else { SHELF.0 }, 1.0);
            p.hit_or(r, c.def().name, Act::Look(c), Some(Act::Look(c)));
        }));
    }

    pub(super) fn desk_credits(&self, p: &mut Page<Act>) {
        let [_, y, _, h] = p.sheet(&self.l, "그림 출처", "모든 삽화는 위키미디어 커먼즈의 퍼블릭 도메인 작품입니다", Act::Back);
        let (x, w) = (self.left() + 27.0, DESK - 54.0);
        p.scroll(8, [x, y, w, h], false, self.scrolled(8), |p, from| {
            let w = w - 9.0;
            let note = plain(NOTE, 7.1, INK).left().top().width(w - 18.0).line_height(1.65).strong(INK);
            p.rect([x, from, w, note.high() + 11.0], [0.0, 0.0, 0.0, 0.05]);
            p.rect([x, from, 1.4, note.high() + 11.0], [0.42, 0.27, 0.07, 1.0]);
            let mut y = from + note.high() + 22.0;
            p.text(note, x + 9.0, from + 5.0);
            let cols = 4.0;
            let cw = w / cols;
            for group in by_painter() {
                let name = label(spelled(CREDITS[group[0]].2), 9.6, INK).left();
                if p.sees([x, y, w, 16.0]) {
                    p.text(plain(format!("{}점", group.len()), 6.2, INK2).left(), x + name.wide() + 5.0, y + 7.0);
                    p.text(name, x, y + 6.0);
                    p.rect([x, y + 14.0, w, 0.5], [0.42, 0.27, 0.07, 0.4]);
                }
                y += 19.0;
                for (i, k) in group.iter().enumerate() {
                    let r = [x + (i as f32 % cols) * cw, y + (i as f32 / cols).floor() * 25.0, cw - 6.0, 22.0];
                    if !p.sees(r) { continue }
                    let c = &CREDITS[*k];
                    p.pic(Pic::Art(c.0, 22, 22, 1), Tf::at(r[0], r[1]), 1.0);
                    let title: String = spelled(c.1.trim_end_matches(".jpg")).chars().take(60).collect();
                    p.text_within(plain(title, 5.6, if p.hot(r) { 0x8e1b17ff } else { INK }).left().top().width(cw - 34.0).line_height(1.25), r[0] + 26.0, r[1] + 3.0, [r[0] + 26.0, r[1], cw - 32.0, 22.0]);
                    p.hit(r, c.1, Act::Link(*k));
                }
                y += (group.len() as f32 / cols).ceil() * 25.0 + 6.0;
            }
            y
        });
    }

    pub(super) fn desk_map_head(&self, p: &mut Page<Act>) {
        let x = self.left() + 22.0;
        let done = CHAPTERS.iter().filter(|c| self.data.has_cleared(c.id)).count();
        p.boxed(Skin::Slip, [x, 18.0, 51.0, 17.0]);
        p.button([x, 18.0, 51.0, 17.0], "‹ 돌아가기", Style::Tab, Act::Back);
        let title = label("스토리", 16.0, 0x2a1606ff).left().stroke(0xf3e6c4cc, 3.0).spacing(1.8);
        let w = title.wide();
        p.text(title, x + 61.0, 26.5);
        p.text(label(format!("뜻밖의 여정에서 반지의 귀환까지 · {done}/{}장", CHAPTERS.len()), SMALL, 0x3b2a12ff).left().stroke(0xf3e6c4cc, 2.0), x + 70.0 + w, 29.0);
    }

    /// The chosen chapter, at the right of the map.
    pub(super) fn desk_chapter(&self, p: &mut Page<Act>, c: &'static Chapter) {
        let w = 191.0;
        let x = self.left() + DESK - 18.0 - w;
        let goal = plain(c.goal, SMALL, INK).left().top().width(w - 38.0).line_height(1.5);
        let r = [x, 40.0, w, 213.0 + goal.high()];
        let mid = x + w / 2.0;
        p.boxed(Skin::Parchment, r);
        p.hit(r, "장 안내", Act::Nothing);
        p.pic(Pic::Art(c.art, w as u16 - 4, 109, 1), Tf::at(x + 2.0, 42.0), 1.0);
        p.text(label(format!("『{}』 제{}장", c.book.name(), c.number()), SMALL, 0x6b4a1dff).spacing(0.9), mid, 163.0);
        p.text(label(c.title, 15.0, INK).spacing(1.3), mid, 178.0);
        p.text(plain(c.place, 6.2, INK2), mid, 191.0);
        let [me, foe] = c.battle.heroes.map(|h| HeroId::of(h).def().name);
        p.text(label(format!("{me}  대  {foe}"), 8.0, 0x8e1b17ff), mid, 204.0);
        p.rect([x + 12.0, 213.0, w - 24.0, goal.high() + 9.0], [0.0, 0.0, 0.0, 0.06]);
        p.rect([x + 12.0, 213.0, 1.4, goal.high() + 9.0], [0.56, 0.11, 0.09, 1.0]);
        let y = 213.0 + goal.high() + 16.0;
        p.text(goal, x + 19.0, 217.5);
        p.button([mid - 58.0, y, 38.0, 18.0], "닫기", Style::Tab, Act::Close);
        p.button([mid - 14.0, y, 72.0, 18.0], "여정 시작", Style::Gold, Act::Begin);
    }
}
