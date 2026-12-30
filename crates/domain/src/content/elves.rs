//! 요정: 가호, 주문, 원거리.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("lorien_sentry", "로리엔 파수꾼", 1, 1, 1, Elves, Common).tribe(Elf).keywords(&[Ward])
        .text("가호")
        .flavor("말로른 나무 위 탈란에서 지켜보는 눈."),
    unit("galadhrim_archer", "갈라드림 궁수", 2, 2, 1, Elves, Common).tribe(Elf)
        .text("등장: 1의 피해를 줍니다.")
        .target(Enemy)
        .on_play(|c| c.shoot_target(1, Shot::Arrow)),
    unit("mirkwood_scout", "어둠숲 정찰병", 3, 3, 2, Elves, Common).tribe(Elf).keywords(&[Stealth])
        .text("은신. 유언: 카드를 1장 뽑습니다.")
        .on_death(|c| c.draw(1)),
    unit("rivendell_loremaster", "깊은골 학자", 4, 2, 4, Elves, Common).tribe(Elf)
        .text("내 턴 종료 시 카드를 1장 뽑습니다. 타락 +1.")
        .on_turn_end(|c| { c.draw(1); c.corrupt_me(1); }),
    unit("haldir", "할디르", 4, 2, 4, Elves, Rare).title("로리엔의 경계 수비대장").tribe(Elf).keywords(&[Guard, Ward])
        .text("방패벽. 가호."),
    unit("legolas", "레골라스", 4, 3, 3, Elves, Legendary).title("어둠숲의 왕자").tribe(Elf)
        .text("내 턴 종료 시 무작위 적에게 1의 피해를 두 번 줍니다.")
        .flavor("\"그대의 활은 내 곁에 있다.\"")
        .on_turn_end(|c| for _ in 0..2 { let t = c.random_enemy(); c.shoot(t, 1, Shot::Arrow) }),
    unit("arwen", "아르웬", 4, 3, 4, Elves, Legendary).title("저녁별").tribe(Elf)
        .text("등장: 아군 하수인 하나에게 +2/+2와 가호를 부여합니다.")
        .flavor("\"나는 그대와 함께 필멸의 운명을 택하겠어요.\"")
        .may_target(FriendlyUnit)
        .on_play(|c| { c.buff_target(2, 2); c.give_target(Ward); }),
    unit("glorfindel", "글로르핀델", 6, 5, 5, Elves, Legendary).title("황금 꽃의 군주").tribe(Elf).keywords(&[Ward])
        .text("가호. 등장: 적 하수인 하나에게 4의 피해를 줍니다.")
        .flavor("발로그를 쓰러뜨리고 만도스의 전당에서 돌아온 자.")
        .may_target(EnemyUnit)
        .on_play(|c| c.shoot_target(4, Shot::Light)),
    unit("elrond", "엘론드", 7, 5, 7, Elves, Legendary).title("깊은골의 군주").tribe(Elf)
        .text("등장: 카드를 2장 뽑고 영웅의 체력을 5 회복합니다. 타락을 0으로 만듭니다.")
        .flavor("\"이 반지는 파괴되어야 하오.\"")
        .on_play(|c| { c.draw(2); c.heal_hero(5); c.cleanse_all(); }),
    spell("elbereth", "엘베레스여!", 2, Elves, Common)
        .text("하수인 하나에게 3의 피해를 줍니다. 대상이 망령이라면 처치합니다.")
        .flavor("\"오 엘베레스 길소니엘!\"")
        .target(AnyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() {
            c.shoot_target(3, Shot::Light);
            if c.tribe(u) == Some(Wraith) { c.destroy(u) }
        }),
    spell("bruinen_flood", "브루이넨의 홍수", 6, Elves, Epic)
        .text("모든 적 하수인에게 3의 피해를 줍니다.")
        .flavor("강물이 흰 말의 형상이 되어 검은 기사들을 휩쓸었다.")
        .on_play(|c| { c.aoe(Aoe::Flood); c.hit_all(c.foes(), 3); }),
    spell("mirror", "갈라드리엘의 거울", 3, Elves, Rare)
        .text("카드를 2장 뽑습니다. 그중 주문 카드의 비용이 1 감소합니다.")
        .flavor("\"거울은 많은 것을 보여 주지요. 있었던 일, 지금의 일, 그리고 아직 오지 않은 일까지.\"")
        .on_play(|c| {
            let before = c.my().hand.len();
            c.draw(2);
            for h in c.my().hand.iter_mut().skip(before).filter(|h| h.card.def().is_spell()) { h.cost_mod -= 1 }
        }),
    spell("lembas", "렘바스", 1, Elves, Common)
        .text("아군 하수인 하나에게 +1/+2를 부여합니다.")
        .flavor("한 입이면 장정 하나가 하루 종일 걸을 수 있다.")
        .target(FriendlyUnit)
        .on_play(|c| c.buff_target(1, 2)),
    spell("elven_cloak", "요정 망토", 1, Elves, Common)
        .text("아군 하수인 하나에게 은신을 부여합니다. 카드를 1장 뽑습니다.")
        .target(FriendlyUnit)
        .on_play(|c| { c.give_target(Stealth); c.draw(1); }),
    spell("grey_havens", "회색 항구로", 2, Elves, Rare)
        .text("하수인 하나를 소유자의 손으로 되돌립니다.")
        .flavor("하얀 배는 서쪽 바다 너머로 떠났다.")
        .target(AnyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() { c.bounce(u) }),
    location("lothlorien", "로슬로리엔", 4, 3, Elves, Epic)
        .text("지형 (3턴). 내 턴 종료 시 모든 아군의 체력을 2 회복하고, 무작위 아군 하수인 하나에게 가호를 부여합니다.")
        .flavor("황금빛 숲에는 시간조차 조용히 흘렀다.")
        .on_turn_end(|c| {
            c.heal_hero(2);
            c.heal_units(c.allies(), 2);
            let bare: Vec<_> = c.allies().into_iter().filter(|u| c.unit(*u).is_some_and(|u| !u.has(Ward))).collect();
            if let Some(u) = c.pick(&bare) { c.give(u, Ward) }
        }),
    location("rivendell", "깊은골", 3, 2, Elves, Rare)
        .text("지형 (2턴). 내 턴 시작 시 카드를 1장 뽑고 타락이 2 감소합니다.")
        .flavor("\"안개산맥 서쪽 마지막 친근한 집.\"")
        .on_turn_start(|c| { c.draw(1); c.cleanse(2); }),
    unit("galadhrim_line", "갈라드림 대열", 3, 2, 4, Elves, Common).tribe(Elf).art("lothlorien").formation()
        .text("대열 — 내 턴 종료 시: 양옆 하수인의 체력을 2 회복합니다.")
        .flavor("나무들 사이로 은빛 창끝이 늘어섰다.")
        .on_turn_end(|c| c.heal_units(c.sides(), 2)),
    unit("elrond_twins", "엘라단과 엘로히르", 4, 3, 4, Elves, Epic).tribe(Elf).art("rivendell").formation()
        .text("대열 — 등장: 양옆 하수인에게 가호를 부여합니다.")
        .flavor("엘론드의 두 아들은 늘 나란히 말을 달렸다.")
        .on_play(|c| c.give_all(c.sides(), Ward)),
];
