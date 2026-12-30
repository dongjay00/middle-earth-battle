//! 영웅과 영웅 능력.

use super::prelude::*;

pub static HEROES: &[HeroDef] = &[
    HeroDef::new("aragorn", "아라곤", "두네다인의 족장", Gondor, 30, "hero_aragorn")
        .target(Friendly)
        .power("왕의 손길", 2, "체력을 2 회복합니다.", |c| if let Some(t) = c.target { c.heal(t, 2) }),
    HeroDef::new("galadriel", "갈라드리엘", "로리엔의 귀부인", Elves, 30, "hero_galadriel")
        .target(FriendlyUnit)
        .power("로리엔의 축복", 2, "아군 하수인 하나에게 가호를 부여합니다.", |c| c.give_target(Ward)),
    HeroDef::new("witchking", "앙마르의 마술사왕", "나즈굴의 군주", Mordor, 30, "hero_witchking")
        .power("오크 소집", 2, "2/2 모르도르 약탈자를 소환합니다.", |c| c.summon("mordor_orc")),
    HeroDef::new("saruman", "사루만", "오르상크의 주인", Isengard, 30, "hero_saruman")
        .power("용광로의 갑주", 2, "방어도를 2 얻습니다.", |c| c.armor(2)),
    HeroDef::new("bilbo", "빌보 배긴스", "골목쟁이네", Neutral, 25, "hero_bilbo")
        .target(FriendlyUnit)
        .power("반지 끼기", 1, "아군 하수인 하나에게 은신을 부여합니다. 타락 +1.", |c| { c.give_target(Stealth); c.corrupt_me(1); }),
    HeroDef::new("gandalf", "간달프", "회색의 순례자", Neutral, 30, "hero_gandalf")
        .target(AnyUnit)
        .power("지팡이의 불꽃", 2, "하수인 하나에게 2의 피해를 줍니다.", |c| c.shoot_target(2, Shot::Light)),
    HeroDef::new("frodo", "프로도 배긴스", "반지의 사자", Neutral, 26, "hero_frodo")
        .power("골목쟁이네의 용기", 1, "카드를 1장 뽑습니다. 타락 +1.", |c| { c.draw(1); c.corrupt_me(1); }),
    HeroDef::new("theoden", "세오덴", "마크의 왕", Gondor, 30, "hero_theoden")
        .power("에오를의 후예여!", 3, "3/2 돌격 로한 기병을 소환합니다.", |c| c.summon("rohan_rider_token")),
    HeroDef::new("troll_william", "트롤 삼형제", "윌리엄 · 버트 · 톰", Shadow, 30, "hero_troll_william")
        .power("양고기 굽기", 2, "무작위 적에게 1의 피해를 줍니다.", |c| { let t = c.random_enemy(); c.shoot(t, 1, Shot::Fire) }),
    HeroDef::new("great_goblin", "고블린 대왕", "안개산맥 아래의 왕", Shadow, 30, "hero_great_goblin")
        .power("고블린 떼", 2, "1/1 고블린 둘을 소환합니다.", |c| c.summon_n("goblin", 2)),
    HeroDef::new("smaug", "스마우그", "황금의 용", Shadow, 45, "hero_smaug")
        .power("용의 숨결", 2, "모든 적에게 1의 피해를 줍니다.", |c| { c.aoe(Aoe::Fire); c.hit_enemies(1); }),
    HeroDef::new("nazgul_lord", "나즈굴", "아홉 반지악령", Shadow, 30, "hero_nazgul_lord")
        .power("검은 숨결", 2, "적 영웅에게 타락 +2.", |c| c.corrupt(2)),
    HeroDef::new("balrog", "두린의 재앙", "모르고스의 발로그", Shadow, 45, "hero_balrog")
        .target(EnemyUnit)
        .power("불꽃 채찍", 2, "적 하수인 하나에게 2의 피해를 줍니다.", |c| c.shoot_target(2, Shot::Fire)),
    HeroDef::new("mouth", "사우론의 입", "바랏두르의 사자", Shadow, 35, "hero_mouth")
        .power("거짓 증거", 2, "적 영웅에게 타락 +1. 카드를 1장 뽑습니다.", |c| { c.corrupt(1); c.draw(1); }),
    HeroDef::new("dain", "다인 무쇠발", "철산의 군주", Dwarves, 30, "dain")
        .target(FriendlyUnit)
        .power("대장간 망치", 2, "아군 하수인 하나에게 +1/+1을 부여합니다.", |c| c.buff_target(1, 1)),
    HeroDef::new("thorin_hero", "소린 참나무방패", "산 아래의 왕", Dwarves, 30, "thorin")
        .power("왕의 부름", 2, "1/2 방패벽 에레보르 신병을 소환합니다.", |c| c.summon("dwarf_recruit")),
    HeroDef::new("sam_hero", "샘와이즈 감지", "골목쟁이네의 정원사", Shire, 30, "sam")
        .power("정원사의 손", 2, "1/2 샤이어 호빗을 소환합니다.", |c| c.summon("hobbit_token")),
    HeroDef::new("elrond_hero", "엘론드", "깊은골의 군주", Elves, 30, "elrond")
        .power("현자의 조언", 2, "카드를 1장 뽑습니다. 타락 +1.", |c| { c.draw(1); c.corrupt_me(1); }),
    HeroDef::new("ugluk_hero", "우글룩", "하얀 손의 사냥대장", Isengard, 30, "ugluk")
        .target(FriendlyUnit)
        .power("사냥 명령", 2, "아군 하수인 하나에게 +2/+0을 부여합니다.", |c| c.buff_target(2, 0)),
    HeroDef::new("boromir_hero", "보로미르", "곤도르의 장자", Gondor, 30, "boromir")
        .power("곤도르의 뿔나팔", 3, "아군 하수인 모두 +1/+0.", |c| { c.aoe(Aoe::Light); c.buff_all(c.allies(), 1, 0); }),
    HeroDef::new("treebeard_hero", "나무수염", "팡고른의 목자", Neutral, 35, "treebeard")
        .target(EnemyUnit)
        .power("엔트의 분노", 2, "적 하수인 하나에게 2의 피해를 줍니다.", |c| c.shoot_target(2, Shot::Fire)),
    HeroDef::new("spider_queen", "어둠숲 거미 여왕", "웅골란트의 후손", Shadow, 28, "mirkwood_spider")
        .target(EnemyUnit)
        .power("거미줄", 2, "적 하수인 하나를 기절시킵니다.", |c| c.stun_target()),
    HeroDef::new("bolg", "볼그", "북부의 고블린 왕", Shadow, 35, "goblin_warrior")
        .power("와르그 기병대", 2, "2/2 기습 와르그를 소환합니다.", |c| c.summon("warg")),
    HeroDef::new("barrow_wight", "고분악령", "고분구릉의 망령", Shadow, 26, "barrow_wight_card")
        .power("죽음의 노래", 2, "무작위 적 하수인 하나를 기절시키고 적 영웅에게 타락 +1.", |c| { let foes = c.foes(); if let Some(u) = c.pick(&foes) { c.stun(u) } c.corrupt(1); }),
    HeroDef::new("shelob_boss", "쉴로브", "키리스 웅골의 거미", Shadow, 36, "shelob")
        .target(EnemyUnit)
        .power("독침", 2, "적 하수인 하나에게 2의 피해를 줍니다.", |c| c.shoot_target(2, Shot::Shadow)),
    HeroDef::new("gollum_boss", "골룸", "반지에 사로잡힌 자", Shadow, 24, "gollum")
        .power("내 보물!", 2, "적 영웅에게 타락 +2.", |c| c.corrupt(2)),
];
