//! 1.x가 기록한 대국(packages/core/tests/fixtures/replays.json)을 다시 두면 같은 결과가 나와야 한다.

use crate::helpers::*;
use meb_domain::ai::{Difficulty, choose_action};
use serde_json::{Value, json};
use std::sync::LazyLock;

static REPLAYS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../packages/core/tests/fixtures/replays.json")).unwrap()
});

fn setup(v: &Value) -> Setup {
    let ids = |v: &Value| v.as_array().map_or(vec![], |a| a.iter().map(|c| CardId::of(c.as_str().unwrap())).collect());
    let hero = |i: usize| HeroId::of(v["heroes"][i].as_str().unwrap());
    let both = |k: &str| [ids(&v[k][0]), ids(&v[k][1])];
    Setup {
        first: v["first"].as_u64().unwrap() as usize,
        story: v["storyId"].as_str().map(|id| story::Chapter::find(id).unwrap().id),
        start_board: both("startBoard"),
        start_location: [0, 1].map(|i| v["startLocation"][i].as_str().map(CardId::of)),
        hero_hp: [0, 1].map(|i| v["heroHp"][i].as_i64().map(|n| n as i32)),
        opening_hand: both("openingHand"),
        ..Setup::new([hero(0), hero(1)], both("decks"), v["seed"].as_u64().unwrap() as u32)
    }
}

fn action(v: &Value) -> Action {
    let uid = |v: &Value| v.as_u64().unwrap() as Uid;
    let target = match v["target"]["kind"].as_str() {
        Some("hero") => Some(Ref::Hero(v["target"]["player"].as_u64().unwrap() as usize)),
        Some(_) => Some(Ref::Unit(uid(&v["target"]["uid"]))),
        None => None,
    };
    match v["type"].as_str().unwrap() {
        "play" => Action::Play { uid: uid(&v["uid"]), target, at: v["pos"].as_u64().map(|n| n as usize) },
        "attack" => Action::Attack { attacker: uid(&v["attacker"]), target: target.unwrap() },
        "power" => Action::Power { target },
        _ => Action::End,
    }
}

fn summary(s: &GameState) -> Value {
    let unit = |u: &Unit| {
        let mut kw: Vec<String> = u.keywords.iter().map(|k| format!("{k:?}").to_lowercase()).collect();
        kw.sort();
        format!("{:?}:{}/{}{}{}", u.card, u.atk, u.hp, if kw.is_empty() { "" } else { ":" }, kw.join(","))
    };
    json!({
        "winner": match s.winner { None => Value::Null, Some(Winner::Draw) => json!("draw"), Some(Winner::Player(p)) => json!(p) },
        "turn": s.turn, "active": s.active,
        "players": s.players.iter().map(|p| json!({
            "hp": p.hero.hp, "armor": p.hero.armor, "hope": p.hope, "maxHope": p.max_hope, "corruption": p.corruption, "fatigue": p.fatigue,
            "hand": p.hand.iter().map(|c| c.card.def().id).collect::<Vec<_>>(),
            "deck": p.deck.len(),
            "board": p.board.iter().map(unit).collect::<Vec<_>>(),
            "location": p.location.map(|l| format!("{:?}:{}", l.card, l.turns_left)),
        })).collect::<Vec<_>>(),
    })
}

#[test]
fn 기록된_대국을_재생하면_기록된_결과와_같다() {
    assert!(REPLAYS.len() >= 8);
    for r in REPLAYS.iter() {
        let (mut s, _) = create(&setup(&r["setup"]));
        for a in r["actions"].as_array().unwrap() { assert!(apply_in_place(&mut s, action(a)), "{}: {a}", r["name"]); }
        assert_eq!(summary(&s), r["expected"], "{}", r["name"]);
    }
}
#[test]
fn 보통_난이도는_기록된_대국과_똑같은_수를_둔다() {
    for r in REPLAYS.iter() {
        let (mut s, _) = create(&setup(&r["setup"]));
        for (i, a) in r["actions"].as_array().unwrap().iter().enumerate() {
            let chosen = choose_action(&s, Difficulty::Normal, &mut Rng(0));
            assert_eq!(chosen, action(a), "{} #{i}", r["name"]);
            apply_in_place(&mut s, chosen);
        }
    }
}
