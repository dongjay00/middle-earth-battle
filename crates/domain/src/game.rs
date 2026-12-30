//! A game from its setup to its end: the turn order, what is legal, and applying actions.

use crate::card::{CardId, CardKind, HeroId, Keyword, TargetKind, TargetSpec};
use crate::event::{Event, Stamped};
use crate::rng::Rng;
use crate::rules::Resolver;
use crate::state::{GameState, HandCard, Hero, Location, Player, PlayerId, Ref, Uid, Unit, Winner, other};
use crate::{MAX_BOARD, MAX_HAND, MAX_HOPE, story};

/// Given to whoever goes second.
pub const COIN: &str = "hope_spark";

#[derive(Clone, Debug)]
pub struct Setup {
    pub heroes: [HeroId; 2],
    pub decks: [Vec<CardId>; 2],
    pub seed: u32,
    pub first: PlayerId,
    pub story: Option<&'static str>,
    pub start_board: [Vec<CardId>; 2],
    pub start_location: [Option<CardId>; 2],
    /// Overrides the heroes' own health.
    pub hero_hp: [Option<i32>; 2],
    /// Cards that are certain to be in the opening hand.
    pub opening_hand: [Vec<CardId>; 2],
    /// Keep the decks in the given order, top card first.
    pub keep_order: bool,
}

impl Setup {
    pub fn new(heroes: [HeroId; 2], decks: [Vec<CardId>; 2], seed: u32) -> Self {
        Self {
            heroes, decks, seed, first: 0, story: None, start_board: Default::default(), start_location: [None; 2],
            hero_hp: [None; 2], opening_hand: Default::default(), keep_order: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// `at` is the board index a unit is inserted at; the right end when absent.
    Play { uid: Uid, target: Option<Ref>, at: Option<usize> },
    Attack { attacker: Uid, target: Ref },
    Power { target: Option<Ref> },
    End,
}

/// Creates a game up to the first player's first decision, with the events of the opening.
pub fn create(setup: &Setup) -> (GameState, Vec<Stamped>) {
    let mut next_uid = 1;
    let mut player = |p: PlayerId| {
        let hp = setup.hero_hp[p].unwrap_or(setup.heroes[p].def().hp);
        let deck = setup.decks[p].iter().map(|card| {
            next_uid += 1;
            HandCard { uid: next_uid - 1, card: *card, cost_mod: 0 }
        });
        Player {
            hero: Hero { id: setup.heroes[p], hp, max_hp: hp, armor: 0, power_used: false },
            deck: deck.collect(), hand: Vec::new(), board: Vec::new(), hope: 0, max_hope: 0, corruption: 0,
            location: None, fatigue: 0, cards_played_this_turn: 0,
        }
    };
    let players = [player(0), player(1)];
    let mut s = GameState {
        players, active: setup.first, turn: 0, rng: Rng(setup.seed), next_uid, winner: None, story: setup.story, turns_taken: [0, 0],
    };
    if !setup.keep_order {
        for p in &mut s.players { s.rng.shuffle(&mut p.deck) }
    }
    for (p, wanted) in s.players.iter_mut().zip(&setup.opening_hand) {
        for card in wanted {
            if let Some(i) = p.deck.iter().position(|c| c.card == *card) { p.deck[..=i].rotate_right(1) }
        }
    }
    let mut r = Resolver::silent(&mut s);
    for (p, cards) in setup.start_board.iter().enumerate() {
        for card in cards {
            if let Some(u) = r.summon(p, *card, None).and_then(|uid| r.s.unit_mut(uid)) { u.sleeping = false }
        }
    }
    for (p, card) in setup.start_location.iter().enumerate() {
        if let Some(card) = *card {
            let uid = s.new_uid();
            s.players[p].location = Some(Location { uid, card, turns_left: turns(card) });
        }
    }

    let (first, second) = (setup.first, other(setup.first));
    let mut r = Resolver::recording(&mut s);
    r.emit(Event::Start { first });
    r.draw(first, 3);
    r.draw(second, 4);
    r.add_to_hand(second, CardId::of(COIN));
    start_turn(&mut r);
    let log = r.into_log();
    (s, log)
}

fn turns(card: CardId) -> i32 { if let CardKind::Location { turns } = card.def().kind { turns } else { 3 } }

// ─── turn order ─────────────────────────────────────────────

fn start_turn(r: &mut Resolver) {
    let me = r.s.active;
    r.s.turn += 1;
    r.s.turns_taken[me] += 1;
    let pl = &mut r.s.players[me];
    pl.max_hope = (pl.max_hope + 1).min(MAX_HOPE);
    pl.hope = pl.max_hope;
    pl.hero.power_used = false;
    pl.cards_played_this_turn = 0;
    for u in &mut pl.board { u.sleeping = false; u.attacks_made = 0 }
    r.emit(Event::Turn { player: me });

    if let Some(rules) = r.s.story.and_then(story::rules) {
        if let Some(sv) = rules.survive && me == 0 && r.s.turns_taken[0] > sv.turns {
            let winner = Winner::Player(0);
            r.s.winner = Some(winner);
            r.emit(Event::Banner { text: sv.win_text.into(), sub: "" });
            r.emit(Event::GameOver { winner, survived: true });
            return;
        }
        let mut banners = Vec::new();
        (rules.on_turn_start)(r, &mut banners);
        for (text, sub) in banners { r.emit(Event::Banner { text, sub }) }
        r.settle_deaths();
        if r.s.over() { return }
    }

    if let Some(card) = r.s.players[me].location.map(|l| l.card) && let Some(effect) = card.def().on_turn_start {
        r.emit(Event::Location { player: me, card });
        r.run(effect, me, None, None, None);
        r.settle_deaths();
    }
    for uid in uids(r.s, me) {
        if let Some(effect) = living(r.s, uid).and_then(|u| u.def().on_turn_start) {
            r.emit(Event::Trigger { uid });
            r.run(effect, me, Some(uid), None, None);
        }
    }
    r.settle_deaths();
    if r.s.over() { return }
    r.draw(me, 1);
    r.settle_deaths();
}

fn end_turn(r: &mut Resolver) {
    let me = r.s.active;
    for uid in uids(r.s, me) {
        if let Some(effect) = living(r.s, uid).and_then(|u| u.def().on_turn_end) {
            r.emit(Event::Trigger { uid });
            r.run(effect, me, Some(uid), None, None);
            r.settle_deaths();
            if r.s.over() { return }
        }
    }
    if let Some(card) = r.s.players[me].location.map(|l| l.card) {
        if let Some(effect) = card.def().on_turn_end {
            r.emit(Event::Location { player: me, card });
            r.run(effect, me, None, None, None);
            r.settle_deaths();
            if r.s.over() { return }
        }
        if let Some(l) = &mut r.s.players[me].location {
            l.turns_left -= 1;
            if l.turns_left <= 0 { r.end_location(me) }
        }
    }
    for u in &mut r.s.players[me].board { u.stunned = false }
    r.s.active = other(me);
    start_turn(r);
}

fn uids(s: &GameState, p: PlayerId) -> Vec<Uid> { s.players[p].board.iter().map(|u| u.uid).collect() }
fn living(s: &GameState, uid: Uid) -> Option<&Unit> { s.unit(uid).filter(|u| u.hp > 0) }

// ─── what is legal ──────────────────────────────────────────

pub fn valid_targets(s: &GameState, me: PlayerId, spec: &TargetSpec) -> Vec<Ref> {
    let foe = other(me);
    let units = |p: PlayerId| {
        s.living(p)
            .filter(move |u| p == me || !u.has(Keyword::Stealth))
            .filter(|u| spec.filter.is_none_or(|(ok, _)| ok(u)))
            .map(|u| Ref::Unit(u.uid))
    };
    let mut out = Vec::new();
    use TargetKind::*;
    if matches!(spec.kind, Any | Friendly) { out.push(Ref::Hero(me)) }
    if matches!(spec.kind, Any | Enemy | EnemyHero) { out.push(Ref::Hero(foe)) }
    if matches!(spec.kind, Any | Friendly | AnyUnit | FriendlyUnit) { out.extend(units(me)) }
    if matches!(spec.kind, Any | Enemy | AnyUnit | EnemyUnit) { out.extend(units(foe)) }
    out
}

fn hand_card(s: &GameState, p: PlayerId, uid: Uid) -> Option<&HandCard> { s.players[p].hand.iter().find(|c| c.uid == uid) }

pub fn can_play(s: &GameState, p: PlayerId, uid: Uid) -> bool {
    if s.over() || s.active != p { return false }
    let Some(c) = hand_card(s, p, uid) else { return false };
    let (pl, def) = (&s.players[p], c.card.def());
    if c.cost() > pl.hope || (def.is_unit() && pl.board.len() >= MAX_BOARD) { return false }
    // a spell with nothing to aim at would be wasted; a unit can still come without its 등장
    !(def.is_spell() && def.target.is_some_and(|t| !t.optional && valid_targets(s, p, &t).is_empty()))
}

/// Does the player have to choose a target for this card right now?
pub fn needs_target(s: &GameState, p: PlayerId, card: CardId) -> bool {
    card.def().target.is_some_and(|t| !valid_targets(s, p, &t).is_empty())
}

pub fn can_attack(s: &GameState, u: &Unit) -> bool {
    !s.over() && s.active == u.owner && u.atk > 0 && !u.stunned && u.attacks_made == 0
        && (!u.sleeping || u.has(Keyword::Charge) || u.has(Keyword::Rush))
        && !attack_targets(s, u).is_empty()
}

pub fn attack_targets(s: &GameState, u: &Unit) -> Vec<Ref> {
    let foe = other(u.owner);
    let visible = || s.living(foe).filter(|x| !x.has(Keyword::Stealth));
    let guarded = visible().any(|x| x.has(Keyword::Guard));
    let mut out: Vec<Ref> = visible().filter(|x| !guarded || x.has(Keyword::Guard)).map(|x| Ref::Unit(x.uid)).collect();
    let units_only = u.sleeping && u.has(Keyword::Rush) && !u.has(Keyword::Charge);
    if !guarded && !units_only { out.push(Ref::Hero(foe)) }
    out
}

pub fn can_use_power(s: &GameState, p: PlayerId) -> bool {
    let (hero, hope) = (&s.players[p].hero, s.players[p].hope);
    let power = &hero.def().power;
    !s.over() && s.active == p && !hero.power_used && hope >= power.cost
        && power.target.is_none_or(|t| t.optional || !valid_targets(s, p, &t).is_empty())
}

pub fn is_legal(s: &GameState, a: Action) -> bool {
    let me = s.active;
    let aimed = |spec: &TargetSpec, t: Ref| valid_targets(s, me, spec).contains(&t);
    match a {
        Action::End => !s.over(),
        Action::Play { uid, target, .. } => {
            let Some(c) = hand_card(s, me, uid).filter(|_| can_play(s, me, uid)) else { return false };
            match (&c.card.def().target, target) {
                (Some(spec), Some(t)) => aimed(spec, t),
                (Some(spec), None) => !c.card.def().is_spell() || spec.optional,
                (None, _) => true,
            }
        }
        Action::Attack { attacker, target } => s.unit(attacker)
            .is_some_and(|u| u.owner == me && can_attack(s, u) && attack_targets(s, u).contains(&target)),
        Action::Power { target } => can_use_power(s, me)
            && match (&s.players[me].hero.def().power.target, target) {
                (Some(spec), Some(t)) => aimed(spec, t),
                (Some(spec), None) => spec.optional,
                (None, _) => true,
            },
    }
}

/// Everything the active player can do now, ending the turn last.
pub fn legal_actions(s: &GameState) -> Vec<Action> {
    let mut out = Vec::new();
    if s.over() { return out }
    let me = s.active;
    let pl = &s.players[me];
    for c in pl.hand.iter().filter(|c| can_play(s, me, c.uid)) {
        let def = c.card.def();
        let mut targets: Vec<Option<Ref>> = def.target.iter().flat_map(|t| valid_targets(s, me, t)).map(Some).collect();
        if targets.is_empty() { targets.push(None) }
        // 대열: each gap on the board is a different play
        let spots: Vec<Option<usize>> =
            if def.positional && !pl.board.is_empty() { (0..=pl.board.len()).map(Some).collect() } else { vec![None] };
        for at in spots {
            out.extend(targets.iter().map(|target| Action::Play { uid: c.uid, target: *target, at }));
        }
    }
    for u in pl.board.iter().filter(|u| can_attack(s, u)) {
        out.extend(attack_targets(s, u).into_iter().map(|target| Action::Attack { attacker: u.uid, target }));
    }
    if can_use_power(s, me) {
        match &pl.hero.def().power.target {
            Some(spec) => out.extend(valid_targets(s, me, spec).into_iter().map(|t| Action::Power { target: Some(t) })),
            None => out.push(Action::Power { target: None }),
        }
    }
    out.push(Action::End);
    out
}

// ─── applying actions ───────────────────────────────────────

fn play_card(r: &mut Resolver, uid: Uid, target: Option<Ref>, at: Option<usize>) {
    let me = r.s.active;
    let Some(i) = r.s.players[me].hand.iter().position(|c| c.uid == uid) else { return };
    let pl = &mut r.s.players[me];
    let c = pl.hand.remove(i);
    pl.hope -= c.cost();
    pl.cards_played_this_turn += 1;
    let def = c.card.def();
    let target = target.filter(|_| def.target.is_some());
    r.emit(Event::Play { player: me, uid, card: c.card, target });

    match def.kind {
        CardKind::Unit { .. } => {
            let unit = r.summon(me, c.card, at);
            if unit.is_some() && let Some(effect) = def.on_play { r.run(effect, me, unit, target, None) }
        }
        CardKind::Spell => {
            if let Some(effect) = def.on_play { r.run(effect, me, None, target, None) }
            if def.returns_to_hand && r.s.players[me].hand.len() < MAX_HAND { r.add_to_hand(me, c.card) }
        }
        CardKind::Location { turns } => {
            r.end_location(me);
            r.s.players[me].location = Some(Location { uid, card: c.card, turns_left: turns });
            r.emit(Event::Location { player: me, card: c.card });
            if let Some(effect) = def.on_play { r.run(effect, me, None, target, None) }
        }
    }
    r.settle_deaths();
}

fn attack(r: &mut Resolver, attacker: Uid, target: Ref) {
    let Some(a) = r.s.unit_mut(attacker) else { return };
    a.attacks_made += 1;
    a.keywords.remove(Keyword::Stealth);
    let (atk, src) = (a.atk, Ref::Unit(attacker));
    r.emit(Event::Attack { src, dst: target });
    let answer = if let Ref::Unit(d) = target { r.s.unit(d).map(|u| u.atk) } else { None };
    r.damage(target, atk, Some(src));
    if let Some(answer) = answer { r.damage(src, answer, Some(target)) }
    r.settle_deaths();
}

fn use_power(r: &mut Resolver, target: Option<Ref>) {
    let me = r.s.active;
    let pl = &mut r.s.players[me];
    let power = &pl.hero.def().power;
    pl.hope -= power.cost;
    pl.hero.power_used = true;
    r.emit(Event::Power { player: me, target });
    r.run(power.effect, me, None, target, None);
    r.settle_deaths();
}

fn resolve(r: &mut Resolver, a: Action) -> bool {
    if !is_legal(r.s, a) { return false }
    match a {
        Action::Play { uid, target, at } => play_card(r, uid, target, at),
        Action::Attack { attacker, target } => attack(r, attacker, target),
        Action::Power { target } => use_power(r, target),
        Action::End => end_turn(r),
    }
    r.check_winner();
    true
}

/// Applies an action without recording it. An illegal action changes nothing and gives `false`.
pub fn apply_in_place(s: &mut GameState, a: Action) -> bool { resolve(&mut Resolver::silent(s), a) }

/// Applies an action and tells what happened, or `None` if it is not legal.
pub fn apply(s: &mut GameState, a: Action) -> Option<Vec<Stamped>> {
    let mut r = Resolver::recording(s);
    resolve(&mut r, a).then(|| r.into_log())
}
