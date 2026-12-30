//! What happened, in order: the screen plays these back as animation.

use crate::card::{CardId, Keyword};
use crate::state::{GameState, PlayerId, Ref, Uid, Winner};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotStyle { Arrow, Fire, Shadow, Light }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AoeStyle { Fire, Flood, Shadow, Light, Quake }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Start { first: PlayerId },
    Turn { player: PlayerId },
    Draw { player: PlayerId, uid: Uid, burned: bool },
    Fatigue { player: PlayerId, amount: i32 },
    Play { player: PlayerId, uid: Uid, card: CardId, target: Option<Ref> },
    Summon { player: PlayerId, uid: Uid, card: CardId },
    Attack { src: Ref, dst: Ref },
    Damage { target: Ref, amount: i32, source: Option<Ref>, blocked: bool },
    Heal { target: Ref, amount: i32 },
    Armor { player: PlayerId, amount: i32 },
    Buff { uid: Uid, atk: i32, hp: i32 },
    Keyword { uid: Uid, keyword: Keyword },
    Stun { uid: Uid },
    Death { uid: Uid, card: CardId, player: PlayerId },
    Bounce { uid: Uid, player: PlayerId },
    Steal { uid: Uid, from: PlayerId },
    Discard { player: PlayerId, card: CardId },
    Corruption { player: PlayerId, amount: i32, total: i32 },
    /// Corruption reached its limit.
    Corrupted { player: PlayerId },
    Location { player: PlayerId, card: CardId },
    LocationEnd { player: PlayerId, card: CardId },
    Trigger { uid: Uid },
    Power { player: PlayerId, target: Option<Ref> },
    Projectile { from: Ref, to: Ref, style: ShotStyle },
    Aoe { player: PlayerId, style: AoeStyle },
    Banner { text: String, sub: &'static str },
    GameOver { winner: Winner, survived: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamped {
    pub event: Event,
    /// The whole state right after the event.
    pub after: GameState,
}
