//! 에레보르 (난쟁이): 방패벽, 분노, 발굴.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("dwarf_miner", "갱도 광부", 2, 2, 2, Dwarves, Common).tribe(Dwarf)
        .text("등장: 발굴 — 덱에서 비용이 가장 높은 카드를 뽑습니다.")
        .flavor("\"더 깊이, 더 깊이! 산의 심장까지!\"")
        .on_play(|c| c.excavate()),
    unit("erebor_shield", "에레보르 방패병", 2, 1, 4, Dwarves, Common).tribe(Dwarf).keywords(&[Guard])
        .text("방패벽")
        .flavor("방패와 방패가 맞물리면 산이 된다."),
    unit("iron_axe", "철산 도끼병", 3, 2, 4, Dwarves, Common).tribe(Dwarf)
        .text("피해를 받을 때마다 공격력 +1.")
        .on_damaged(|c| c.buff_this(1, 0)),
    unit("blue_smith", "청색산맥 대장장이", 3, 2, 3, Dwarves, Common).tribe(Dwarf)
        .text("등장: 아군 하수인 하나에게 +1/+2.")
        .may_target(FriendlyUnit)
        .on_play(|c| c.buff_target(1, 2)),
    unit("durin_veteran", "두린 일족 고참병", 4, 4, 5, Dwarves, Common).tribe(Dwarf).keywords(&[Guard])
        .text("방패벽")
        .flavor("아자눌비자르의 전투를 기억하는 자."),
    unit("balin", "발린", 4, 3, 5, Dwarves, Legendary).title("푼딘의 아들").tribe(Dwarf)
        .text("등장: 다른 아군 난쟁이 모두 +1/+1.")
        .flavor("\"모리아를 되찾으리라.\"")
        .on_play(|c| c.buff_all(c.other_allies(|u| u.tribe() == Some(Dwarf)), 1, 1)),
    unit("dwalin", "드왈린", 5, 5, 4, Dwarves, Rare).title("소린의 오른팔").tribe(Dwarf).keywords(&[Rush])
        .text("기습. 피해를 받을 때마다 공격력 +1.")
        .on_damaged(|c| c.buff_this(1, 0)),
    unit("fili", "필리", 3, 2, 2, Dwarves, Rare).title("킬리의 형").tribe(Dwarf)
        .text("등장: 2/2 기습 킬리를 소환합니다.")
        .flavor("형제는 끝까지 소린의 곁을 지켰다.")
        .on_play(|c| c.summon("kili")),
    unit("dain_card", "다인 무쇠발", 6, 5, 6, Dwarves, Legendary).title("철산의 군주").tribe(Dwarf).keywords(&[Rush]).art("dain")
        .text("기습. 등장: 방어도를 5 얻습니다.")
        .flavor("\"꺼져라, 이 오크 놈들아!\"")
        .on_play(|c| c.armor(5)),
    unit("boar_rider", "멧돼지 기병", 5, 4, 4, Dwarves, Common).tribe(Dwarf).keywords(&[Charge])
        .text("돌격")
        .flavor("철산의 멧돼지는 말보다 거칠다."),
    unit("roac", "큰까마귀 로악", 2, 1, 1, Dwarves, Rare).tribe(Beast)
        .text("등장: 카드를 1장 뽑습니다.")
        .flavor("까마귀 언덕의 늙은 전령.")
        .on_play(|c| c.draw(1)),
    spell("arkenstone", "아르켄스톤", 3, Dwarves, Epic)
        .text("카드를 1장 뽑고 아군 하수인 모두 +1/+1. 타락 +3.")
        .flavor("산의 심장 — 용의 병을 부르는 보석.")
        .on_play(|c| { c.draw(1); c.aoe(Aoe::Light); c.buff_all(c.allies(), 1, 1); c.corrupt_me(3); }),
    spell("mithril", "미스릴 갑옷", 2, Dwarves, Rare)
        .text("아군 하수인 하나에게 +0/+3과 가호를 부여합니다.")
        .flavor("샤이어 전체보다도 값진 갑옷.")
        .target(FriendlyUnit)
        .on_play(|c| { c.buff_target(0, 3); c.give_target(Ward); }),
    spell("dwarf_song", "산 아래의 노래", 1, Dwarves, Common)
        .text("카드를 1장 뽑고 방어도를 2 얻습니다.")
        .flavor("\"안개 낀 산맥 너머 멀리…\"")
        .on_play(|c| { c.draw(1); c.armor(2); }),
    spell("axe_throw", "도끼 투척", 1, Dwarves, Common)
        .text("하수인 하나에게 2의 피해를 줍니다.")
        .target(AnyUnit)
        .on_play(|c| c.shoot_target(2, Shot::Arrow)),
    location("erebor_hall", "에레보르의 대전당", 4, 3, Dwarves, Epic)
        .text("지형 (3턴). 내 턴 종료 시 아군 하수인 모두 +0/+1, 방어도를 2 얻습니다.")
        .flavor("산 아래 왕의 옥좌가 다시 빛났다.")
        .on_turn_end(|c| { c.buff_all(c.allies(), 0, 1); c.armor(2); }),
    location("deep_mines", "깊은 광산", 3, 2, Dwarves, Rare)
        .text("지형 (2턴). 내 턴 시작 시 발굴합니다.")
        .on_turn_start(|c| c.excavate()),
    unit("shield_brothers", "에레보르 방패 형제", 3, 2, 4, Dwarves, Common).tribe(Dwarf).art("erebor_guard").formation()
        .text("대열 — 등장: 양옆 하수인에게 방패벽을 부여합니다.")
        .flavor("형제의 방패는 곧 내 방패다.")
        .on_play(|c| c.give_all(c.sides(), Guard)),
    unit("khazad_drummer", "카잣둠의 북잡이", 2, 1, 3, Dwarves, Rare).tribe(Dwarf).art("dwarf_song").formation()
        .text("대열 — 내 턴 종료 시: 양옆 하수인에게 +1/+0을 부여합니다.")
        .flavor("깊은 곳에서 북소리가 울린다. 둥, 둥.")
        .on_turn_end(|c| c.buff_all(c.sides(), 1, 0)),
];
