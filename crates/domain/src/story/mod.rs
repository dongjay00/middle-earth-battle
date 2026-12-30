//! The story: fifteen battles from 『호빗』 and 『반지의 제왕』.

mod chapters;
mod scripts;

use crate::ai::Difficulty;
use crate::card::{CardId, HeroId};
use crate::deck::{CardList, expand};
use crate::game::Setup;
pub use chapters::CHAPTERS;
pub use scripts::rules;
use crate::rules::Resolver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Book { Hobbit, Rings }

impl Book {
    pub const fn name(self) -> &'static str { match self { Self::Hobbit => "호빗", Self::Rings => "반지의 제왕" } }
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub who: &'static str,
    pub text: &'static str,
    /// Art id; empty for the narrator.
    pub portrait: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Chapter {
    pub id: &'static str,
    pub book: Book,
    pub title: &'static str,
    pub place: &'static str,
    pub art: &'static str,
    pub goal: &'static str,
    /// Position on the story map, in percent.
    pub map: (f32, f32),
    pub level: Difficulty,
    pub intro: &'static [Line],
    pub outro: &'static [Line],
    pub battle: Battle,
}

#[derive(Clone, Copy, Debug)]
pub struct Battle {
    pub heroes: [&'static str; 2],
    pub hp: [i32; 2],
    pub decks: [CardList; 2],
    pub board: [CardList; 2],
    pub location: [Option<&'static str>; 2],
    pub opening_hand: CardList,
}

impl Chapter {
    pub fn find(id: &str) -> Option<&'static Chapter> { CHAPTERS.iter().find(|c| c.id == id) }
    /// 1 to 15.
    pub fn number(&self) -> usize { CHAPTERS.iter().position(|c| c.id == self.id).map_or(0, |i| i + 1) }
    pub fn setup(&self, seed: u32) -> Setup {
        let b = &self.battle;
        Setup {
            story: Some(self.id),
            hero_hp: b.hp.map(Some),
            start_board: b.board.map(expand),
            start_location: b.location.map(|l| l.map(CardId::of)),
            opening_hand: [expand(b.opening_hand), Vec::new()],
            ..Setup::new(b.heroes.map(HeroId::of), b.decks.map(expand), seed)
        }
    }
}

/// Winning by holding out.
#[derive(Clone, Copy, Debug)]
pub struct Survive {
    pub turns: u32,
    /// What the player is waiting for, e.g. "새벽까지".
    pub until: &'static str,
    pub win_text: &'static str,
}

/// A headline and the line under it.
pub type Banner = (String, &'static str);

/// What is special about a chapter's battle.
#[derive(Clone, Copy, Debug)]
pub struct StoryRules {
    pub survive: Option<Survive>,
    pub on_turn_start: fn(&mut Resolver<'_>, &mut Vec<Banner>),
}
