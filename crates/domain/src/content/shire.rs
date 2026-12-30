//! 샤이어 (호빗): 물량, 치유, 은신, 호빗 시너지.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("hedge_warden", "울타리 파수꾼", 1, 1, 3, Shire, Common).tribe(Hobbit).keywords(&[Guard])
        .text("방패벽")
        .flavor("\"높은울타리를 넘어오는 건 아무도 없어.\""),
    unit("bywater_archer", "강변마을 궁수", 2, 2, 1, Shire, Common).tribe(Hobbit)
        .text("등장: 1의 피해를 줍니다.")
        .target(Enemy)
        .on_play(|c| c.shoot_target(1, Shot::Arrow)),
    unit("lobelia", "로벨리아", 2, 2, 2, Shire, Common).title("자루골 집안").tribe(Hobbit)
        .text("등장: 적 하수인 하나를 기절시킵니다.")
        .flavor("그녀의 우산은 오크보다 무서웠다.")
        .may_target(EnemyUnit)
        .on_play(|c| c.stun_target()),
    unit("hamfast", "햄 감지 영감", 2, 1, 3, Shire, Common).tribe(Hobbit)
        .text("등장: 모든 아군의 체력을 2 회복합니다.")
        .flavor("\"감자 얘기라면 내가 좀 알지.\"")
        .on_play(|c| { c.heal_hero(2); c.heal_units(c.allies(), 2); }),
    unit("rosie", "로지 코튼", 2, 1, 3, Shire, Rare).tribe(Hobbit)
        .text("내 턴 종료 시 무작위 다른 아군 호빗 하나에게 +1/+1.")
        .on_turn_end(|c| {
            let others = c.other_allies(|u| u.tribe() == Some(Hobbit));
            if let Some(u) = c.pick(&others) { c.buff(u, 1, 1) }
        }),
    unit("maggot", "매곳 농부", 3, 2, 3, Shire, Rare).tribe(Hobbit)
        .text("등장: 2/1 기습 사냥개 둘을 소환합니다.")
        .flavor("\"버섯 도둑들! 사냥개를 풀어라!\"")
        .on_play(|c| c.summon_n("maggot_dog", 2)),
    unit("fatty_bolger", "뚱보 볼저", 3, 1, 6, Shire, Common).tribe(Hobbit).keywords(&[Guard])
        .text("방패벽"),
    unit("old_took", "툭 노인", 4, 3, 4, Shire, Epic).title("제라운티우스").tribe(Hobbit)
        .text("등장: 카드를 2장 뽑습니다.")
        .flavor("백서른 살까지 산 툭 집안의 어른.")
        .on_play(|c| c.draw(2)),
    unit("bullroarer", "황소울음 툭", 5, 4, 5, Shire, Legendary).title("반도브라스").tribe(Hobbit)
        .text("등장: 체력이 3 이하인 적 하수인 하나를 처치합니다.")
        .flavor("고블린 왕의 머리를 쳐서 토끼 굴에 넣었다 — 골프의 시작이었다.")
        .may_target(EnemyUnit).only(|u| u.hp <= 3, "체력 3 이하")
        .on_play(|c| if let Some(u) = c.target_unit() { c.destroy(u) }),
    spell("second_breakfast", "두 번째 아침", 1, Shire, Common)
        .text("아군 하수인 모두 +1/+1. 영웅의 체력을 2 회복합니다.")
        .flavor("\"두 번째 아침은 먹어 봤어?\"")
        .on_play(|c| { c.buff_all(c.allies(), 1, 1); c.heal_hero(2); }),
    spell("pipeweed", "긴골짜기 담뱃잎", 1, Shire, Common)
        .text("카드를 1장 뽑고 타락이 2 감소합니다.")
        .flavor("남둘레 최고의 잎.")
        .on_play(|c| { c.draw(1); c.cleanse(2); }),
    spell("hobbit_hole", "호빗 굴", 2, Shire, Rare)
        .text("아군 하수인 모두에게 은신을 부여합니다.")
        .flavor("땅속 굴에 호빗 하나가 살고 있었다.")
        .on_play(|c| c.give_all(c.allies(), Stealth)),
    spell("bywater_battle", "강변마을 전투", 3, Shire, Rare)
        .text("1/2 샤이어 호빗 셋을 소환하고 아군 호빗 모두 +1/+0.")
        .on_play(|c| { c.summon_n("hobbit_token", 3); c.buff_all(c.hobbits(), 1, 0); }),
    spell("scouring", "샤이어 소탕", 4, Shire, Epic)
        .text("아군 호빗 하나마다 무작위 적 하수인에게 2의 피해를 줍니다.")
        .flavor("호빗들은 스스로 고향을 되찾았다.")
        .on_play(|c| for _ in 0..c.hobbits().len() {
            let foes = c.foes();
            let t = c.pick(&foes).map(Ref::Unit);
            c.shoot(t, 2, Shot::Arrow)
        }),
    location("green_dragon", "초록용 여관", 2, 3, Shire, Common)
        .text("지형 (3턴). 내 턴 종료 시 1/2 샤이어 호빗을 소환합니다.")
        .flavor("강변마을 사람들이 모이는 곳.")
        .on_turn_end(|c| c.summon("hobbit_token")),
    location("brandy_hall", "브랜디 홀", 3, 2, Shire, Rare)
        .text("지형 (2턴). 내 턴 시작 시 아군 호빗 모두 +1/+1.")
        .on_turn_start(|c| c.buff_all(c.hobbits(), 1, 1)),
    unit("party_host", "잔치의 주인", 3, 2, 3, Shire, Rare).tribe(Hobbit).art("green_dragon").formation()
        .text("대열 — 등장: 양옆의 호빗 하나당 카드를 1장 뽑습니다.")
        .flavor("생일 잔치에는 이웃이 가까울수록 좋다.")
        .on_play(|c| {
            let hobbits = c.sides().into_iter().filter(|u| c.tribe(*u) == Some(Hobbit)).count();
            c.draw(hobbits)
        }),
    unit("hobbit_hedge", "울타리 너머 이웃", 1, 1, 2, Shire, Common).tribe(Hobbit).art("hobbit_hole").formation()
        .text("대열 — 등장: 두 하수인 사이에 놓으면 +1/+1을 얻습니다.")
        .flavor("울타리 사이로 소문은 금세 퍼진다.")
        .on_play(|c| if c.between() { c.buff_this(1, 1) }),
];
