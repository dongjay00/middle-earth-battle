//! 스토리에만 나오는 적.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("stone_troll", "바위트롤", 5, 5, 6, Shadow, Rare).tribe(Troll).story()
        .flavor("\"양고기, 어제도 양고기, 그제도 양고기!\""),
    unit("troll_cook", "트롤 요리사", 3, 3, 4, Shadow, Common).tribe(Troll).art("stone_troll").story()
        .text("등장: 무작위 적 하수인 하나에게 2의 피해를 줍니다.")
        .on_play(|c| { let foes = c.foes(); let t = c.pick(&foes).map(Ref::Unit); c.shoot(t, 2, Shot::Fire) }),
    unit("warg", "와르그", 2, 2, 2, Shadow, Common).tribe(Beast).keywords(&[Rush]).story()
        .text("기습"),
    unit("goblin_captain", "고블린 대장", 3, 3, 3, Shadow, Common).tribe(Goblin).story()
        .text("등장: 1/1 고블린을 소환합니다.")
        .on_play(|c| c.summon("goblin")),
    unit("goblin_scribe", "고블린 채찍잡이", 2, 2, 3, Shadow, Common).tribe(Goblin).story()
        .text("다른 아군 고블린 모두 +1 공격력 (등장 시).")
        .on_play(|c| c.buff_all(c.other_allies(|u| u.tribe() == Some(Goblin)), 1, 0)),
    location("smaug_hoard", "용의 보물더미", 3, 3, Shadow, Epic).story()
        .text("지형 (3턴). 내 턴 시작 시 방어도를 4 얻습니다.")
        .on_turn_start(|c| c.armor(4)),
    unit("young_drake", "불도마뱀", 3, 3, 3, Shadow, Common).tribe(Dragon).story()
        .text("등장: 무작위 적에게 1의 피해.")
        .on_play(|c| { let t = c.random_enemy(); c.shoot(t, 1, Shot::Fire) }),
    unit("ringwraith", "반지악령", 3, 3, 2, Shadow, Common).tribe(Wraith).keywords(&[Poison]).art("nazgul").story()
        .text("모르굴 독"),
    unit("moria_orc", "모리아 오크", 2, 2, 2, Shadow, Common).tribe(Orc).art("mordor_orc").story(),
    unit("cave_troll", "동굴 트롤", 5, 6, 6, Shadow, Rare).tribe(Troll).keywords(&[Guard]).art("olog_hai").story()
        .text("방패벽"),
    spell("flame_of_udun", "우둔의 불꽃", 4, Shadow, Epic).story()
        .text("모든 적 하수인에게 2의 피해, 적 영웅에게 2의 피해.")
        .on_play(|c| { c.aoe(Aoe::Fire); c.hit_all(c.foes(), 2); c.hit(Ref::Hero(c.foe()), 2); }),
    unit("mirkwood_spider", "어둠숲 거미", 3, 2, 3, Shadow, Common).tribe(Spider).keywords(&[Poison]).story()
        .text("모르굴 독")
        .flavor("\"뚱뚱하고 맛있어 보이는군!\""),
    spell("spider_web", "거미줄 덫", 2, Shadow, Common).story()
        .text("무작위 적 하수인 둘을 기절시킵니다.")
        .on_play(|c| { let two = c.sample(c.foes(), 2); c.stun_all(two) }),
    unit("goblin_warrior", "회색산맥 고블린", 2, 2, 3, Shadow, Common).tribe(Goblin).story(),
    unit("barrow_wight_card", "고분악령", 4, 3, 4, Shadow, Rare).tribe(Wraith).story()
        .text("등장: 적 하수인 하나를 기절시킵니다.")
        .may_target(EnemyUnit)
        .on_play(|c| c.stun_target()),
    unit("uruk_tracker", "우루크하이 추적자", 3, 3, 3, Isengard, Common).tribe(Uruk).keywords(&[Rush]).art("uruk_warrior").story()
        .text("기습"),
    spell("eye_gaze", "사우론의 시선", 3, Shadow, Epic).art("eye_of_sauron").story()
        .text("적 영웅에게 타락 +3. 적 하수인 하나를 기절시킵니다.")
        .on_play(|c| { c.corrupt(3); let foes = c.foes(); if let Some(u) = c.pick(&foes) { c.stun(u) } }),
];
