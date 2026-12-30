use crate::helpers::*;
use meb_domain::ai::{Difficulty, choose_action};
use meb_domain::tutorial::{Focus, STEPS, Step, Wait, foe_action, setup};
use std::collections::HashMap;

fn step(id: &str) -> &'static Step { STEPS.iter().find(|s| s.id == id).unwrap() }

/// 안내가 가리키는 대상이 지금 전장에 있는가.
fn visible(f: Focus, t: &Table) -> bool {
    match f { Focus::HandCard(id) => t.hand(0).contains(&id), Focus::Unit(p, id) => t.board(p).contains(&id), _ => true }
}

/// 모든 안내를 따르는 플레이어로 끝까지 둔다. 마지막 단계와, 단계마다 처음 나온 턴을 돌려준다.
fn follow(mut pick: impl FnMut(&[Action]) -> Action) -> (Table, &'static str, HashMap<&'static str, u32>) {
    let mut t = Table(create(&setup()).0);
    let (mut i, mut shown, mut rng) = (0, HashMap::new(), Rng(1));
    for _ in 0..400 {
        if t.over() { break }
        if t.active == 1 {
            let a = foe_action(&t, &mut rng);
            assert!(t.act(a));
            continue;
        }
        let step = &STEPS[i];
        shown.entry(step.id).or_insert_with(|| {
            assert!(visible(step.focus, &t), "{}: 안내가 가리키는 대상이 없음", step.id);
            t.0.turns_taken[0]
        });
        match step.wait {
            Wait::Tap => i += 1,
            Wait::Free => { let a = choose_action(&t, Difficulty::Normal, &mut rng); assert!(t.act(a)); }
            Wait::Act { .. } => {
                let acts: Vec<Action> = legal_actions(&t).into_iter().filter(|a| step.allows(&t, *a)).collect();
                assert!(!acts.is_empty(), "{}: 할 수 있는 행동이 없음", step.id);
                assert!(t.act(pick(&acts)));
                if step.done(&t) { i += 1 }
            }
        }
    }
    (t, STEPS[i].id, shown)
}

#[test]
fn 덱은_섞이지_않고_위에서부터_뽑힌다() {
    let mut t = Table(create(&setup()).0);
    assert_eq!(t.hand(0), ["gondor_soldier", "wall_archer", "elbereth", "rohan_rider"]);
    assert_eq!(t.hand(1), ["goblin", "morannon_guard", "haradrim_archer", "goblin", "hope_spark"]);
    assert_eq!(t.foe().hero.hp, 12);
}
#[test]
fn 안내만_따르면_배울_턴에_배우고_승리한다() {
    let (t, last, shown) = follow(|acts| acts[0]);
    assert_eq!((t.winner, last), (Some(Winner::Player(0)), "finish"));
    for (i, id) in ["play-soldier", "attack", "spell", "charge", "power"].iter().enumerate() { assert_eq!(shown[id], i as u32 + 1, "{id}"); }
}
#[test]
fn 자유롭게_고르는_단계에서_무엇을_골라도_막히지_않는다() {
    let mut rng = Rng(7);
    for run in 0..100 {
        let (t, last, _) = follow(|acts| rng.pick(acts).unwrap());
        assert!(t.over(), "{run}");
        assert_eq!(last, "finish");
    }
}
#[test]
fn 안내와_다른_행동은_막힌다() {
    let t = Table(create(&setup()).0);
    let play = step("play-soldier");
    assert!(!STEPS[0].allows(&t, Action::End) && !play.allows(&t, Action::End));
    let soldier = t.players[0].hand[0].uid;
    assert!(play.can(&t, |a| matches!(a, Action::Play { uid, .. } if uid == soldier)));
    assert!(!play.can(&t, |a| matches!(a, Action::Power { .. })));
}
#[test]
fn 상대는_정해진_카드를_한_턴에_하나씩_낸다() {
    let mut t = Table(create(&setup()).0);
    t.end();
    let a = foe_action(&t, &mut Rng(1));
    assert!(t.act(a));
    assert_eq!(t.board(1), ["goblin"]);
    assert_eq!(foe_action(&t, &mut Rng(1)), Action::End);
}
