//! 1인 대전: a faction, a hero and a deck for each side, and how hard it should be.
use super::*;
use crate::ui::{INK, INK2};
use crate::words;
use meb_domain::deck::DECKS;

const BANNER: (f32, f32) = (138.0, 238.0);

pub(super) fn level(d: Difficulty) -> &'static str { match d { Difficulty::Easy => "쉬움", Difficulty::Normal => "보통", Difficulty::Hard => "어려움" } }

impl Menus {
    pub(super) fn own_cards(&self) -> Vec<CardId> {
        let own = self.versus.deck.as_ref().and_then(|id| self.data.decks.iter().find(|d| d.id == *id && d.ready()));
        own.map_or_else(|| DECKS[self.versus.mine].cards(), |d| d.cards.clone())
    }

    pub(super) fn versus_act(&mut self, a: Act) {
        match a {
            Act::Mine(i) => { self.versus.mine = i; self.versus.hero = DECKS[i].hero(); self.versus.deck = None }
            Act::MyHero(h) => self.versus.hero = h,
            Act::MyDeck(d) => {
                // a deck of one's own brings the hero it was made for
                if let Some(d) = d.as_ref().and_then(|id| self.data.decks.iter().find(|x| x.id == *id)) { self.versus.hero = d.hero }
                self.versus.deck = d;
            }
            Act::Peek => self.peek = true,
            Act::Foe(f) => (self.versus.foe, self.versus.foe_hero) = (f, None),
            Act::FoeHero(h) => self.versus.foe_hero = h,
            Act::Level(d) => self.versus.level = d,
            Act::First(f) => self.versus.first = f,
            Act::Hp(n) => self.versus.hp = n,
            Act::Fight => {
                self.sound(Sfx::Horn);
                let foe = self.versus.foe.unwrap_or_else(|| self.chance(DECKS.len()));
                let foe_hero = self.versus.foe_hero.unwrap_or_else(|| HeroId::of(DECKS[foe].heroes[self.chance(2)]));
                let first = self.versus.first.unwrap_or_else(|| self.chance(2));
                let mut s = Setup::new([self.versus.hero, foe_hero], [self.own_cards(), DECKS[foe].cards()], 0);
                s.first = first;
                s.hero_hp = [Some(self.versus.hp); 2];
                self.fight = Some(Fight::Quick(Box::new(s), self.versus.level));
            }
            _ => {}
        }
    }

    pub(super) fn versus_page(&self, p: &mut Page<Act>) {
        let v = &self.versus;
        let [x, y, w, h] = p.sheet(&self.l, "1인 대전", "진영과 영웅을 고르고 컴퓨터와 겨루세요", Act::Back);
        let left = (w * 0.56).round();
        p.scroll(1, [x, y, left, BANNER.1 + 20.0], true, self.scrolled(1), |p, from| {
            for (i, d) in DECKS.iter().enumerate() {
                let on = i == v.mine;
                let r = [from + 4.0 + i as f32 * (BANNER.0 + 9.0), y + if on { 2.0 } else { 8.0 }, BANNER.0, BANNER.1];
                if p.sees(r) { p.pic(Pic::Banner(if on { v.hero } else { d.hero() }, i as u8, on), Tf::at(r[0], r[1]), 1.0) }
                p.hit(r, d.name, Act::Mine(i));
            }
            from + DECKS.len() as f32 * (BANNER.0 + 9.0)
        });
        let r = [x, y + h - 52.0, left, 46.0];
        p.boxed(Skin::Paper, r);
        p.text(label(format!("{} · {}", DECKS[v.mine].name, v.hero.def().name), 12.5, INK).left(), r[0] + 10.0, r[1] + 16.0);
        let foe = v.foe.map_or("무작위".into(), |f| format!("{}{}", words::faction(DECKS[f].faction), v.foe_hero.map_or(String::new(), |h| format!(" · {}", h.def().name))));
        p.text(plain(format!("상대 {foe} · {} · 체력 {}", level(v.level), v.hp), 9.8, INK2).left(), r[0] + 10.0, r[1] + 32.0);
        p.button([r[0] + r[2] - 118.0, r[1] + 7.0, 110.0, 31.0], "전투 시작", Style::Gold, Act::Fight);

        let (ox, ow) = (x + left + 14.0, w - left - 14.0);
        p.scroll(2, [ox, y, ow, h - 6.0], false, self.scrolled(2), |p, from| {
            let ow = ow - 8.0;
            let mut y = from + 6.0;
            p.heading("영웅", ox, y, ow);
            y += 12.0;
            for id in DECKS[v.mine].heroes.map(HeroId::of) {
                let (h, on) = (id.def(), id == v.hero);
                let power = plain(format!("{} ({}) · {}", h.power.name, h.power.cost, h.power.text), 9.8, if on { 0xe6d3a8ff } else { INK2 }).left().top().width(ow - 70.0).line_height(1.3);
                let high = (28.0 + power.high()).max(56.0);
                p.boxed(if on { Skin::Raised } else { Skin::Tab }, [ox, y, ow, high]);
                p.pic(Pic::Medal(h.art), Tf::at(ox + 32.0, y + high / 2.0), 1.0);
                p.text(label(h.name, 13.0, if on { GOLD } else { INK }).left(), ox + 62.0, y + 13.0);
                p.text(power, ox + 62.0, y + 22.0);
                p.hit([ox, y, ow, high], h.name, Act::MyHero(id));
                y += high + 6.0;
            }
            y += 8.0;
            p.heading("덱", ox, y, ow);
            y += 12.0;
            let own = self.data.decks.iter().filter(|d| d.faction == DECKS[v.mine].faction && d.ready());
            let choices = std::iter::once(("기본 덱".to_string(), v.deck.is_none(), Act::MyDeck(None))).chain(own.map(|d| (d.name.clone(), v.deck.as_ref() == Some(&d.id), Act::MyDeck(Some(d.id.clone())))));
            y += p.seg(ox, y, ow, 11.5, choices) + 7.0;
            p.button([ox, y, 74.0, 25.0], "덱 보기", Style::Tab, Act::Peek);
            p.button([ox + 81.0, y, 90.0, 25.0], "덱 편집기", Style::Tab, Act::Go(Place::Decks));
            y += 40.0;
            p.heading("상대", ox, y, ow);
            y += 12.0;
            y += p.seg(ox, y, ow, 11.5, std::iter::once(("무작위".to_string(), v.foe.is_none(), Act::Foe(None)))
                .chain(DECKS.iter().enumerate().map(|(i, d)| (words::faction(d.faction).to_string(), v.foe == Some(i), Act::Foe(Some(i))))));
            if let Some(f) = v.foe {
                y += 6.0 + p.seg(ox, y + 6.0, ow, 10.5, std::iter::once(("영웅 무작위".to_string(), v.foe_hero.is_none(), Act::FoeHero(None)))
                    .chain(DECKS[f].heroes.map(HeroId::of).map(|h| (h.def().name.to_string(), v.foe_hero == Some(h), Act::FoeHero(Some(h))))));
            }
            y += 16.0;
            p.heading("난이도", ox, y, ow);
            y += 12.0 + p.seg(ox, y + 12.0, ow, 12.0, [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard].map(|d| (level(d).to_string(), v.level == d, Act::Level(d)))) + 16.0;
            p.heading("선공", ox, y, ow);
            y += 12.0 + p.seg(ox, y + 12.0, ow, 12.0, [(None, "무작위"), (Some(0), "내가 먼저"), (Some(1), "상대가 먼저")].map(|(f, n)| (n.to_string(), v.first == f, Act::First(f)))) + 16.0;
            p.heading("시작 체력", ox, y, ow);
            y + 12.0 + p.seg(ox, y + 12.0, ow, 12.0, [20, 30, 40].map(|n| (n.to_string(), v.hp == n, Act::Hp(n)))) + 12.0
        });

        if self.peek {
            let cards = self.own_cards();
            let name = v.deck.as_ref().and_then(|id| self.data.decks.iter().find(|d| d.id == *id)).map_or(DECKS[v.mine].name, |d| &d.name);
            p.cover(&self.l, 0.85, Act::Close);
            p.text(label(format!("{name} · {}장", cards.len()), 16.0, GOLD).spacing(2.0), self.l.w / 2.0, 74.0);
            p.scroll(3, [0.0, 110.0, self.l.w, 180.0], true, self.scrolled(3), |p, from| {
                let start = from + self.l.inset[0].max(20.0);
                let list = counted(&cards);
                for (i, (c, n)) in list.iter().enumerate() {
                    let r = [start + i as f32 * 114.0, 112.0, 108.0, 156.0];
                    if p.sees(r) { thumb(p, *c, r, 1.0, (*n > 1).then(|| format!("×{n}"))) }
                }
                start + list.len() as f32 * 114.0 + self.l.inset[1].max(20.0)
            });
            p.text(plain("밀어서 넘겨 보기 · 아무 곳이나 누르면 닫힙니다", 10.5, PALE), self.l.w / 2.0, 318.0);
        }
    }
}

/// A card in a list, filling a box, with a note such as ×2.
pub(super) fn thumb(p: &mut Page<Act>, c: CardId, [x, y, w, h]: crate::layout::Rect, o: f32, note: Option<String>) {
    p.card(c, x + w / 2.0, y + h / 2.0, w / 164.0, o);
    if let Some(n) = note {
        let l = label(n, 11.0, GOLD);
        let nw = l.wide() + 12.0;
        p.boxed(Skin::Dark, [x + w - nw, y + h * 0.42, nw, 18.0]);
        p.text(l, x + w - nw / 2.0, y + h * 0.42 + 9.0);
    }
}
