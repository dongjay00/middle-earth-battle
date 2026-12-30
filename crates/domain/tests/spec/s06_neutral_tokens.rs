use crate::helpers::*;
use Keyword::*;

// ─── 호빗 ───
#[test]
fn 샤이어_정원사는_영웅을_2_회복한다() {
    let mut t = arena();
    t.me().hero.hp = 25;
    t.play("shire_gardener");
    assert_eq!(t.me().hero.hp, 27);
}
#[test]
fn 메리아독은_적_하수인의_공격력을_2_줄인다() {
    let mut t = arena();
    let u = t.put(1, "olog_hai");
    t.play_on("merry", on(u));
    assert_eq!(t.get(u).atk, 4);
    assert!(has("merry", Stealth));
}
#[test]
fn 페레그린은_2장을_뽑고_자신이_2_타락한다() {
    let mut t = arena();
    t.play("pippin");
    assert_eq!((t.me().hand.len(), t.me().corruption), (2, 2));
}
#[test]
fn 골룸의_유언은_적_영웅에게_2_피해와_타락_1을_준다() {
    let mut t = arena();
    t.put(0, "gollum");
    t.play("orodruin");
    assert_eq!((t.foe().hero.hp, t.foe().corruption), (28, 1));
}
#[test]
fn 빌보는_상대_덱의_카드를_복사하고_상대_덱은_그대로다() {
    let mut t = arena();
    t.deck(1, &["boromir"]);
    t.play("bilbo_card");
    assert_eq!(t.hand(0), ["boromir"]);
    assert_eq!(t.foe().deck.len(), 1);
}
#[test]
fn 빌보는_상대_덱이_비었으면_아무것도_얻지_못한다() {
    let mut t = arena();
    t.deck(1, &[]);
    t.play("bilbo_card");
    assert!(t.hand(0).is_empty());
}
#[test]
fn 샘은_내_턴_종료_시_영웅을_2_회복하고_타락을_1_줄인다() {
    let mut t = arena();
    t.put(0, "sam");
    (t.me().hero.hp, t.me().corruption) = (20, 3);
    t.end();
    assert_eq!((t.me().hero.hp, t.me().corruption), (22, 2));
}
#[test]
fn 프로도는_손에_절대반지를_넣는다() {
    let mut t = arena();
    t.play("frodo_card");
    assert_eq!(t.hand(0), ["one_ring"]);
}
#[test]
fn 절대반지는_2장을_뽑고_아군을_숨기고_자신이_4_타락한다() {
    let mut t = arena();
    let (a, b) = (t.put(0, "dunlending"), t.put(0, "huorn"));
    t.play("one_ring");
    assert!(t.get(a).has(Stealth) && t.get(b).has(Stealth));
    assert_eq!(t.me().corruption, 4);
    assert_eq!(t.hand(0), [FILLER, FILLER, "one_ring"]);
}

// ─── 난쟁이와 그 밖의 자유민 ───
#[test]
fn 중립의_키워드_하수인() {
    assert!(has("erebor_guard", Guard) && has("huorn", Guard) && has("bill_pony", Guard));
    assert!(has("iron_hills", Rush) && has("eagle", Charge));
    assert_eq!((def("bill_pony").attack(), def("bill_pony").health()), (0, 4));
}
#[test]
fn 김리는_피해를_받고_살아남을_때마다_공격력이_1_오른다() {
    let mut t = arena();
    let (g, a, b) = (t.put(1, "gimli"), t.put(0, "orc_grunt"), t.put(0, "orc_grunt"));
    t.attack(a, on(g));
    t.attack(b, on(g));
    assert_eq!(t.stats(g), (5, 3));
}
#[test]
fn 가호로_막은_피해에는_김리의_효과가_발동하지_않는다() {
    let mut t = arena();
    let (g, a) = (t.put(1, "gimli"), t.put(0, "orc_grunt"));
    t.unit_mut(g).unwrap().keywords.add(Ward);
    t.attack(a, on(g));
    assert_eq!(t.get(g).atk, 3);
}
#[test]
fn 바르드는_손에_검은_화살을_넣는다() {
    let mut t = arena();
    t.play("bard");
    assert_eq!(t.hand(0), ["black_arrow"]);
}
#[test]
fn 검은_화살은_처치하고_용이면_적_영웅에게도_10_피해를_준다() {
    let mut t = arena();
    let troll = t.put(1, "olog_hai");
    t.play_on("black_arrow", on(troll));
    assert!(t.dead(troll));
    assert_eq!(t.foe().hero.hp, 30);
    let drake = t.put(1, "young_drake");
    t.play_on("black_arrow", on(drake));
    assert_eq!(t.foe().hero.hp, 20);
}
#[test]
fn 소린은_난쟁이_전사_둘을_소환한다() {
    let mut t = arena();
    t.play("thorin");
    assert_eq!(t.board(0), ["thorin", "dwarf_token", "dwarf_token"]);
}
#[test]
fn 베오른은_내_턴_종료_시_체력을_모두_회복한다() {
    let mut t = arena();
    let b = t.put_hp(0, "beorn", 1);
    t.end();
    assert_eq!(t.get(b).hp, 6);
}
#[test]
fn 과이히르는_다른_아군_하나를_손으로_되돌린다() {
    let mut t = arena();
    let u = t.put_hp(0, "dunlending", 1);
    t.play_on("gwaihir", on(u));
    assert_eq!((t.board(0), t.hand(0)), (vec!["gwaihir"], vec!["dunlending"]));
    assert!(t.ready(t.first(0).uid));
}
#[test]
fn 톰_봄바딜은_다른_모든_하수인을_기절시키고_타락을_없앤다() {
    let mut t = arena();
    let (a, b) = (t.put(0, "dunlending"), t.put(1, "dunlending"));
    t.me().corruption = 6;
    t.play("bombadil");
    assert!(t.get(a).stunned && t.get(b).stunned && !t.me().board[1].stunned);
    assert_eq!(t.me().corruption, 0);
}
#[test]
fn 나무수염은_적_지형을_파괴하고_서로_다른_적_둘에게_4_피해를_준다() {
    let mut t = arena();
    t.foe().location = Some(Location { uid: 7001, card: CardId::of("orthanc"), turns_left: 3 });
    for _ in 0..3 { t.put(1, "olog_hai"); }
    t.play("treebeard");
    assert!(t.foe().location.is_none());
    let mut hp: Vec<_> = t.foe().board.iter().map(|u| u.hp).collect();
    hp.sort();
    assert_eq!(hp, [3, 3, 7]);
}
#[test]
fn 회색의_간달프는_적을_처치하고_유언으로_백색의_간달프를_준다() {
    let mut t = arena();
    let foe = t.put(1, "olog_hai");
    t.play_on("gandalf_grey", on(foe));
    assert!(t.dead(foe));
    (t.me().board[0].hp, t.me().hope) = (1, 10);
    t.play("orodruin");
    assert_eq!(t.hand(0), ["white_gandalf"]);
}
#[test]
fn 백색의_간달프는_다른_아군에게_2_2를_주고_모두_회복시킨다() {
    let mut t = arena();
    let u = t.put_hp(0, "dunlending", 1);
    t.me().hero.hp = 10;
    t.play("white_gandalf");
    assert_eq!((t.stats(u), t.me().hero.hp), ((5, 5), 30));
    assert_eq!((t.me().board[1].atk, t.me().board[1].hp), (6, 8));
}
#[test]
fn 달리는_조랑말_여관은_3장_이상_낸_턴에만_1장을_뽑는다() {
    for (sparks, drawn) in [(2, 1), (0, 0)] {
        let mut t = arena();
        t.me().hero.hp = 20;
        t.play("prancing_pony");
        for _ in 0..sparks { t.play("hope_spark"); }
        t.end();
        assert_eq!((t.me().hero.hp, t.me().hand.len()), (22, drawn));
    }
}

// ─── 토큰 ───
#[test]
fn 토큰은_정해진_능력치를_갖고_덱에_넣을_수_없다() {
    for (id, atk, hp, kw) in [
        ("orc_grunt", 1, 1, &[][..]), ("goblin", 1, 1, &[]), ("rohan_rider_token", 3, 2, &[Charge]), ("oathbreaker", 3, 2, &[Charge]),
        ("helm_defender", 1, 2, &[Guard]), ("uruk_token", 3, 3, &[]), ("dwarf_token", 2, 3, &[]), ("white_gandalf", 6, 8, &[Ward]),
    ] {
        let c = def(id);
        assert_eq!((c.attack(), c.health(), c.keywords), (atk, hp, Keywords::of(kw)), "{id}");
        assert!(c.token && !c.collectible());
    }
}

// ─── 스토리 전용 적 ───
#[test]
fn 트롤_요리사는_무작위_적_하수인에게만_2_피해를_준다() {
    let mut t = arena();
    t.play("troll_cook");
    assert_eq!(t.foe().hero.hp, 30);
    let u = t.put(1, "dunlending");
    t.play("troll_cook");
    assert_eq!(t.get(u).hp, 1);
}
#[test]
fn 고블린_대장은_고블린을_소환한다() {
    let mut t = arena();
    t.play("goblin_captain");
    assert_eq!(t.board(0), ["goblin_captain", "goblin"]);
}
#[test]
fn 고블린_채찍잡이는_다른_아군_고블린의_공격력을_1_올린다() {
    let mut t = arena();
    let (g, o) = (t.put(0, "goblin"), t.put(0, "orc_grunt"));
    t.play("goblin_scribe");
    assert_eq!((t.get(g).atk, t.get(o).atk), (2, 1));
}
#[test]
fn 용의_보물더미는_내_턴_시작_시_방어도_4를_준다() {
    let mut t = arena();
    t.play("smaug_hoard");
    t.rounds(1);
    assert_eq!(t.me().hero.armor, 4);
}
#[test]
fn 불도마뱀은_용이며_무작위_적에게_1_피해를_준다() {
    let mut t = arena();
    t.play("young_drake");
    assert_eq!(t.foe().hero.hp, 29);
    assert_eq!(def("young_drake").tribe, Some(Tribe::Dragon));
}
#[test]
fn 우둔의_불꽃은_모든_적에게_2_피해를_준다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play("flame_of_udun");
    assert_eq!((t.get(u).hp, t.foe().hero.hp), (1, 28));
}
#[test]
fn 스토리_적의_능력치() {
    let line = |id| (def(id).attack(), def(id).health());
    assert_eq!((line("stone_troll"), line("moria_orc")), ((5, 6), (2, 2)));
    assert!(has("warg", Rush) && has("cave_troll", Guard) && has("ringwraith", Poison));
    assert_eq!(def("ringwraith").tribe, Some(Tribe::Wraith));
}
