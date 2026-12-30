//! 곤도르 · 로한: 방패벽, 치유, 기병 돌격.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("gondor_soldier", "곤도르 보병", 1, 1, 2, Gondor, Common).tribe(Man).keywords(&[Guard])
        .text("방패벽")
        .flavor("백색 성수(聖樹)를 새긴 방패 아래 한 걸음도 물러서지 않는다."),
    unit("wall_archer", "성벽 궁수", 2, 2, 1, Gondor, Common).tribe(Man)
        .text("등장: 1의 피해를 줍니다.")
        .target(Enemy)
        .on_play(|c| c.shoot_target(1, Shot::Arrow)),
    unit("ithilien_ranger", "이실리엔 순찰자", 2, 2, 2, Gondor, Common).tribe(Man).keywords(&[Stealth])
        .text("은신")
        .flavor("녹색 망토를 두른 이들은 숲의 그림자처럼 움직였다."),
    unit("rohan_rider", "로한 기병", 3, 3, 2, Gondor, Common).tribe(Man).keywords(&[Charge])
        .text("돌격")
        .flavor("마크의 기사들은 바람보다 빠르게 초원을 가른다."),
    unit("tower_guard", "성채 수비대", 4, 3, 5, Gondor, Common).tribe(Man).keywords(&[Guard])
        .text("방패벽")
        .flavor("\"미나스 티리스는 무너지지 않는다.\""),
    unit("swan_knight", "돌 암로스의 기사", 5, 4, 5, Gondor, Rare).tribe(Man).keywords(&[Ward])
        .text("가호. 등장: 아군 하수인 하나에게 +1/+1.")
        .may_target(FriendlyUnit)
        .on_play(|c| c.buff_target(1, 1)),
    unit("eomer", "에오메르", 5, 5, 3, Gondor, Rare).title("마크의 원수").tribe(Man).keywords(&[Charge])
        .text("돌격. 등장: 다른 아군 기병마다 +1/+1.")
        .on_play(|c| {
            let riders = c.other_allies(|u| u.def().id.starts_with("rohan_rider") || matches!(u.def().id, "eowyn" | "theoden_card")).len() as i32;
            if riders > 0 { c.buff_this(riders, riders) }
        }),
    unit("faramir", "파라미르", 4, 3, 4, Gondor, Legendary).title("이실리엔의 대장").tribe(Man).keywords(&[Stealth])
        .text("은신. 등장: 카드를 1장 뽑습니다. 은신 상태인 다른 아군마다 1장 더 뽑습니다.")
        .flavor("\"나는 이 반지를 취하지 않겠소. 길가에 떨어져 있다 해도.\"")
        .on_play(|c| { let hidden = c.other_allies(|u| u.has(Stealth)).len(); c.draw(1 + hidden); }),
    unit("boromir", "보로미르", 5, 5, 5, Gondor, Legendary).title("곤도르의 장자").tribe(Man).keywords(&[Guard])
        .text("방패벽. 유언: 곤도르의 뿔나팔 — 아군 하수인 모두 +2/+1.")
        .flavor("\"내 형제여… 내 대장이여… 나의 왕이여.\"")
        .on_death(|c| { c.aoe(Aoe::Light); c.buff_all(c.allies(), 2, 1); }),
    unit("eowyn", "에오윈", 5, 4, 4, Gondor, Legendary).title("로한의 방패지기").tribe(Man).keywords(&[Rush])
        .text("기습. 등장: 공격력이 5 이상인 적 하수인 하나를 처치합니다.")
        .flavor("\"나는 살아 있는 사내가 아니다!\"")
        .may_target(EnemyUnit).only(|u| u.atk >= 5, "공격력 5 이상")
        .on_play(|c| if let Some(u) = c.target_unit() { c.slay(u, Shot::Light) }),
    unit("theoden_card", "세오덴", 7, 5, 6, Gondor, Legendary).title("마크의 왕").tribe(Man).keywords(&[Charge]).art("theoden")
        .text("돌격. 등장: 3/2 돌격 로한 기병 둘을 소환합니다.")
        .flavor("\"일어나라, 세오덴의 기사들이여! 창은 흔들리고 방패는 부서지리라!\"")
        .on_play(|c| c.summon_beside("rohan_rider_token")),
    spell("beacons", "곤도르의 봉화", 2, Gondor, Common)
        .text("카드를 2장 뽑습니다.")
        .flavor("\"봉화가 올랐다! 곤도르가 도움을 청한다!\"")
        .on_play(|c| c.draw(2)),
    spell("shield_wall", "방패 대형", 1, Gondor, Common)
        .text("아군 하수인 하나에게 +1/+2와 방패벽을 부여합니다.")
        .target(FriendlyUnit)
        .on_play(|c| { c.buff_target(1, 2); c.give_target(Guard); }),
    spell("athelas", "아셀라스", 2, Gondor, Common)
        .text("체력을 6 회복합니다. 카드를 1장 뽑습니다.")
        .flavor("\"왕의 손은 치유의 손이니, 그로써 진정한 왕을 알아보리라.\"")
        .target(Friendly)
        .on_play(|c| { if let Some(t) = c.target { c.heal(t, 6) } c.draw(1); }),
    spell("rohirrim_charge", "로히림의 돌격", 4, Gondor, Rare)
        .text("아군 하수인 모두 +1/+1. 이번 턴에 소환된 아군도 공격할 수 있습니다.")
        .flavor("해 뜰 녘, 에오를의 아들들이 언덕을 쏟아져 내려왔다.")
        .on_play(|c| { c.aoe(Aoe::Light); for u in c.allies() { c.buff(u, 1, 1); c.wake(u) } }),
    spell("army_of_dead", "사자(死者)의 군대", 7, Gondor, Epic)
        .text("3/2 돌격 맹세를 어긴 자 셋을 소환합니다.")
        .flavor("\"맹세를 지켜라, 그리하면 너희를 놓아 주리라.\"")
        .on_play(|c| { c.aoe(Aoe::Shadow); c.summon_n("oathbreaker", 3); }),
    location("helms_deep", "헬름 협곡", 3, 3, Gondor, Rare)
        .text("지형 (3턴). 내 턴 종료 시 1/2 방패벽 협곡 수비병을 소환합니다.")
        .flavor("나팔산성의 성벽은 아직 한 번도 함락된 적이 없었다.")
        .on_turn_end(|c| c.summon("helm_defender")),
    location("minas_tirith", "미나스 티리스", 5, 3, Gondor, Epic)
        .text("지형 (3턴). 내 턴 시작 시 영웅의 체력을 3 회복하고 아군 하수인 모두 +0/+1.")
        .flavor("일곱 겹 성벽 위, 백색 탑이 아침 햇살에 빛났다.")
        .on_turn_start(|c| { c.heal_hero(3); c.buff_all(c.allies(), 0, 1); }),
    unit("citadel_banner", "성채의 기수", 2, 1, 3, Gondor, Common).tribe(Man).art("minas_tirith").formation()
        .text("대열 — 등장: 양옆 하수인에게 +1/+1을 부여합니다.")
        .flavor("백색 나무의 깃발 아래로 모여라.")
        .on_play(|c| c.buff_all(c.sides(), 1, 1)),
    unit("eored_captain", "에오레드 대장", 4, 3, 4, Gondor, Rare).tribe(Man).art("rohirrim_charge").formation()
        .text("대열 — 등장: 두 하수인 사이에 놓으면 자신과 양옆 하수인이 +2/+0을 얻습니다.")
        .flavor("창을 흔들고 방패를 부숴라!")
        .on_play(|c| if c.between() { c.aoe(Aoe::Light); c.buff_this(2, 0); c.buff_all(c.sides(), 2, 0) }),
];
