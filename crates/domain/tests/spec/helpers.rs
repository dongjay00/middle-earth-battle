//! 무작위 드로우 없이 원하는 전장을 바로 차린다.

pub use meb_domain::game::*;
pub use meb_domain::state::*;
pub use meb_domain::*;
use std::ops::{Deref, DerefMut};

/// 효과 없는 3/5 하수인. 덱을 이것으로 채우면 드로우가 아무 일도 일으키지 않는다.
pub const FILLER: &str = "easterling";

pub struct Table(pub GameState);
impl Deref for Table { type Target = GameState; fn deref(&self) -> &GameState { &self.0 } }
impl DerefMut for Table { fn deref_mut(&mut self) -> &mut GameState { &mut self.0 } }

pub fn cards(ids: &[&str]) -> Vec<CardId> { ids.iter().map(|c| CardId::of(c)).collect() }
pub fn fillers(n: usize) -> Vec<CardId> { vec![CardId::of(FILLER); n] }
pub fn def(id: &str) -> &'static CardDef { CardId::of(id).def() }
pub fn has(id: &str, k: Keyword) -> bool { def(id).keywords.has(k) }
pub fn duel(a: &str, b: &str, seed: u32) -> Setup { Setup::new([HeroId::of(a), HeroId::of(b)], [fillers(30), fillers(30)], seed) }
pub const fn hero(p: PlayerId) -> Ref { Ref::Hero(p) }
pub const fn on(u: Uid) -> Ref { Ref::Unit(u) }

/// 0번 차례, 양쪽 영웅 체력 30, 빈 손과 빈 전장, 희망 10/10, 타락 없음.
pub fn arena() -> Table { arena_of("aragorn") }
pub fn arena_of(my_hero: &str) -> Table {
    let foe = if my_hero == "aragorn" { "witchking" } else { "aragorn" };
    let (mut s, _) = create(&duel(my_hero, foe, 12345));
    for p in &mut s.players {
        p.deck.truncate(20);
        p.hand.clear();
        (p.hope, p.max_hope, p.cards_played_this_turn) = (10, 10, 0);
        (p.hero.hp, p.hero.max_hp) = (30, 30);
    }
    Table(s)
}
pub fn story(id: &'static str) -> Table {
    let mut t = arena();
    t.story = Some(id);
    t
}

impl Table {
    pub fn me(&mut self) -> &mut Player { &mut self.0.players[0] }
    pub fn foe(&mut self) -> &mut Player { &mut self.0.players[1] }
    pub fn card(&mut self, id: &str) -> HandCard {
        self.next_uid += 1;
        HandCard { uid: self.next_uid - 1, card: CardId::of(id), cost_mod: 0 }
    }
    pub fn deck(&mut self, p: PlayerId, ids: &[&str]) {
        let d = ids.iter().map(|id| self.card(id)).collect();
        self.players[p].deck = d;
    }
    pub fn give(&mut self, p: PlayerId, id: &str) -> Uid {
        let c = self.card(id);
        self.players[p].hand.push(c);
        c.uid
    }
    /// 깨어 있는 하수인을 놓는다.
    pub fn put(&mut self, p: PlayerId, id: &str) -> Uid {
        let u = Unit { sleeping: false, ..rules::make_unit(&mut self.0, p, CardId::of(id)) };
        self.players[p].board.push(u);
        u.uid
    }
    pub fn put_hp(&mut self, p: PlayerId, id: &str, hp: i32) -> Uid {
        let uid = self.put(p, id);
        let u = self.unit_mut(uid).unwrap();
        (u.hp, u.max_hp) = (hp, u.max_hp.max(hp));
        uid
    }
    pub fn act(&mut self, a: Action) -> bool { apply_in_place(&mut self.0, a) }
    pub fn try_play(&mut self, id: &str, target: Option<Ref>, at: Option<usize>) -> bool {
        let uid = self.give(self.0.active, id);
        self.act(Action::Play { uid, target, at })
    }
    pub fn play(&mut self, id: &str) { assert!(self.try_play(id, None, None), "{id} 을(를) 낼 수 없음") }
    pub fn play_on(&mut self, id: &str, target: Ref) { assert!(self.try_play(id, Some(target), None), "{id} 을(를) 낼 수 없음") }
    pub fn play_at(&mut self, id: &str, at: usize) -> Uid {
        assert!(self.try_play(id, None, Some(at)));
        self.next_uid - 1
    }
    pub fn attack(&mut self, attacker: Uid, target: Ref) -> bool { self.act(Action::Attack { attacker, target }) }
    pub fn power(&mut self) -> bool { self.act(Action::Power { target: None }) }
    pub fn power_on(&mut self, target: Ref) -> bool { self.act(Action::Power { target: Some(target) }) }
    pub fn end(&mut self) -> bool { self.act(Action::End) }
    /// 내 차례와 상대 차례를 넘긴다.
    pub fn rounds(&mut self, n: usize) { for _ in 0..n * 2 { if !self.over() { self.end(); } } }

    pub fn get(&self, u: Uid) -> Unit { *self.unit(u).expect("전장에 없는 하수인") }
    pub fn dead(&self, u: Uid) -> bool { self.unit(u).is_none() }
    pub fn stats(&self, u: Uid) -> (i32, i32) { (self.get(u).atk, self.get(u).hp) }
    pub fn first(&self, p: PlayerId) -> Unit { self.players[p].board[0] }
    pub fn board(&self, p: PlayerId) -> Vec<&'static str> { self.players[p].board.iter().map(|u| u.def().id).collect() }
    pub fn hand(&self, p: PlayerId) -> Vec<&'static str> { self.players[p].hand.iter().map(|c| c.card.def().id).collect() }
    pub fn ready(&self, u: Uid) -> bool { can_attack(self, &self.get(u)) }
    pub fn targets(&self, u: Uid) -> Vec<Ref> { attack_targets(self, &self.get(u)) }
}
