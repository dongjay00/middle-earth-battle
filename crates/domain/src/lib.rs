//! 가운데땅 전투 — the rules.
//!
//! Everything here is pure and deterministic: the same setup, seed and actions
//! always give the same game, on every platform. There is no I/O, no clock and
//! no hidden randomness; callers pass those in.

pub mod ai;
pub mod card;
pub mod content;
pub mod deck;
pub mod effect;
pub mod event;
pub mod game;
pub mod rng;
pub mod rules;
pub mod state;
pub mod story;
pub mod tutorial;

pub use card::{CardDef, CardId, CardKind, Faction, HeroDef, HeroId, Keyword, Keywords, Rarity, TargetKind, TargetSpec, Tribe};
pub use event::{AoeStyle, Event, ShotStyle, Stamped};
pub use game::{Action, Setup, apply, apply_in_place, create, is_legal, legal_actions};
pub use rng::Rng;
pub use state::{GameState, HandCard, PlayerId, Ref, Uid, Unit, Winner, other};

pub const MAX_BOARD: usize = 7;
pub const MAX_HAND: usize = 10;
pub const MAX_HOPE: i32 = 10;
pub const CORRUPTION_MAX: i32 = 10;
pub const CORRUPTION_DAMAGE: i32 = 8;
