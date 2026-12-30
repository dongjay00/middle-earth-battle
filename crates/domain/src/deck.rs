//! Deck building: the ready-made decks and the rules for the player's own.

use crate::card::{CardDef, CardId, Faction, HeroId, Rarity};
use std::fmt;

pub use crate::content::decks::DECKS;

pub const DECK_SIZE: usize = 30;

/// A card list written as (card, copies).
pub type CardList = &'static [(&'static str, usize)];
pub fn expand(list: CardList) -> Vec<CardId> {
    list.iter().flat_map(|(id, n)| std::iter::repeat_n(CardId::of(id), *n)).collect()
}

#[derive(Clone, Copy, Debug)]
pub struct DeckDef {
    pub id: &'static str,
    pub name: &'static str,
    pub faction: Faction,
    /// Heroes the player may choose; the first is the default.
    pub heroes: [&'static str; 2],
    pub blurb: &'static str,
    pub style: &'static str,
    pub list: CardList,
}

impl DeckDef {
    pub fn find(id: &str) -> Option<&'static DeckDef> { DECKS.iter().find(|d| d.id == id) }
    pub fn hero(&self) -> HeroId { HeroId::of(self.heroes[0]) }
    pub fn cards(&self) -> Vec<CardId> { expand(self.list) }
}

pub const fn max_copies(c: &CardDef) -> usize { if matches!(c.rarity, Rarity::Legendary) { 1 } else { 2 } }

/// The cards a faction may use: its own and the neutral ones, cheapest first.
pub fn pool_for(faction: Faction) -> Vec<CardId> {
    let mut pool: Vec<CardId> = CardId::all()
        .filter(|c| c.def().collectible() && (c.def().faction == faction || c.def().faction == Faction::Neutral))
        .collect();
    pool.sort_by_key(|c| (c.def().cost, c.def().faction == Faction::Neutral, c.def().name));
    pool
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckProblem {
    Size(usize),
    TooMany(CardId),
    WrongFaction(CardId),
}

impl fmt::Display for DeckProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size(n) => write!(f, "{DECK_SIZE}장이어야 합니다 (현재 {n}장)"),
            Self::TooMany(c) => write!(f, "{}은(는) {}장까지만 넣을 수 있습니다", c.def().name, max_copies(c.def())),
            Self::WrongFaction(c) => write!(f, "{}은(는) 이 진영에 넣을 수 없습니다", c.def().name),
        }
    }
}

/// Everything that keeps this list from being a legal deck.
pub fn problems(faction: Faction, cards: &[CardId]) -> Vec<DeckProblem> {
    let mut out = Vec::new();
    if cards.len() != DECK_SIZE { out.push(DeckProblem::Size(cards.len())) }
    for (i, c) in cards.iter().enumerate() {
        if cards[..i].contains(c) { continue }
        let def = c.def();
        if cards.iter().filter(|x| *x == c).count() > max_copies(def) { out.push(DeckProblem::TooMany(*c)) }
        if !def.collectible() || (def.faction != faction && def.faction != Faction::Neutral) { out.push(DeckProblem::WrongFaction(*c)) }
    }
    out
}
