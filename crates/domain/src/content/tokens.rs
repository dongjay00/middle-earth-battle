//! 다른 카드가 만들어 내는 카드.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    spell("hope_spark", "희망의 불씨", 0, Neutral, Common).token()
        .text("이번 턴에만 희망을 1 얻습니다.")
        .flavor("\"어둠 속에서도 작은 불씨 하나가 길을 밝힌다.\"")
        .on_play(|c| c.my().hope += 1),
    unit("orc_grunt", "모르도르 오크", 1, 1, 1, Mordor, Common).tribe(Orc).token(),
    unit("goblin", "고블린", 1, 1, 1, Shadow, Common).tribe(Goblin).token(),
    unit("rohan_rider_token", "로한 기병", 3, 3, 2, Gondor, Common).tribe(Man).keywords(&[Charge]).art("rohan_rider").token()
        .text("돌격"),
    unit("oathbreaker", "맹세를 어긴 자", 3, 3, 2, Gondor, Common).tribe(Spirit).keywords(&[Charge]).token()
        .text("돌격"),
    unit("helm_defender", "협곡 수비병", 1, 1, 2, Gondor, Common).tribe(Man).keywords(&[Guard]).art("gondor_soldier").token()
        .text("방패벽"),
    unit("uruk_token", "우루크하이", 3, 3, 3, Isengard, Common).tribe(Uruk).art("uruk_warrior").token(),
    unit("dwarf_token", "난쟁이 전사", 2, 2, 3, Neutral, Common).tribe(Dwarf).art("erebor_guard").token(),
    spell("one_ring", "절대반지", 1, Neutral, Legendary).token().returns_to_hand().ai_bias(-3.0)
        .text("카드를 2장 뽑고 아군 하수인 모두에게 은신을 부여합니다. 타락 +4. 사용 후 손으로 돌아옵니다.")
        .flavor("하나의 반지는 모든 반지를 지배하고…")
        .on_play(|c| { c.draw(2); c.give_all(c.allies(), Stealth); c.corrupt_me(4); }),
    spell("black_arrow", "검은 화살", 3, Neutral, Legendary).token()
        .text("하수인 하나를 처치합니다. 대상이 용이라면 적 영웅에게도 10의 피해를 줍니다.")
        .flavor("\"검은 화살이여! 언제나 돌아왔던 너를 아껴 두었노라.\"")
        .target(AnyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() {
            let dragon = c.tribe(u) == Some(Dragon);
            c.slay(u, Shot::Arrow);
            if dragon { c.hit(Ref::Hero(c.foe()), 10) }
        }),
    unit("white_gandalf", "간달프", 8, 6, 8, Neutral, Legendary).title("백색의 기사").tribe(Wizard).keywords(&[Ward]).token()
        .text("가호. 등장: 다른 아군 하수인 모두 +2/+2 그리고 모든 아군의 체력을 전부 회복합니다.")
        .flavor("\"나는 회색의 간달프가 아니다. 이제 나는 백색의 간달프다.\"")
        .on_play(|c| {
            c.aoe(Aoe::Light);
            for u in c.other_allies(|_| true) { c.buff(u, 2, 2); c.heal(Ref::Unit(u), 99) }
            c.heal_hero(99);
        }),
    unit("dwarf_recruit", "에레보르 신병", 1, 1, 2, Dwarves, Common).tribe(Dwarf).keywords(&[Guard]).art("erebor_shield").token()
        .text("방패벽"),
    unit("kili", "킬리", 2, 2, 2, Dwarves, Rare).tribe(Dwarf).keywords(&[Rush]).art("fili").token()
        .text("기습"),
    unit("hobbit_token", "샤이어 호빗", 1, 1, 2, Shire, Common).tribe(Hobbit).art("shire_gardener").token(),
    unit("maggot_dog", "매곳네 사냥개", 1, 2, 1, Shire, Common).tribe(Beast).keywords(&[Rush]).token()
        .text("기습"),
    unit("thrush", "숲새", 1, 1, 1, Neutral, Common).tribe(Beast).keywords(&[Charge]).token()
        .text("돌격"),
    unit("ent_token", "엔트", 5, 4, 6, Neutral, Common).tribe(Ent).keywords(&[Guard]).art("ent_watcher").token()
        .text("방패벽"),
    unit("spiderling", "새끼 거미", 1, 1, 1, Shadow, Common).tribe(Spider).keywords(&[Poison]).art("mirkwood_spider").token()
        .text("모르굴 독"),
];
