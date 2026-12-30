//! The whole state of a game. Plain data: cloning it is a snapshot.

use crate::card::{CardDef, CardId, HeroDef, HeroId, Keyword, Keywords, Tribe};
use crate::rng::Rng;

/// 0 or 1. In the story and against the AI, the player is 0.
pub type PlayerId = usize;
pub const fn other(p: PlayerId) -> PlayerId { 1 - p }

/// Identifies one physical card for the whole game: in the deck, the hand or on the board.
pub type Uid = u32;

/// Something that can be targeted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ref { Hero(PlayerId), Unit(Uid) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner { Player(PlayerId), Draw }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    pub uid: Uid,
    pub card: CardId,
    pub owner: PlayerId,
    pub atk: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub keywords: Keywords,
    /// Summoned this turn.
    pub sleeping: bool,
    pub attacks_made: u8,
    pub stunned: bool,
    /// Has been strengthened (only shown, never read by the rules).
    pub buffed: bool,
}

impl Unit {
    pub fn has(&self, k: Keyword) -> bool { self.keywords.has(k) }
    pub fn def(&self) -> &'static CardDef { self.card.def() }
    pub fn tribe(&self) -> Option<Tribe> { self.def().tribe }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandCard {
    pub uid: Uid,
    pub card: CardId,
    pub cost_mod: i32,
}

impl HandCard {
    pub fn cost(&self) -> i32 { (self.card.def().cost + self.cost_mod).max(0) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hero {
    pub id: HeroId,
    pub hp: i32,
    pub max_hp: i32,
    pub armor: i32,
    pub power_used: bool,
}

impl Hero {
    pub fn def(&self) -> &'static HeroDef { self.id.def() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    pub uid: Uid,
    pub card: CardId,
    pub turns_left: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub hero: Hero,
    /// Top card first.
    pub deck: Vec<HandCard>,
    pub hand: Vec<HandCard>,
    /// Left to right.
    pub board: Vec<Unit>,
    pub hope: i32,
    pub max_hope: i32,
    pub corruption: i32,
    pub location: Option<Location>,
    pub fatigue: i32,
    pub cards_played_this_turn: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameState {
    pub players: [Player; 2],
    pub active: PlayerId,
    pub turn: u32,
    pub rng: Rng,
    pub next_uid: Uid,
    pub winner: Option<Winner>,
    /// Which story chapter's rules apply.
    pub story: Option<&'static str>,
    /// How many turns each player has started.
    pub turns_taken: [u32; 2],
}

impl GameState {
    pub fn unit(&self, uid: Uid) -> Option<&Unit> { self.players.iter().flat_map(|p| &p.board).find(|u| u.uid == uid) }
    pub fn unit_mut(&mut self, uid: Uid) -> Option<&mut Unit> {
        self.players.iter_mut().flat_map(|p| &mut p.board).find(|u| u.uid == uid)
    }
    /// The living units of a player, left to right.
    pub fn living(&self, p: PlayerId) -> impl Iterator<Item = &Unit> { self.players[p].board.iter().filter(|u| u.hp > 0) }
    pub fn over(&self) -> bool { self.winner.is_some() }
    pub(crate) fn new_uid(&mut self) -> Uid {
        self.next_uid += 1;
        self.next_uid - 1
    }
}
