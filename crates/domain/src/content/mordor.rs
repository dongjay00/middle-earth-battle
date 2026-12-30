//! 모르도르: 물량, 독, 타락.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("mordor_orc", "모르도르 약탈자", 1, 2, 2, Mordor, Common).tribe(Orc)
        .flavor("\"고기다! 오늘 밤엔 고기를 먹는다!\""),
    unit("morannon_guard", "모란논 경비대", 2, 2, 3, Mordor, Common).tribe(Orc).keywords(&[Guard])
        .text("방패벽")
        .flavor("검은 문은 결코 잠들지 않는다."),
    unit("gorbag", "고르바그", 3, 3, 2, Mordor, Rare).title("미나스 모르굴의 대장").tribe(Orc)
        .text("등장: 1/1 모르도르 오크 둘을 소환합니다.")
        .on_play(|c| c.summon_n("orc_grunt", 2)),
    unit("haradrim_archer", "하라드림 궁수", 3, 2, 2, Mordor, Common).tribe(Man)
        .text("등장: 2의 피해를 줍니다.")
        .target(Enemy)
        .on_play(|c| c.shoot_target(2, Shot::Arrow)),
    unit("easterling", "동부인 창병", 3, 3, 5, Mordor, Common).tribe(Man)
        .flavor("금빛 비늘 갑옷의 창병들이 동쪽에서 몰려왔다."),
    unit("shagrat", "샤그라트", 4, 4, 4, Mordor, Rare).title("키리스 웅골의 대장").tribe(Orc)
        .text("등장: 다른 아군 오크 모두 +1/+1.")
        .on_play(|c| c.buff_all(c.other_allies(|u| u.tribe() == Some(Orc)), 1, 1)),
    unit("nazgul", "나즈굴", 3, 2, 3, Mordor, Epic).tribe(Wraith).keywords(&[Poison])
        .text("모르굴 독. 등장: 적 영웅에게 타락 +1.")
        .flavor("아홉 명의 인간 왕, 죽음을 피하려다 그림자가 되었다.")
        .on_play(|c| c.corrupt(1)),
    unit("olog_hai", "올로그하이", 5, 6, 7, Mordor, Common).tribe(Troll)
        .flavor("햇빛도 두려워하지 않는 사우론의 트롤."),
    unit("mumak", "무마킬", 6, 6, 9, Mordor, Epic).tribe(Beast).keywords(&[Guard])
        .text("방패벽. 등장: 모든 적 하수인에게 1의 피해를 줍니다.")
        .flavor("회색 산처럼 거대한 짐승이 남쪽에서 다가왔다.")
        .on_play(|c| { c.aoe(Aoe::Quake); c.hit_all(c.foes(), 1); }),
    unit("gothmog", "고스모그", 6, 5, 5, Mordor, Legendary).title("모르굴의 부관").tribe(Orc)
        .text("내 턴 종료 시 2/2 모르도르 약탈자를 소환합니다.")
        .on_turn_end(|c| c.summon("mordor_orc")),
    unit("shelob", "쉴로브", 6, 4, 7, Mordor, Legendary).title("거대한 거미").tribe(Beast).keywords(&[Poison])
        .text("모르굴 독. 등장: 적 하수인 하나를 기절시킵니다.")
        .flavor("웅골란트의 마지막 자식, 빛을 삼키는 어둠.")
        .may_target(EnemyUnit)
        .on_play(|c| c.stun_target()),
    unit("mouth_card", "사우론의 입", 5, 4, 5, Mordor, Legendary).tribe(Man).art("mouth")
        .text("등장: 상대가 무작위 카드 1장을 버립니다. 적 영웅에게 타락 +2.")
        .flavor("그는 제 이름조차 잊었다.")
        .on_play(|c| { c.discard(); c.corrupt(2); }),
    spell("eye_of_sauron", "사우론의 눈", 2, Mordor, Common)
        .text("적 영웅에게 타락 +2. 카드를 1장 뽑습니다.")
        .flavor("불꽃에 휩싸인, 눈꺼풀 없는 눈.")
        .on_play(|c| { c.corrupt(2); c.draw(1); }),
    spell("morgul_blade", "모르굴 칼날", 4, Mordor, Rare)
        .text("적 하수인 하나를 처치합니다. 적 영웅에게 타락 +1.")
        .flavor("부러진 칼끝은 심장을 향해 파고든다.")
        .target(EnemyUnit)
        .on_play(|c| { if let Some(u) = c.target_unit() { c.slay(u, Shot::Shadow) } c.corrupt(1); }),
    spell("muster", "어둠의 징집", 2, Mordor, Common)
        .text("1/1 모르도르 오크 셋을 소환합니다.")
        .on_play(|c| c.summon_n("orc_grunt", 3)),
    spell("grond", "그론드", 5, Mordor, Epic)
        .text("5의 피해를 줍니다. 적 지형을 파괴합니다.")
        .flavor("\"그론드! 그론드!\" 지하의 망치가 성문을 두드렸다.")
        .target(Enemy)
        .on_play(|c| { c.shoot_target(5, Shot::Fire); c.raze(); }),
    spell("orodruin", "오로드루인의 분화", 6, Mordor, Epic)
        .text("모든 하수인에게 4의 피해를 줍니다.")
        .flavor("운명의 산이 불을 토해 냈다.")
        .on_play(|c| { c.aoe(Aoe::Fire); c.hit_all(c.everyone(), 4); }),
    location("barad_dur", "바랏두르", 5, 3, Mordor, Epic)
        .text("지형 (3턴). 내 턴 시작 시 2/2 모르도르 약탈자를 소환하고 적 영웅에게 타락 +1.")
        .flavor("암흑의 탑은 반지의 힘으로 세워졌다.")
        .on_turn_start(|c| { c.summon("mordor_orc"); c.corrupt(1); }),
    location("minas_morgul", "미나스 모르굴", 3, 2, Mordor, Rare)
        .text("지형 (2턴). 내 턴 종료 시 무작위 적에게 2의 피해를 줍니다.")
        .flavor("창백한 빛을 내뿜는 마술의 탑.")
        .on_turn_end(|c| { let t = c.random_enemy(); c.shoot(t, 2, Shot::Shadow) }),
    unit("slave_driver", "모르도르 노예 감독", 2, 2, 3, Mordor, Common).tribe(Orc).art("muster").formation()
        .text("대열 — 등장: 양옆 하수인에게 1의 피해를 주고 +2/+0을 부여합니다.")
        .flavor("채찍 소리가 그치면 걸음도 그친다.")
        .on_play(|c| for u in c.sides() {
            c.hit_from_this(u, 1);
            if c.unit(u).is_some_and(|u| u.hp > 0) { c.buff(u, 2, 0) }
        }),
    unit("ungol_watcher", "키리스 웅골의 감시자", 3, 1, 5, Mordor, Rare).art("minas_morgul").formation()
        .text("대열 — 유언: 이 하수인이 있던 자리의 양옆 하수인에게 +2/+2를 부여합니다.")
        .flavor("세 얼굴의 돌기둥이 문을 지킨다.")
        .on_death(|c| c.buff_all(c.former_sides(), 2, 2)),
];
