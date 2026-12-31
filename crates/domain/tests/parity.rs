//! 1.x 엔진과의 일치: 같은 행동을 하면 가능한 수, 일어난 일, 그 순간의 상태가 모두 같아야 한다.
//! 기록(fixtures/parity.jsonl)은 1.x 엔진이 만들었다. 만든 코드는 `v1-final` 태그의 fixtures/parity.ts 에 있다.

use meb_domain::ai::{Difficulty, choose_action};
use meb_domain::deck::{DeckDef, pool_for};
use meb_domain::story::Chapter;
use meb_domain::*;
use serde_json::Value;

fn r(r: Option<Ref>) -> String {
    match r { None => "-".into(), Some(Ref::Hero(p)) => format!("h{p}"), Some(Ref::Unit(u)) => format!("u{u}") }
}
fn low(x: impl std::fmt::Debug) -> String { format!("{x:?}").to_lowercase() }
fn winner(w: Option<Winner>) -> String {
    match w { None => "-".into(), Some(Winner::Draw) => "draw".into(), Some(Winner::Player(p)) => p.to_string() }
}

fn state(s: &GameState, rng: bool) -> String {
    let cards = |v: &[HandCard]| v.iter().map(|c| format!("{}{:?}{}", c.uid, c.card, c.cost_mod)).collect::<Vec<_>>().join(",");
    let players = s.players.iter().map(|p| {
        let board: Vec<_> = p.board.iter().map(|u| {
            let kw: Vec<_> = u.keywords.iter().map(low).collect();
            format!("{}{:?}{}/{}/{}/{}/{}/{}{}{}{}", u.uid, u.card, u.owner, u.atk, u.hp, u.max_hp, kw.join(","),
                u.sleeping as u8, u.attacks_made, u.stunned as u8, u.buffed as u8)
        }).collect();
        format!("{:?} {} {} {} {} {} {} {} {} {} {} {} {} {}", p.hero.id, p.hero.hp, p.hero.max_hp, p.hero.armor, p.hero.power_used as u8,
            p.hope, p.max_hope, p.corruption, p.fatigue, p.cards_played_this_turn, cards(&p.deck), cards(&p.hand), board.join(","),
            p.location.map_or("-".into(), |l| format!("{}{:?}{}", l.uid, l.card, l.turns_left)))
    }).collect::<Vec<_>>().join("|");
    let rng = if rng { s.rng.0.to_string() } else { String::new() };
    format!("{} {} {} {} {},{} {rng}|{players}", s.active, s.turn, s.next_uid, winner(s.winner), s.turns_taken[0], s.turns_taken[1])
}

fn event(e: &Event) -> Option<String> {
    use Event::*;
    Some(match e {
        Start { first } => format!("start {first}"),
        Turn { player } => format!("turn {player}"),
        Corrupted { player } => format!("corrupted {player}"),
        Draw { player, uid, burned } => format!("draw {player} {uid} {}", *burned as u8),
        Fatigue { player, amount } => format!("fatigue {player} {amount}"),
        Armor { player, amount } => format!("armor {player} {amount}"),
        Play { player, uid, card, target } => format!("play {player} {uid} {card:?} {}", r(*target)),
        Summon { player, uid, card } => format!("summon {player} {uid} {card:?}"),
        Death { player, uid, card } => format!("death {player} {uid} {card:?}"),
        Attack { src, dst } => format!("attack {} {}", r(Some(*src)), r(Some(*dst))),
        Damage { target, amount, source, blocked } => format!("damage {} {amount} {} {}", r(Some(*target)), r(*source), *blocked as u8),
        Heal { target, amount } => format!("heal {} {amount}", r(Some(*target))),
        Buff { uid, atk, hp } => format!("buff {uid} {atk} {hp}"),
        Keyword { uid, keyword } => format!("keyword {uid} {}", low(keyword)),
        Stun { uid } => format!("stun {uid}"),
        Trigger { uid } => format!("trigger {uid}"),
        Bounce { uid, player } => format!("bounce {uid} {player}"),
        Steal { uid, from } => format!("steal {uid} {from}"),
        Discard { player, card } => format!("discard {player} {card:?}"),
        Location { player, card } => format!("location {player} {card:?}"),
        LocationEnd { player, card } => format!("locationEnd {player} {card:?}"),
        Corruption { amount: ..0, .. } => return None,
        Corruption { player, amount, total } => format!("corruption {player} {amount} {total}"),
        Power { player, target } => format!("power {player} {}", r(*target)),
        Projectile { from, to, style } => format!("projectile {} {} {}", r(Some(*from)), r(Some(*to)), low(style)),
        Aoe { player, style } => format!("aoe {player} {}", low(style)),
        Banner { text, sub } => format!("banner {text} {sub}"),
        GameOver { winner: w, survived } => format!("gameover {} {}", winner(Some(*w)), *survived as u8),
    })
}

fn act(a: Action) -> String {
    match a {
        Action::End => "e".into(),
        Action::Power { target } => format!("w{}", r(target)),
        Action::Attack { attacker, target } => format!("a{attacker} {}", r(Some(target))),
        Action::Play { uid, target, at } => format!("p{uid} {} {}", r(target), at.map_or("-".into(), |i| i.to_string())),
    }
}

fn fnv(text: &str) -> String {
    let mut h = text.bytes().fold(0x811c_9dc5u32, |h, x| (h ^ u32::from(x)).wrapping_mul(0x0100_0193));
    let mut out = Vec::new();
    loop {
        out.push(char::from_digit(h % 36, 36).unwrap());
        h /= 36;
        if h == 0 { return out.iter().rev().collect() }
    }
}
fn transcript(log: &[Stamped], s: &GameState) -> String {
    let snapshot = |e: &Stamped| if matches!(e.event, Event::LocationEnd { .. }) { String::new() } else { state(&e.after, false) };
    let mut lines: Vec<String> = log.iter().filter_map(|e| Some(format!("{} => {}", event(&e.event)?, snapshot(e)))).collect();
    lines.push(state(s, true));
    lines.join("\n")
}

#[test]
fn 무작위_대국_190판이_1점대_엔진과_사건_하나까지_같다() {
    let mut seen = std::collections::HashSet::new();
    let (mut games, mut actions) = (0, 0);
    for line in include_str!("fixtures/parity.jsonl").lines() {
        let g: Value = serde_json::from_str(line).unwrap();
        if g["steps"].is_null() { continue }
        let seed = g["seed"].as_u64().unwrap() as u32;
        let setup = match g["story"].as_str() {
            Some(id) => Chapter::find(id).unwrap().setup(seed),
            None => {
                let deck = |i: usize| g["decks"][i].as_str().unwrap().split(' ').map(CardId::of).collect();
                let hero = |i: usize| HeroId::of(g["heroes"][i].as_str().unwrap());
                Setup { first: g["first"].as_u64().unwrap() as usize, ..Setup::new([hero(0), hero(1)], [deck(0), deck(1)], seed) }
            }
        };
        let name = format!("{} seed {seed}", g["story"].as_str().unwrap_or("random"));
        let (mut s, log) = create(&setup);
        let steps: Vec<&str> = g["steps"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        let t = transcript(&log, &s);
        assert_eq!(steps[0], format!("start {}", fnv(&t)), "{name}: 시작\n{t}");
        for (i, step) in steps[1..].iter().enumerate() {
            let legal = legal_actions(&s);
            let a = *legal.iter().find(|a| step.starts_with(&format!("{} ", act(**a)))).unwrap_or_else(|| panic!("{name} #{i}: {step} 이 없음"));
            let moves = legal.iter().map(|a| act(*a)).collect::<Vec<_>>().join(",");
            let log = apply(&mut s, a).unwrap();
            for e in &log {
                if let Event::Play { card, .. } | Event::Summon { card, .. } = e.event { seen.insert(card); }
            }
            let t = transcript(&log, &s);
            assert_eq!(*step, format!("{} {} {}", act(a), fnv(&moves), fnv(&t)), "{name} #{i}\n{moves}\n{t}");
            actions += 1;
        }
        games += 1;
    }
    assert_eq!(games, 190);
    assert!(actions > 5000, "{actions}");
    let missed: Vec<_> = CardId::all().filter(|c| !seen.contains(c)).collect();
    assert!(missed.is_empty(), "한 번도 나오지 않은 카드: {missed:?}");
}

#[test]
fn 어려움_난이도도_1점대와_똑같은_수를_두고_덱_편집기의_순서도_같다() {
    let mut games = 0;
    for line in include_str!("fixtures/parity.jsonl").lines() {
        let g: Value = serde_json::from_str(line).unwrap();
        let Some(moves) = g["moves"].as_array() else { continue };
        let [a, b] = [0, 1].map(|i: usize| DeckDef::find(g["hard"][i].as_str().unwrap()).unwrap());
        let mut s = create(&Setup::new([a.hero(), b.hero()], [a.cards(), b.cards()], g["seed"].as_u64().unwrap() as u32)).0;
        for (i, m) in moves.iter().enumerate() {
            let chosen = choose_action(&s, Difficulty::Hard, &mut Rng(0));
            assert_eq!(act(chosen), m.as_str().unwrap(), "{} #{i}", a.id);
            apply_in_place(&mut s, chosen);
        }
        assert!(s.over());
        // 이름순이라, 2.0에서 이름을 바꾼 카드(한자가 글꼴에 없었다)는 자리가 다르다
        const RENAMED: &str = "army_of_dead";
        let pool: Vec<_> = pool_for(a.faction).iter().map(|c| c.def().id).filter(|c| *c != RENAMED).collect();
        let old: Vec<_> = g["pool"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).filter(|c| *c != RENAMED).collect();
        assert_eq!(pool, old, "{}", a.id);
        games += 1;
    }
    assert_eq!(games, 6);
}
