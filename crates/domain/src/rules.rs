//! The basic operations every card effect is made of, and the order deaths are settled in.

use crate::card::{CardId, Keyword};
use crate::effect::{Ctx, Effect};
use crate::event::{Event, Stamped};
use crate::state::{GameState, HandCard, PlayerId, Ref, Uid, Unit, Winner, other};
use crate::{CORRUPTION_DAMAGE, CORRUPTION_MAX, MAX_BOARD, MAX_HAND};

/// Changes a state, recording what happens when somebody is watching.
pub struct Resolver<'a> {
    pub s: &'a mut GameState,
    log: Option<Vec<Stamped>>,
}

impl<'a> Resolver<'a> {
    pub fn silent(s: &'a mut GameState) -> Self { Self { s, log: None } }
    pub fn recording(s: &'a mut GameState) -> Self { Self { s, log: Some(Vec::new()) } }
    pub fn into_log(self) -> Vec<Stamped> { self.log.unwrap_or_default() }

    pub fn emit(&mut self, event: Event) {
        if let Some(log) = &mut self.log {
            log.push(Stamped { event, after: self.s.clone() });
        }
    }

    pub(crate) fn run(&mut self, effect: Effect, me: PlayerId, this: Option<Uid>, target: Option<Ref>, slot: Option<usize>) {
        effect(&mut Ctx { r: self, me, this, target, slot });
    }

    pub fn damage(&mut self, target: Ref, amount: i32, source: Option<Ref>) {
        if amount <= 0 || self.s.over() { return }
        let uid = match target {
            Ref::Hero(p) => {
                let h = &mut self.s.players[p].hero;
                let absorbed = h.armor.min(amount);
                h.armor -= absorbed;
                h.hp -= amount - absorbed;
                self.emit(Event::Damage { target, amount, source, blocked: false });
                return;
            }
            Ref::Unit(uid) => uid,
        };
        let poison = matches!(source, Some(Ref::Unit(src)) if self.s.unit(src).is_some_and(|u| u.has(Keyword::Poison)));
        let Some(u) = self.s.unit_mut(uid).filter(|u| u.hp > 0) else { return };
        if u.has(Keyword::Ward) {
            u.keywords.remove(Keyword::Ward);
            self.emit(Event::Damage { target, amount: 0, source, blocked: true });
            return;
        }
        u.hp -= amount;
        if poison { u.hp = u.hp.min(0) }
        let (alive, owner, card) = (u.hp > 0, u.owner, u.card);
        self.emit(Event::Damage { target, amount, source, blocked: false });
        if alive && let Some(effect) = card.def().on_damaged {
            self.run(effect, owner, Some(uid), None, None);
        }
    }

    pub fn heal(&mut self, target: Ref, amount: i32) {
        let (hp, max) = match target {
            Ref::Hero(p) => { let h = &mut self.s.players[p].hero; (&mut h.hp, h.max_hp) }
            Ref::Unit(uid) => { let Some(u) = self.s.unit_mut(uid) else { return }; (&mut u.hp, u.max_hp) }
        };
        let n = amount.min(max - *hp);
        if n <= 0 { return }
        *hp += n;
        self.emit(Event::Heal { target, amount: n });
    }

    pub fn buff(&mut self, uid: Uid, atk: i32, hp: i32) {
        let Some(u) = self.s.unit_mut(uid) else { return };
        u.atk = (u.atk + atk).max(0);
        u.hp += hp;
        u.max_hp += hp;
        u.buffed = true;
        self.emit(Event::Buff { uid, atk, hp });
    }

    pub fn give(&mut self, uid: Uid, keyword: Keyword) {
        let Some(u) = self.s.unit_mut(uid).filter(|u| !u.has(keyword)) else { return };
        u.keywords.add(keyword);
        self.emit(Event::Keyword { uid, keyword });
    }

    pub fn stun(&mut self, uid: Uid) {
        let Some(u) = self.s.unit_mut(uid) else { return };
        u.stunned = true;
        self.emit(Event::Stun { uid });
    }

    pub fn gain_armor(&mut self, player: PlayerId, amount: i32) {
        self.s.players[player].hero.armor += amount;
        self.emit(Event::Armor { player, amount });
    }

    /// Puts a new unit on the board (at the right end by default). Nothing happens when the board is full.
    pub fn summon(&mut self, player: PlayerId, card: CardId, at: Option<usize>) -> Option<Uid> {
        if self.s.players[player].board.len() >= MAX_BOARD { return None }
        let unit = make_unit(self.s, player, card);
        let board = &mut self.s.players[player].board;
        board.insert(at.unwrap_or(board.len()).min(board.len()), unit);
        self.emit(Event::Summon { player, uid: unit.uid, card });
        Some(unit.uid)
    }

    pub fn add_to_hand(&mut self, player: PlayerId, card: CardId) {
        if self.s.players[player].hand.len() >= MAX_HAND { return }
        let uid = self.s.new_uid();
        self.s.players[player].hand.push(HandCard { uid, card, cost_mod: 0 });
        self.emit(Event::Draw { player, uid, burned: false });
    }

    pub fn draw(&mut self, player: PlayerId, n: usize) {
        for _ in 0..n {
            if self.s.over() { return }
            let pl = &mut self.s.players[player];
            if pl.deck.is_empty() {
                pl.fatigue += 1;
                let amount = pl.fatigue;
                self.emit(Event::Fatigue { player, amount });
                self.damage(Ref::Hero(player), amount, None);
                continue;
            }
            let c = pl.deck.remove(0);
            let burned = pl.hand.len() >= MAX_HAND;
            if !burned { pl.hand.push(c) }
            self.emit(Event::Draw { player, uid: c.uid, burned });
        }
    }

    /// 발굴: draws the most expensive card of the deck (the top one on ties).
    pub fn excavate(&mut self, player: PlayerId) {
        let deck = &mut self.s.players[player].deck;
        let cost = |c: &HandCard| c.card.def().cost;
        if let Some(max) = deck.iter().map(cost).max() {
            let best = deck.iter().position(|c| cost(c) == max).unwrap_or(0);
            deck[..=best].rotate_right(1);
        }
        self.draw(player, 1);
    }

    /// Marks a unit as dead; it leaves the board when deaths are settled.
    pub fn destroy(&mut self, uid: Uid) {
        if let Some(u) = self.s.unit_mut(uid) {
            u.hp = u.hp.min(0);
            u.keywords.remove(Keyword::Ward);
        }
    }

    pub fn corrupt(&mut self, player: PlayerId, amount: i32) {
        if amount <= 0 { return }
        self.s.players[player].corruption += amount;
        let total = self.s.players[player].corruption;
        self.emit(Event::Corruption { player, amount, total: total.min(CORRUPTION_MAX) });
        if total >= CORRUPTION_MAX {
            self.s.players[player].corruption = 0;
            self.emit(Event::Corrupted { player });
            self.damage(Ref::Hero(player), CORRUPTION_DAMAGE, None);
        }
    }

    /// Lowers corruption, never below 0.
    pub fn cleanse(&mut self, player: PlayerId, amount: i32) {
        let c = &mut self.s.players[player].corruption;
        let removed = amount.min(*c);
        if removed <= 0 { return }
        *c -= removed;
        let total = *c;
        self.emit(Event::Corruption { player, amount: -removed, total });
    }

    fn take(&mut self, uid: Uid) -> Option<(Unit, usize)> {
        self.s.players.iter_mut().find_map(|p| {
            let i = p.board.iter().position(|u| u.uid == uid)?;
            Some((p.board.remove(i), i))
        })
    }

    /// Returns a unit to its owner's hand as a fresh card.
    pub fn bounce(&mut self, uid: Uid) {
        let Some((u, _)) = self.take(uid) else { return };
        self.emit(Event::Bounce { uid, player: u.owner });
        if self.s.players[u.owner].hand.len() < MAX_HAND {
            let uid = self.s.new_uid();
            self.s.players[u.owner].hand.push(HandCard { uid, card: u.card, cost_mod: 0 });
        }
    }

    /// Takes control of a unit; with no room for it, the unit dies instead.
    pub fn steal(&mut self, uid: Uid, to: PlayerId) {
        let Some(from) = self.s.unit(uid).map(|u| u.owner).filter(|o| *o != to) else { return };
        if self.s.players[to].board.len() >= MAX_BOARD { return self.destroy(uid) }
        let Some((u, _)) = self.take(uid) else { return };
        self.s.players[to].board.push(Unit { owner: to, sleeping: true, attacks_made: 0, ..u });
        self.emit(Event::Steal { uid, from });
    }

    pub fn discard_random(&mut self, player: PlayerId) {
        let n = self.s.players[player].hand.len();
        if n == 0 { return }
        let i = self.s.rng.below(n);
        let c = self.s.players[player].hand.remove(i);
        self.emit(Event::Discard { player, card: c.card });
    }

    pub fn end_location(&mut self, player: PlayerId) {
        if let Some(l) = self.s.players[player].location.take() {
            self.emit(Event::LocationEnd { player, card: l.card });
        }
    }

    /// Removes every dead unit, then runs their 유언; repeats while those cause more deaths.
    pub fn settle_deaths(&mut self) {
        for _ in 0..20 {
            let order = [self.s.active, other(self.s.active)];
            let dead: Vec<Uid> = order.iter().flat_map(|p| &self.s.players[*p].board).filter(|u| u.hp <= 0).map(|u| u.uid).collect();
            if dead.is_empty() { break }
            let mut gone = Vec::with_capacity(dead.len());
            for uid in dead {
                let Some((u, slot)) = self.take(uid) else { continue };
                self.emit(Event::Death { uid, card: u.card, player: u.owner });
                gone.push((u, slot));
            }
            for (u, slot) in gone {
                if let Some(effect) = u.def().on_death {
                    self.emit(Event::Trigger { uid: u.uid });
                    self.run(effect, u.owner, Some(u.uid), None, Some(slot));
                }
            }
        }
        self.check_winner();
    }

    pub fn check_winner(&mut self) {
        if self.s.over() { return }
        let fallen = [0, 1].map(|p: PlayerId| self.s.players[p].hero.hp <= 0);
        let winner = match fallen {
            [false, false] => return,
            [true, true] => Winner::Draw,
            [true, false] => Winner::Player(1),
            [false, true] => Winner::Player(0),
        };
        self.s.winner = Some(winner);
        self.emit(Event::GameOver { winner, survived: false });
    }
}

pub fn make_unit(s: &mut GameState, owner: PlayerId, card: CardId) -> Unit {
    let d = card.def();
    let hp = if d.is_unit() { d.health() } else { 1 };
    Unit {
        uid: s.new_uid(), card, owner, atk: d.attack(), hp, max_hp: hp, keywords: d.keywords,
        sleeping: true, attacks_made: 0, stunned: false, buffed: false,
    }
}
