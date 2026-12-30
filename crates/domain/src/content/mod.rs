//! The catalogue: every card and hero, with what it does written next to its text.

pub mod decks;
mod dwarves;
mod elves;
mod gondor;
pub mod heroes;
mod isengard;
mod mordor;
mod neutral;
mod shire;
mod story_foes;
mod tokens;

use crate::card::{CardDef, CardId, HeroId};
use std::collections::HashMap;
use std::sync::OnceLock;

/// What the card files are written with.
mod prelude {
    pub use crate::card::{CardDef, Faction::*, HeroDef, Keyword::*, Rarity::*, TargetKind::*, Tribe::*, location, spell, unit};
    pub use crate::event::{AoeStyle as Aoe, ShotStyle as Shot};
    pub use crate::state::Ref;
}

struct Catalogue { cards: Vec<CardDef>, by_id: HashMap<&'static str, CardId> }

fn catalogue() -> &'static Catalogue {
    static ALL: OnceLock<Catalogue> = OnceLock::new();
    ALL.get_or_init(|| {
        let cards: Vec<CardDef> = [
            gondor::CARDS, elves::CARDS, mordor::CARDS, isengard::CARDS, dwarves::CARDS, shire::CARDS, neutral::CARDS,
            tokens::CARDS, story_foes::CARDS,
        ].concat();
        let by_id = cards.iter().enumerate().map(|(i, c)| (c.id, CardId(i as u16))).collect();
        Catalogue { cards, by_id }
    })
}

pub fn cards() -> &'static [CardDef] { &catalogue().cards }
pub fn find_card(id: &str) -> Option<CardId> { catalogue().by_id.get(id).copied() }
pub fn find_hero(id: &str) -> Option<HeroId> { heroes::HEROES.iter().position(|h| h.id == id).map(|i| HeroId(i as u8)) }
