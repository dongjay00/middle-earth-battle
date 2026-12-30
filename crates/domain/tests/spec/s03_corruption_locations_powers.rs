use crate::helpers::*;
use Keyword::*;

// ─── 타락 ───
#[test]
fn 타락이_10에_이르면_영웅이_8의_피해를_받고_0으로_돌아간다() {
    let mut t = arena();
    t.foe().corruption = 8;
    t.play("eye_of_sauron");
    assert_eq!((t.foe().corruption, t.foe().hero.hp), (0, 30 - CORRUPTION_DAMAGE));
}
#[test]
fn 넘치는_타락은_이월되지_않는다() {
    let mut t = arena();
    t.me().corruption = 9;
    t.play("one_ring");
    assert_eq!(t.me().corruption, 0);
}
#[test]
fn 타락_피해는_방어도로_흡수된다() {
    let mut t = arena();
    (t.foe().hero.armor, t.foe().corruption) = (5, 9);
    t.play("eye_of_sauron");
    assert_eq!((t.foe().hero.armor, t.foe().hero.hp), (0, 27));
}

// ─── 지형 ───
#[test]
fn 지형은_자기_턴이_끝날_때마다_1씩_줄어든다() {
    let mut t = arena();
    t.play("helms_deep");
    let mut left = vec![];
    for _ in 0..3 {
        left.push(t.me().location.unwrap().turns_left);
        t.rounds(1);
    }
    assert_eq!(left, [3, 2, 1]);
    assert!(t.me().location.is_none());
}
#[test]
fn 새_지형을_내면_기존_지형을_대체한다() {
    let mut t = arena();
    t.play("helms_deep");
    t.play("minas_tirith");
    assert_eq!(t.me().location.unwrap().card, CardId::of("minas_tirith"));
}
#[test]
fn 턴_종료_효과는_마지막_턴에도_발동한_뒤_지형이_사라진다() {
    let mut t = arena();
    t.play("helms_deep");
    t.me().location.as_mut().unwrap().turns_left = 1;
    t.end();
    assert_eq!(t.board(0), ["helm_defender"]);
    assert!(t.me().location.is_none());
}

// ─── 영웅 능력 ───
#[test]
fn 아라곤_왕의_손길은_아군_하나의_체력을_2_회복한다() {
    let mut t = arena();
    t.me().hero.hp = 25;
    assert!(!t.power_on(hero(1)));
    assert!(t.power_on(hero(0)));
    assert_eq!(t.me().hero.hp, 27);
}
#[test]
fn 갈라드리엘_로리엔의_축복은_가호를_준다() {
    let mut t = arena_of("galadriel");
    let u = t.put(0, "dunlending");
    t.power_on(on(u));
    assert!(t.get(u).has(Ward));
}
#[test]
fn 마술사왕_오크_소집은_2_2_약탈자를_소환한다() {
    let mut t = arena_of("witchking");
    t.power();
    assert_eq!(t.board(0), ["mordor_orc"]);
    assert_eq!((t.first(0).atk, t.first(0).hp), (2, 2));
}
#[test]
fn 사루만_용광로의_갑주는_방어도_2를_준다() {
    let mut t = arena_of("saruman");
    t.power();
    assert_eq!(t.me().hero.armor, 2);
}
#[test]
fn 빌보_반지_끼기는_은신을_주고_자신이_타락한다() {
    let mut t = arena_of("bilbo");
    let u = t.put(0, "dunlending");
    t.power_on(on(u));
    assert!(t.get(u).has(Stealth));
    assert_eq!((t.me().corruption, t.me().hope), (1, 9));
}
#[test]
fn 간달프_지팡이의_불꽃은_하수인에게_2_피해를_준다() {
    let mut t = arena_of("gandalf");
    let u = t.put(1, "uruk_warrior");
    t.power_on(on(u));
    assert_eq!(t.get(u).hp, 2);
}
#[test]
fn 프로도_골목쟁이네의_용기는_1장을_뽑고_자신이_타락한다() {
    let mut t = arena_of("frodo");
    t.power();
    assert_eq!((t.me().hand.len(), t.me().corruption), (1, 1));
}
#[test]
fn 세오덴_에오를의_후예여는_비용_3으로_로한_기병을_소환한다() {
    let mut t = arena_of("theoden");
    t.power();
    assert_eq!(t.board(0), ["rohan_rider_token"]);
    assert_eq!(t.me().hope, 7);
}
#[test]
fn 트롤_삼형제_양고기_굽기는_무작위_적에게_1_피해를_준다() {
    let mut t = arena_of("troll_william");
    t.power();
    assert_eq!(t.foe().hero.hp, 29);
}
#[test]
fn 고블린_대왕_고블린_떼는_고블린_둘을_소환한다() {
    let mut t = arena_of("great_goblin");
    t.power();
    assert_eq!(t.board(0), ["goblin", "goblin"]);
}
#[test]
fn 스마우그_용의_숨결은_모든_적에게_1_피해를_준다() {
    let mut t = arena_of("smaug");
    let (a, b) = (t.put(1, "dunlending"), t.put(1, "gondor_soldier"));
    t.power();
    assert_eq!((t.foe().hero.hp, t.get(a).hp, t.get(b).hp), (29, 2, 1));
}
#[test]
fn 나즈굴_검은_숨결은_적_타락을_2_올린다() {
    let mut t = arena_of("nazgul_lord");
    t.power();
    assert_eq!(t.foe().corruption, 2);
}
#[test]
fn 두린의_재앙_불꽃_채찍은_적_하수인에게_2_피해를_준다() {
    let mut t = arena_of("balrog");
    let u = t.put(1, "uruk_warrior");
    t.power_on(on(u));
    assert_eq!(t.get(u).hp, 2);
}
#[test]
fn 사우론의_입_거짓_증거는_적_타락을_1_올리고_1장을_뽑는다() {
    let mut t = arena_of("mouth");
    t.power();
    assert_eq!((t.foe().corruption, t.me().hand.len()), (1, 1));
}
#[test]
fn 대상이_필요한_능력은_대상_없이_쓸_수_없다() {
    let mut t = arena_of("galadriel");
    assert!(!t.power());
    assert_eq!(t.me().hope, 10);
}

// ─── 그 밖의 규칙 ───
#[test]
fn 절대반지는_쓰고_나면_손으로_돌아온다() {
    let mut t = arena();
    t.play("one_ring");
    assert_eq!(t.hand(0).iter().filter(|c| **c == "one_ring").count(), 1);
}
#[test]
fn 살아남은_하수인은_유언이_발동하지_않는다() {
    let mut t = arena();
    let (b, c) = (t.put(0, "boromir"), t.put(0, "crebain"));
    t.play("orodruin");
    assert!(t.dead(c));
    assert_eq!(t.stats(b), (5, 1));
}
#[test]
fn 유언은_죽은_하수인이_모두_제거된_뒤에_발동한다() {
    let mut t = arena();
    t.put_hp(0, "boromir", 1);
    let survivor = t.put(0, "olog_hai");
    t.play("orodruin");
    assert_eq!(t.stats(survivor), (8, 4));
}
