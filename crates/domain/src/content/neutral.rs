//! 중립: 호빗, 난쟁이, 그 밖의 자유민.

use super::prelude::*;

pub static CARDS: &[CardDef] = &[
    unit("shire_gardener", "샤이어 정원사", 1, 1, 2, Neutral, Common).tribe(Hobbit)
        .text("등장: 영웅의 체력을 2 회복합니다.")
        .flavor("\"감자를 굽고, 끓이고, 으깨고, 스튜에 넣고!\"")
        .on_play(|c| c.heal_hero(2)),
    unit("bill_pony", "조랑말 빌", 1, 0, 4, Neutral, Common).tribe(Beast).keywords(&[Guard])
        .text("방패벽")
        .flavor("샘이 가장 아끼던 친구."),
    unit("merry", "메리아독", 2, 2, 2, Neutral, Rare).title("노루골의 메리").tribe(Hobbit).keywords(&[Stealth])
        .text("은신. 등장: 적 하수인 하나의 공격력 -2.")
        .flavor("고분구릉의 칼은 오직 그 적을 위해 벼려졌다.")
        .may_target(EnemyUnit)
        .on_play(|c| c.buff_target(-2, 0)),
    unit("pippin", "페레그린", 2, 2, 2, Neutral, Rare).title("툭 집안의 피핀").tribe(Hobbit)
        .text("등장: 카드를 2장 뽑습니다. 타락 +2.")
        .flavor("\"바보 같은 툭!\" — 간달프")
        .on_play(|c| { c.draw(2); c.corrupt_me(2); }),
    unit("gollum", "골룸", 2, 3, 1, Neutral, Legendary).title("스메아골").tribe(Hobbit).keywords(&[Stealth])
        .text("은신. 유언: 적 영웅에게 2의 피해, 타락 +1.")
        .flavor("\"내 보물… 내 소중한 보물…\"")
        .on_death(|c| { c.hit(Ref::Hero(c.foe()), 2); c.corrupt(1); }),
    unit("bilbo_card", "빌보 배긴스", 2, 2, 2, Neutral, Legendary).title("용감한 좀도둑").tribe(Hobbit).keywords(&[Stealth]).art("bilbo")
        .text("은신. 등장: 상대 덱의 무작위 카드 1장을 복사해 손에 넣습니다.")
        .flavor("\"뜻밖의 여정이었지.\"")
        .on_play(|c| c.copy_from_enemy_deck()),
    unit("sam", "샘와이즈 감지", 3, 2, 5, Neutral, Legendary).title("정원사").tribe(Hobbit).keywords(&[Guard])
        .text("방패벽. 내 턴 종료 시 영웅의 체력을 2 회복하고 타락이 1 감소합니다.")
        .flavor("\"반지를 대신 짊어질 순 없지만, 나리는 짊어질 수 있어요!\"")
        .on_turn_end(|c| { c.heal_hero(2); c.cleanse(1); }),
    unit("frodo_card", "프로도 배긴스", 3, 1, 5, Neutral, Legendary).title("반지의 사자").tribe(Hobbit).art("frodo")
        .text("등장: 손에 절대반지를 넣습니다.")
        .flavor("\"반지를 내가 가져가겠어요. 길은 모르지만.\"")
        .on_play(|c| c.hand("one_ring")),
    unit("erebor_guard", "에레보르 수호병", 3, 2, 4, Neutral, Common).tribe(Dwarf).keywords(&[Guard])
        .text("방패벽")
        .flavor("산 아래 왕국의 문을 지키는 자."),
    unit("iron_hills", "철산의 창병", 4, 4, 4, Neutral, Common).tribe(Dwarf).keywords(&[Rush])
        .text("기습")
        .flavor("다인의 군대가 동쪽 산맥에서 내려왔다."),
    unit("gimli", "김리", 4, 3, 5, Neutral, Legendary).title("글로인의 아들").tribe(Dwarf).keywords(&[Guard])
        .text("방패벽. 피해를 받을 때마다 공격력 +1.")
        .flavor("\"그리고 내 도끼도!\"")
        .on_damaged(|c| c.buff_this(1, 0)),
    unit("eagle", "안개산맥의 독수리", 4, 3, 3, Neutral, Common).tribe(Beast).keywords(&[Charge])
        .text("돌격"),
    unit("huorn", "후오른", 3, 2, 5, Neutral, Common).tribe(Ent).keywords(&[Guard])
        .text("방패벽")
        .flavor("하룻밤 새 숲이 골짜기를 메웠다."),
    unit("bard", "바르드", 4, 3, 3, Neutral, Legendary).title("호수마을의 궁수").tribe(Man)
        .text("등장: 손에 검은 화살을 넣습니다.")
        .on_play(|c| c.hand("black_arrow")),
    unit("thorin", "소린 참나무방패", 6, 5, 5, Neutral, Legendary).title("산 아래의 왕").tribe(Dwarf)
        .text("등장: 2/3 난쟁이 전사 둘을 소환합니다.")
        .flavor("\"황금보다 음식과 노래를 더 귀히 여긴다면, 세상은 더 즐거운 곳이 되리라.\"")
        .on_play(|c| c.summon_n("dwarf_token", 2)),
    unit("beorn", "베오른", 6, 6, 6, Neutral, Legendary).title("가죽바꾸는 자").tribe(Beast).keywords(&[Rush])
        .text("기습. 내 턴 종료 시 체력을 모두 회복합니다.")
        .on_turn_end(|c| if let Some(u) = c.this { c.heal(Ref::Unit(u), 99) }),
    unit("gwaihir", "과이히르", 6, 5, 5, Neutral, Legendary).title("바람의 왕").tribe(Beast).keywords(&[Charge])
        .text("돌격. 등장: 다른 아군 하수인 하나를 손으로 되돌립니다(구출).")
        .flavor("\"독수리들이 온다! 독수리들이 온다!\"")
        .may_target(FriendlyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() && c.this != Some(u) { c.bounce(u) }),
    unit("bombadil", "톰 봄바딜", 4, 3, 4, Neutral, Legendary).title("가장 나이 많은 자")
        .text("등장: 다른 모든 하수인을 기절시킵니다. 타락이 0이 됩니다.")
        .flavor("반지조차 그에게는 아무런 힘이 없었다.")
        .on_play(|c| { c.aoe(Aoe::Light); for u in c.everyone() { if c.this != Some(u) { c.stun(u) } } c.cleanse_all(); }),
    unit("treebeard", "나무수염", 8, 5, 9, Neutral, Legendary).title("팡고른").tribe(Ent).keywords(&[Guard])
        .text("방패벽. 등장: 적 지형을 파괴하고 무작위 적 하수인 둘에게 4의 피해를 줍니다.")
        .flavor("\"서두르지 말게나, 작은 친구들.\"")
        .on_play(|c| { c.raze(); for u in c.sample(c.foes(), 2) { c.shoot(Some(Ref::Unit(u)), 4, Shot::Fire) } }),
    unit("gandalf_grey", "간달프", 6, 4, 5, Neutral, Legendary).title("회색의 순례자").tribe(Wizard)
        .text("등장: 적 하수인 하나를 처치합니다. 유언: 손에 백색의 간달프를 넣습니다.")
        .flavor("\"너는 지나갈 수 없다!\"")
        .may_target(EnemyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() { c.slay(u, Shot::Light) })
        .on_death(|c| c.hand("white_gandalf")),
    location("prancing_pony", "달리는 조랑말 여관", 2, 2, Neutral, Common)
        .text("지형 (2턴). 내 턴 종료 시 이번 턴에 카드를 3장 이상 냈다면 카드를 1장 뽑습니다. 영웅의 체력을 2 회복합니다.")
        .flavor("브리의 여관에는 언제나 소문과 맥주가 넘쳤다.")
        .on_turn_end(|c| { if c.my().cards_played_this_turn >= 3 { c.draw(1) } c.heal_hero(2); }),
    unit("radagast", "라다가스트", 4, 3, 4, Neutral, Legendary).title("갈색의 마법사").tribe(Wizard)
        .text("등장: 1/1 돌격 숲새 둘을 소환합니다.")
        .flavor("새와 짐승의 친구.")
        .on_play(|c| c.summon_n("thrush", 2)),
    unit("old_willow", "버드나무 영감", 5, 2, 7, Neutral, Epic).tribe(Ent).keywords(&[Guard])
        .text("방패벽. 등장: 무작위 적 하수인 둘을 기절시킵니다.")
        .flavor("묵은숲의 심장, 잠든 듯 깨어 있는 나무.")
        .on_play(|c| { let two = c.sample(c.foes(), 2); c.stun_all(two) }),
    unit("dunedain", "두네다인 순찰자", 3, 3, 2, Neutral, Common).tribe(Man).keywords(&[Stealth])
        .text("은신")
        .flavor("북부의 이름 없는 수호자들."),
    unit("ent_watcher", "엔트 파수꾼", 5, 3, 7, Neutral, Common).tribe(Ent).keywords(&[Guard])
        .text("방패벽"),
    unit("esgaroth_bowman", "호수마을 궁수", 3, 2, 3, Neutral, Common).tribe(Man)
        .text("등장: 적 하수인 하나에게 2의 피해를 줍니다.")
        .may_target(EnemyUnit)
        .on_play(|c| c.shoot_target(2, Shot::Arrow)),
    spell("palantir", "팔란티르", 1, Neutral, Rare)
        .text("카드를 2장 뽑습니다. 타락 +3.")
        .flavor("보는 자는 보여진다.")
        .on_play(|c| { c.draw(2); c.corrupt_me(3); }),
    spell("fellowship", "원정대의 결성", 5, Neutral, Epic)
        .text("아군 하수인 모두 +1/+1. 아군의 종족이 3가지 이상이면 대신 +2/+2.")
        .flavor("아홉 걸음이 하나가 되었다.")
        .on_play(|c| {
            let mut kinds: Vec<_> = c.allies().into_iter().filter_map(|u| c.tribe(u)).collect();
            kinds.sort_by_key(|t| *t as u8);
            kinds.dedup();
            let n = if kinds.len() >= 3 { 2 } else { 1 };
            c.aoe(Aoe::Light);
            c.buff_all(c.allies(), n, n);
        }),
    spell("barrow_blade", "고분구릉의 칼", 2, Neutral, Rare)
        .text("아군 하수인 하나에게 +3/+0. 대상이 호빗이면 기습도 부여합니다.")
        .flavor("오래전 앙마르와 싸우던 이들이 벼린 칼.")
        .target(FriendlyUnit)
        .on_play(|c| if let Some(u) = c.target_unit() {
            c.buff(u, 3, 0);
            if c.tribe(u) == Some(Hobbit) { c.give(u, Rush) }
        }),
    unit("border_ranger", "변경의 순찰자", 2, 2, 3, Neutral, Common).tribe(Man).art("dunedain").formation()
        .text("대열 — 등장: 맨 끝에 놓으면 은신을 얻습니다.")
        .flavor("경계의 그늘에서 그들은 말없이 지켜본다.")
        .on_play(|c| if c.sides().len() < 2 { c.give_this(Stealth) }),
];
