//! 아이센가드: 방어도, 우루크하이, 공성 무기.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("crebain", "크레바인 떼", 1, 1, 2, Isengard, Common).tribe(Beast)
        .text("유언: 카드를 1장 뽑습니다.")
        .flavor("던랜드의 까마귀들이 사루만의 눈이 되었다.")
        .on_death(|c| c.draw(1)),
    unit("warg_rider", "와르그 기수", 2, 3, 1, Isengard, Common).tribe(Orc).keywords(&[Rush])
        .text("기습"),
    unit("dunlending", "던랜드 야만인", 2, 3, 3, Isengard, Common).tribe(Man)
        .flavor("\"로한의 말 도둑들에게 빼앗긴 땅을 되찾으리라!\""),
    unit("isengard_smith", "아이센가드 대장장이", 2, 1, 3, Isengard, Common).tribe(Orc)
        .text("등장: 아군 하수인 하나에게 +2/+0. 방어도를 1 얻습니다.")
        .may_target(FriendlyUnit)
        .on_play(|c| { c.buff_target(2, 0); c.armor(1); }),
    unit("uruk_warrior", "우루크하이 전사", 3, 3, 4, Isengard, Common).tribe(Uruk)
        .flavor("하얀 손이 찍힌 방패, 햇빛 아래서도 지치지 않는 걸음."),
    unit("uruk_crossbow", "우루크하이 석궁병", 4, 3, 3, Isengard, Common).tribe(Uruk)
        .text("등장: 2의 피해를 줍니다.")
        .target(Enemy)
        .on_play(|c| c.shoot_target(2, Shot::Arrow)),
    unit("grima", "그리마", 2, 1, 3, Isengard, Legendary).title("뱀혓바닥").tribe(Man)
        .text("등장: 적 하수인 하나의 공격력을 -3 합니다.")
        .flavor("\"폐하께서는 쉬셔야 합니다… 아주 오래도록.\"")
        .may_target(EnemyUnit)
        .on_play(|c| c.buff_target(-3, 0)),
    unit("ugluk", "우글룩", 5, 5, 5, Isengard, Legendary).title("하얀 손의 투사").tribe(Uruk).keywords(&[Rush])
        .text("기습. 등장: 다른 아군 우루크하이 모두 +1/+1.")
        .flavor("\"우리는 위대한 우루크하이다! 사루만의 투사들이다!\"")
        .on_play(|c| c.buff_all(c.other_allies(|u| u.tribe() == Some(Uruk)), 1, 1)),
    unit("siege_ballista", "아이센가드 투석기", 5, 2, 5, Isengard, Rare)
        .text("내 턴 종료 시 무작위 적에게 2의 피해를 줍니다.")
        .on_turn_end(|c| { let t = c.random_enemy(); c.shoot(t, 2, Shot::Fire) }),
    unit("berserker", "우루크하이 광전사", 6, 6, 6, Isengard, Epic).tribe(Uruk).keywords(&[Guard])
        .text("방패벽. 피해를 받을 때마다 공격력 +2.")
        .on_damaged(|c| c.buff_this(2, 0)),
    spell("saruman_voice", "사루만의 목소리", 4, Isengard, Epic)
        .text("공격력이 3 이하인 적 하수인 하나를 빼앗습니다.")
        .flavor("그 목소리를 들은 자는 스스로의 생각을 잃었다.")
        .target(EnemyUnit).only(|u| u.atk <= 3, "공격력 3 이하")
        .on_play(|c| if let Some(u) = c.target_unit() { c.steal(u) }),
    spell("blasting_fire", "오르상크의 폭약", 4, Isengard, Rare)
        .text("하수인 하나에게 5의 피해, 그 양옆 하수인에게 2의 피해를 줍니다.")
        .flavor("배수로 아래 불꽃이 일자, 협곡의 벽이 무너졌다.")
        .target(AnyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() {
            let beside = c.sides_of(u);
            c.aoe(Aoe::Fire);
            c.hit(Ref::Unit(u), 5);
            c.hit_all(beside, 2)
        }),
    spell("forge_armor", "강철 단조", 2, Isengard, Common)
        .text("방어도를 3 얻습니다. 카드를 1장 뽑습니다.")
        .on_play(|c| { c.armor(3); c.draw(1); }),
    spell("breeding_pits", "우루크하이 번식장", 5, Isengard, Rare)
        .text("3/3 우루크하이 둘을 소환합니다. 방어도를 2 얻습니다.")
        .on_play(|c| { c.summon_n("uruk_token", 2); c.armor(2); }),
    spell("furnace_fire", "용광로의 불길", 4, Isengard, Common)
        .text("모든 적에게 2의 피해를 줍니다.")
        .flavor("판고른의 나무들이 불길 속에서 비명을 질렀다.")
        .on_play(|c| { c.aoe(Aoe::Fire); c.hit_enemies(2); }),
    location("orthanc", "오르상크", 4, 3, Isengard, Epic)
        .text("지형 (3턴). 내 턴 종료 시 방어도를 3 얻고 무작위 아군 하수인 하나에게 +1/+1.")
        .flavor("부서지지 않는 검은 돌탑.")
        .on_turn_end(|c| { c.armor(3); let mine = c.allies(); if let Some(u) = c.pick(&mine) { c.buff(u, 1, 1) } }),
    location("isengard_pits", "아이센가드 갱도", 5, 2, Isengard, Rare)
        .text("지형 (2턴). 내 턴 시작 시 3/3 우루크하이를 소환합니다.")
        .on_turn_start(|c| c.summon("uruk_token")),
    unit("uruk_phalanx", "우루크하이 밀집대", 3, 3, 3, Isengard, Common).tribe(Uruk).art("uruk_warrior").formation()
        .text("대열 — 등장: 두 하수인 사이에 놓으면 +1/+2와 방패벽을 얻습니다.")
        .flavor("방패와 방패가 맞물려 강철 벽이 된다.")
        .on_play(|c| if c.between() { c.buff_this(1, 2); c.give_this(Guard) }),
];
