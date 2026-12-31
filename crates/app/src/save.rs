//! What is kept between sessions. The JSON is the one the 1.x app wrote, so its data can be carried over as it is.
use crate::words::slug;
use meb_domain::{CardId, Faction, HeroId, content::{find_card, find_hero}, deck::{DECKS, DeckDef, problems}};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct Deck { pub id: String, pub name: String, pub faction: Faction, pub hero: HeroId, pub cards: Vec<CardId> }
impl Deck {
    pub fn ready(&self) -> bool { problems(self.faction, &self.cards).is_empty() }
}
pub fn deck_of(f: Faction) -> &'static DeckDef { DECKS.iter().find(|d| d.faction == f).unwrap_or(&DECKS[0]) }

#[derive(Clone, Debug, PartialEq)]
pub struct Data { pub cleared: Vec<String>, pub wins: u32, pub losses: u32, pub decks: Vec<Deck>, pub sound: bool }
impl Default for Data { fn default() -> Self { Data { cleared: Vec::new(), wins: 0, losses: 0, decks: Vec::new(), sound: true } } }

impl Data {
    /// Whatever cannot be read is left out; a damaged file must not keep anyone from playing.
    pub fn parse(s: &str) -> Self {
        let v: Value = serde_json::from_str(s).unwrap_or_default();
        let p = &v["progress"];
        let strings = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() };
        let n = |v: &Value| v.as_u64().unwrap_or(0) as u32;
        let deck = |d: &Value| {
            let own = DECKS.iter().find(|x| slug(x.faction) == d["faction"].as_str().unwrap_or_default())?;
            let hero = d["hero"].as_str().filter(|h| own.heroes.contains(h)).and_then(find_hero).unwrap_or(own.hero());
            let cards = strings(&d["cards"]).iter().filter_map(|c| find_card(c)).collect();
            Some(Deck { id: d["id"].as_str()?.into(), name: d["name"].as_str().unwrap_or("이름 없는 덱").into(), faction: own.faction, hero, cards })
        };
        Data {
            cleared: strings(&p["cleared"]), wins: n(&p["wins"]), losses: n(&p["losses"]),
            decks: v["decks"].as_array().into_iter().flatten().filter_map(deck).collect(),
            sound: v["sound"].as_bool().unwrap_or(true),
        }
    }
    pub fn json(&self) -> String {
        let decks: Vec<Value> = self.decks.iter().map(|d| json!({
            "id": d.id, "name": d.name, "faction": slug(d.faction), "hero": d.hero.def().id, "cards": d.cards.iter().map(|c| c.def().id).collect::<Vec<_>>(),
        })).collect();
        json!({ "progress": { "cleared": self.cleared, "wins": self.wins, "losses": self.losses }, "decks": decks, "sound": self.sound }).to_string()
    }
    pub fn has_cleared(&self, id: &str) -> bool { self.cleared.iter().any(|c| c == id) }
    pub fn clear(&mut self, id: &str) { if !self.has_cleared(id) { self.cleared.push(id.into()) } }
}
