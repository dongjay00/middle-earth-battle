//! What a card and a hero are. The cards themselves live in [`crate::content`].

use crate::content;
use crate::effect::Effect;
use crate::state::Unit;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Faction { Gondor, Elves, Mordor, Isengard, Dwarves, Shire, Neutral, Shadow }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity { Common, Rare, Epic, Legendary }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tribe { Man, Elf, Dwarf, Hobbit, Wizard, Orc, Uruk, Troll, Wraith, Beast, Ent, Spirit, Dragon, Goblin, Spider }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Keyword {
    /// 방패벽: enemies must attack this first.
    Guard = 1,
    /// 돌격: can attack at once.
    Charge = 2,
    /// 기습: can attack units at once.
    Rush = 4,
    /// 가호: ignores the first damage taken.
    Ward = 8,
    /// 은신: the enemy cannot target it until it attacks.
    Stealth = 16,
    /// 모르굴 독: destroys any unit it damages.
    Poison = 32,
}

impl Keyword {
    pub const ALL: [Keyword; 6] = [Self::Guard, Self::Charge, Self::Rush, Self::Ward, Self::Stealth, Self::Poison];
}

/// A set of keywords.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Keywords(u8);

impl Keywords {
    pub const fn of(list: &[Keyword]) -> Self {
        let (mut bits, mut i) = (0, 0);
        while i < list.len() {
            bits |= list[i] as u8;
            i += 1;
        }
        Self(bits)
    }
    pub const fn has(self, k: Keyword) -> bool { self.0 & k as u8 != 0 }
    pub fn add(&mut self, k: Keyword) { self.0 |= k as u8 }
    pub fn remove(&mut self, k: Keyword) { self.0 &= !(k as u8) }
    pub const fn is_empty(self) -> bool { self.0 == 0 }
    pub fn iter(self) -> impl Iterator<Item = Keyword> { Keyword::ALL.into_iter().filter(move |k| self.has(*k)) }
}

impl fmt::Debug for Keywords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_set().entries(self.iter()).finish() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind { Any, Enemy, Friendly, AnyUnit, EnemyUnit, FriendlyUnit, EnemyHero }

pub type UnitFilter = fn(&Unit) -> bool;

#[derive(Clone, Copy, Debug)]
pub struct TargetSpec {
    pub kind: TargetKind,
    /// The card may still be played when nothing can be targeted.
    pub optional: bool,
    /// An extra condition on units, and how to say it to the player.
    pub filter: Option<(UnitFilter, &'static str)>,
}

impl TargetSpec {
    pub const fn new(kind: TargetKind) -> Self { Self { kind, optional: false, filter: None } }
    pub const fn optional(mut self) -> Self { self.optional = true; self }
    pub const fn only(mut self, filter: UnitFilter, text: &'static str) -> Self { self.filter = Some((filter, text)); self }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Unit { attack: i32, health: i32 },
    Spell,
    /// Stays for this many of its owner's turns.
    Location { turns: i32 },
}

/// A card, written as a chain: `unit("goblin", "고블린", 1, 1, 1, Shadow, Common).tribe(Goblin)`.
#[derive(Clone, Copy, Debug)]
pub struct CardDef {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub kind: CardKind,
    pub cost: i32,
    pub faction: Faction,
    pub rarity: Rarity,
    pub tribe: Option<Tribe>,
    pub keywords: Keywords,
    pub text: &'static str,
    pub flavor: &'static str,
    pub art: &'static str,
    /// Made by other cards; cannot be put in a deck.
    pub token: bool,
    /// Appears only in the story.
    pub story: bool,
    /// Goes back to the hand after it is cast.
    pub returns_to_hand: bool,
    /// 대열: the effect depends on where the unit is placed, so every gap is a distinct play.
    pub positional: bool,
    /// How much the AI likes to play this.
    pub ai_bias: f64,
    pub target: Option<TargetSpec>,
    /// 등장 for units, the effect itself for spells.
    pub on_play: Option<Effect>,
    /// 유언.
    pub on_death: Option<Effect>,
    pub on_turn_start: Option<Effect>,
    pub on_turn_end: Option<Effect>,
    /// After this unit survives damage.
    pub on_damaged: Option<Effect>,
}

const fn base(id: &'static str, name: &'static str, kind: CardKind, cost: i32, faction: Faction, rarity: Rarity) -> CardDef {
    CardDef {
        id, name, title: "", kind, cost, faction, rarity, tribe: None, keywords: Keywords(0), text: "", flavor: "", art: id,
        token: false, story: false, returns_to_hand: false, positional: false, ai_bias: 0.0, target: None,
        on_play: None, on_death: None, on_turn_start: None, on_turn_end: None, on_damaged: None,
    }
}
pub const fn unit(id: &'static str, name: &'static str, cost: i32, attack: i32, health: i32, faction: Faction, rarity: Rarity) -> CardDef {
    base(id, name, CardKind::Unit { attack, health }, cost, faction, rarity)
}
pub const fn spell(id: &'static str, name: &'static str, cost: i32, faction: Faction, rarity: Rarity) -> CardDef {
    base(id, name, CardKind::Spell, cost, faction, rarity)
}
pub const fn location(id: &'static str, name: &'static str, cost: i32, turns: i32, faction: Faction, rarity: Rarity) -> CardDef {
    base(id, name, CardKind::Location { turns }, cost, faction, rarity)
}

impl CardDef {
    pub const fn title(mut self, v: &'static str) -> Self { self.title = v; self }
    pub const fn tribe(mut self, v: Tribe) -> Self { self.tribe = Some(v); self }
    pub const fn keywords(mut self, v: &[Keyword]) -> Self { self.keywords = Keywords::of(v); self }
    pub const fn text(mut self, v: &'static str) -> Self { self.text = v; self }
    pub const fn flavor(mut self, v: &'static str) -> Self { self.flavor = v; self }
    pub const fn art(mut self, v: &'static str) -> Self { self.art = v; self }
    pub const fn token(mut self) -> Self { self.token = true; self }
    pub const fn story(mut self) -> Self { self.story = true; self }
    pub const fn returns_to_hand(mut self) -> Self { self.returns_to_hand = true; self }
    pub const fn formation(mut self) -> Self { self.positional = true; self }
    pub const fn ai_bias(mut self, v: f64) -> Self { self.ai_bias = v; self }
    pub const fn target(mut self, v: TargetKind) -> Self { self.target = Some(TargetSpec::new(v)); self }
    /// Like [`Self::target`], but playable when there is nothing to choose.
    pub const fn may_target(mut self, v: TargetKind) -> Self { self.target = Some(TargetSpec::new(v).optional()); self }
    /// Narrows the target down further.
    pub const fn only(mut self, filter: UnitFilter, text: &'static str) -> Self {
        if let Some(t) = self.target { self.target = Some(t.only(filter, text)) }
        self
    }
    pub const fn on_play(mut self, v: Effect) -> Self { self.on_play = Some(v); self }
    pub const fn on_death(mut self, v: Effect) -> Self { self.on_death = Some(v); self }
    pub const fn on_turn_start(mut self, v: Effect) -> Self { self.on_turn_start = Some(v); self }
    pub const fn on_turn_end(mut self, v: Effect) -> Self { self.on_turn_end = Some(v); self }
    pub const fn on_damaged(mut self, v: Effect) -> Self { self.on_damaged = Some(v); self }

    pub const fn is_unit(&self) -> bool { matches!(self.kind, CardKind::Unit { .. }) }
    pub const fn is_spell(&self) -> bool { matches!(self.kind, CardKind::Spell) }
    pub const fn is_location(&self) -> bool { matches!(self.kind, CardKind::Location { .. }) }
    pub const fn attack(&self) -> i32 { if let CardKind::Unit { attack, .. } = self.kind { attack } else { 0 } }
    pub const fn health(&self) -> i32 { if let CardKind::Unit { health, .. } = self.kind { health } else { 0 } }
    /// Can be put in a deck.
    pub const fn collectible(&self) -> bool { !self.token && !self.story }
}

#[derive(Clone, Copy, Debug)]
pub struct HeroDef {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub faction: Faction,
    pub hp: i32,
    pub art: &'static str,
    pub power: Power,
}

#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub name: &'static str,
    pub text: &'static str,
    pub cost: i32,
    pub target: Option<TargetSpec>,
    pub effect: Effect,
}

impl HeroDef {
    pub const fn new(id: &'static str, name: &'static str, title: &'static str, faction: Faction, hp: i32, art: &'static str) -> Self {
        Self { id, name, title, faction, hp, art, power: Power { name: "", text: "", cost: 0, target: None, effect: |_| () } }
    }
    pub const fn power(mut self, name: &'static str, cost: i32, text: &'static str, effect: Effect) -> Self {
        self.power = Power { name, text, cost, target: self.power.target, effect };
        self
    }
    /// What the power needs to be aimed at.
    pub const fn target(mut self, v: TargetKind) -> Self { self.power.target = Some(TargetSpec::new(v)); self }
}

/// A card's place in the catalogue: cheap to copy, and always a card that exists.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardId(pub(crate) u16);

impl CardId {
    pub fn find(id: &str) -> Option<Self> { content::find_card(id) }
    /// For ids written in the source. Ids from outside go through [`CardId::find`].
    #[track_caller]
    pub fn of(id: &str) -> Self { Self::find(id).unwrap_or_else(|| panic!("unknown card {id}")) }
    pub fn def(self) -> &'static CardDef { &content::cards()[self.0 as usize] }
    pub fn all() -> impl Iterator<Item = Self> { (0..content::cards().len() as u16).map(Self) }
}
impl fmt::Debug for CardId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.def().id) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HeroId(pub(crate) u8);

impl HeroId {
    pub fn find(id: &str) -> Option<Self> { content::find_hero(id) }
    #[track_caller]
    pub fn of(id: &str) -> Self { Self::find(id).unwrap_or_else(|| panic!("unknown hero {id}")) }
    pub fn def(self) -> &'static HeroDef { &content::heroes::HEROES[self.0 as usize] }
    pub fn all() -> impl Iterator<Item = Self> { (0..content::heroes::HEROES.len() as u8).map(Self) }
}
impl fmt::Debug for HeroId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.def().id) }
}
