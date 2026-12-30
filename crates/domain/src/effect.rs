//! The vocabulary card texts are written in: "draw 2", "all my units", "a random enemy".
//! `me` is always the owner of the effect.

use crate::card::{CardId, Keyword, Tribe};
use crate::event::{AoeStyle, Event, ShotStyle};
use crate::rules::Resolver;
use crate::state::{GameState, Player, PlayerId, Ref, Uid, Unit, other};

pub type Effect = fn(&mut Ctx<'_, '_>);

pub struct Ctx<'r, 's> {
    pub r: &'r mut Resolver<'s>,
    pub me: PlayerId,
    /// The unit the effect belongs to; none for spells, locations and hero powers.
    pub this: Option<Uid>,
    /// What the player chose.
    pub target: Option<Ref>,
    /// For 유언: the slot the unit occupied when it died.
    pub slot: Option<usize>,
}

impl Ctx<'_, '_> {
    // ─── who ───
    pub fn state(&self) -> &GameState { self.r.s }
    pub fn foe(&self) -> PlayerId { other(self.me) }
    pub fn my(&mut self) -> &mut Player { &mut self.r.s.players[self.me] }
    pub fn unit(&self, uid: Uid) -> Option<&Unit> { self.r.s.unit(uid) }
    pub fn tribe(&self, uid: Uid) -> Option<Tribe> { self.unit(uid).and_then(Unit::tribe) }
    pub fn target_unit(&self) -> Option<Uid> {
        match self.target { Some(Ref::Unit(uid)) if self.unit(uid).is_some() => Some(uid), _ => None }
    }
    pub fn allies(&self) -> Vec<Uid> { self.r.s.living(self.me).map(|u| u.uid).collect() }
    pub fn foes(&self) -> Vec<Uid> { self.r.s.living(self.foe()).map(|u| u.uid).collect() }
    pub fn everyone(&self) -> Vec<Uid> { [self.allies(), self.foes()].concat() }
    pub fn other_allies(&self, cond: impl Fn(&Unit) -> bool) -> Vec<Uid> {
        self.r.s.living(self.me).filter(|u| Some(u.uid) != self.this && cond(u)).map(|u| u.uid).collect()
    }
    pub fn hobbits(&self) -> Vec<Uid> {
        self.r.s.living(self.me).filter(|u| u.tribe() == Some(Tribe::Hobbit)).map(|u| u.uid).collect()
    }
    pub fn random_enemy(&mut self) -> Option<Ref> {
        let pool: Vec<Ref> = std::iter::once(Ref::Hero(self.foe())).chain(self.foes().into_iter().map(Ref::Unit)).collect();
        self.pick(&pool)
    }
    pub fn pick<T: Copy>(&mut self, from: &[T]) -> Option<T> { self.r.s.rng.pick(from) }
    /// Up to `n` different ones, at random.
    pub fn sample(&mut self, mut from: Vec<Uid>, n: usize) -> Vec<Uid> {
        let mut out = Vec::with_capacity(n);
        while out.len() < n && !from.is_empty() {
            let i = self.r.s.rng.below(from.len());
            out.push(from.remove(i));
        }
        out
    }

    // ─── where (대열) ───
    fn neighbours(&self, uid: Uid) -> Vec<Uid> {
        let Some(u) = self.unit(uid) else { return Vec::new() };
        let board = &self.r.s.players[u.owner].board;
        let i = board.iter().position(|x| x.uid == uid).unwrap_or(0);
        [i.checked_sub(1), Some(i + 1)].into_iter().flatten().filter_map(|i| board.get(i)).map(|u| u.uid).collect()
    }
    /// The units directly left and right of this one.
    pub fn sides(&self) -> Vec<Uid> { self.this.map(|u| self.neighbours(u)).unwrap_or_default() }
    pub fn sides_of(&self, uid: Uid) -> Vec<Uid> { self.neighbours(uid) }
    /// Placed between two allies.
    pub fn between(&self) -> bool { self.sides().len() == 2 }
    /// The units that closed the gap a dead unit left.
    pub fn former_sides(&self) -> Vec<Uid> {
        let Some(slot) = self.slot else { return Vec::new() };
        let board = &self.r.s.players[self.me].board;
        [slot.checked_sub(1), Some(slot)].into_iter().flatten().filter_map(|i| board.get(i)).map(|u| u.uid).collect()
    }

    // ─── what ───
    pub fn draw(&mut self, n: usize) { self.r.draw(self.me, n) }
    pub fn excavate(&mut self) { self.r.excavate(self.me) }
    pub fn hand(&mut self, card: &str) { self.r.add_to_hand(self.me, CardId::of(card)) }
    pub fn armor(&mut self, n: i32) { self.r.gain_armor(self.me, n) }
    pub fn heal(&mut self, target: Ref, n: i32) { self.r.heal(target, n) }
    pub fn heal_hero(&mut self, n: i32) { self.r.heal(Ref::Hero(self.me), n) }
    pub fn heal_units(&mut self, units: Vec<Uid>, n: i32) { units.into_iter().for_each(|u| self.r.heal(Ref::Unit(u), n)) }
    pub fn summon(&mut self, card: &str) { self.r.summon(self.me, CardId::of(card), None); }
    pub fn summon_n(&mut self, card: &str, n: usize) { (0..n).for_each(|_| self.summon(card)) }
    /// One on each side of this unit.
    pub fn summon_beside(&mut self, card: &str) {
        let (board, card) = (&self.r.s.players[self.me].board, CardId::of(card));
        let Some(i) = board.iter().position(|u| Some(u.uid) == self.this) else { return };
        self.r.summon(self.me, card, Some(i));
        self.r.summon(self.me, card, Some(i + 2));
    }
    /// Lets a unit act this turn.
    pub fn wake(&mut self, uid: Uid) { if let Some(u) = self.r.s.unit_mut(uid) { u.sleeping = false } }
    pub fn bounce(&mut self, uid: Uid) { self.r.bounce(uid) }
    pub fn steal(&mut self, uid: Uid) { self.r.steal(uid, self.me) }
    /// The enemy discards a random card.
    pub fn discard(&mut self) { self.r.discard_random(self.foe()) }
    /// Destroys the enemy's 지형.
    pub fn raze(&mut self) { self.r.end_location(self.foe()) }
    pub fn copy_from_enemy_deck(&mut self) {
        let foe = self.foe();
        let cards: Vec<CardId> = self.r.s.players[foe].deck.iter().map(|c| c.card).collect();
        if let Some(card) = self.pick(&cards) { self.r.add_to_hand(self.me, card) }
    }
    /// 타락 to the enemy hero.
    pub fn corrupt(&mut self, n: i32) { self.r.corrupt(self.foe(), n) }
    /// 타락 to my own hero.
    pub fn corrupt_me(&mut self, n: i32) { self.r.corrupt(self.me, n) }
    pub fn cleanse(&mut self, n: i32) { self.r.cleanse(self.me, n) }
    pub fn cleanse_all(&mut self) {
        self.my().corruption = 0;
        self.r.emit(Event::Corruption { player: self.me, amount: 0, total: 0 });
    }
    pub fn buff(&mut self, uid: Uid, atk: i32, hp: i32) { self.r.buff(uid, atk, hp) }
    pub fn buff_all(&mut self, units: Vec<Uid>, atk: i32, hp: i32) { units.into_iter().for_each(|u| self.r.buff(u, atk, hp)) }
    pub fn buff_this(&mut self, atk: i32, hp: i32) { if let Some(u) = self.this { self.r.buff(u, atk, hp) } }
    pub fn buff_target(&mut self, atk: i32, hp: i32) { if let Some(u) = self.target_unit() { self.r.buff(u, atk, hp) } }
    pub fn give(&mut self, uid: Uid, k: Keyword) { self.r.give(uid, k) }
    pub fn give_all(&mut self, units: Vec<Uid>, k: Keyword) { units.into_iter().for_each(|u| self.r.give(u, k)) }
    pub fn give_this(&mut self, k: Keyword) { if let Some(u) = self.this { self.r.give(u, k) } }
    pub fn give_target(&mut self, k: Keyword) { if let Some(u) = self.target_unit() { self.r.give(u, k) } }
    pub fn stun(&mut self, uid: Uid) { self.r.stun(uid) }
    pub fn stun_target(&mut self) { if let Some(u) = self.target_unit() { self.r.stun(u) } }
    pub fn stun_all(&mut self, units: Vec<Uid>) { units.into_iter().for_each(|u| self.r.stun(u)) }

    fn origin(&self) -> Ref { self.this.map_or(Ref::Hero(self.me), Ref::Unit) }
    /// Damage carried by something flying from this unit (or my hero).
    pub fn shoot(&mut self, to: Option<Ref>, n: i32, style: ShotStyle) {
        let Some(to) = to else { return };
        self.r.emit(Event::Projectile { from: self.origin(), to, style });
        self.r.damage(to, n, self.this.map(Ref::Unit));
    }
    pub fn shoot_target(&mut self, n: i32, style: ShotStyle) { self.shoot(self.target, n, style) }
    /// Damage with no source, for effects that cover an area.
    pub fn hit(&mut self, to: Ref, n: i32) { self.r.damage(to, n, None) }
    pub fn hit_all(&mut self, units: Vec<Uid>, n: i32) { units.into_iter().for_each(|u| self.r.damage(Ref::Unit(u), n, None)) }
    pub fn hit_from_this(&mut self, uid: Uid, n: i32) { self.r.damage(Ref::Unit(uid), n, self.this.map(Ref::Unit)) }
    pub fn hit_enemies(&mut self, n: i32) {
        let foes = self.foes();
        self.hit(Ref::Hero(self.foe()), n);
        self.hit_all(foes, n);
    }
    /// 처치.
    pub fn destroy(&mut self, uid: Uid) { self.r.destroy(uid) }
    pub fn slay(&mut self, uid: Uid, style: ShotStyle) {
        self.r.emit(Event::Projectile { from: self.origin(), to: Ref::Unit(uid), style });
        self.r.destroy(uid);
    }
    pub fn aoe(&mut self, style: AoeStyle) { self.r.emit(Event::Aoe { player: self.me, style }) }
}
