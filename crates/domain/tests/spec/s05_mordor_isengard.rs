use crate::helpers::*;
use Keyword::*;

fn line(id: &str) -> (i32, i32, i32) { (def(id).cost, def(id).attack(), def(id).health()) }

// ─── 모르도르 ───
#[test]
fn 모르도르의_기본_하수인() {
    assert_eq!(line("mordor_orc"), (1, 2, 2));
    assert_eq!((line("easterling"), line("olog_hai")), ((3, 3, 5), (5, 6, 7)));
    assert!(def("easterling").text.is_empty() && def("olog_hai").text.is_empty());
    assert!(has("morannon_guard", Guard));
}
#[test]
fn 고르바그는_오크_둘을_소환한다() {
    let mut t = arena();
    t.play("gorbag");
    assert_eq!(t.board(0), ["gorbag", "orc_grunt", "orc_grunt"]);
}
#[test]
fn 하라드림_궁수는_적에게_2_피해를_준다() {
    let mut t = arena();
    t.play_on("haradrim_archer", hero(1));
    assert_eq!(t.foe().hero.hp, 28);
}
#[test]
fn 샤그라트는_다른_아군_오크에게만_1_1을_준다() {
    let mut t = arena();
    let (o, m, man) = (t.put(0, "orc_grunt"), t.put(0, "mordor_orc"), t.put(0, "easterling"));
    t.play("shagrat");
    let me = t.me().board[3].uid;
    assert_eq!([o, m, man, me].map(|u| t.stats(u)), [(2, 2), (3, 3), (3, 5), (4, 4)]);
}
#[test]
fn 나즈굴은_모르굴_독을_갖고_적_타락을_1_올린다() {
    let mut t = arena();
    t.play("nazgul");
    assert_eq!(t.foe().corruption, 1);
    assert!(t.first(0).has(Poison));
}
#[test]
fn 무마킬은_모든_적_하수인에게_1_피해를_준다() {
    let mut t = arena();
    let (a, b, mine) = (t.put(1, "orc_grunt"), t.put(1, "dunlending"), t.put(0, "orc_grunt"));
    t.play("mumak");
    assert!(t.dead(a) && !t.dead(mine) && has("mumak", Guard));
    assert_eq!(t.get(b).hp, 2);
}
#[test]
fn 고스모그는_내_턴_종료_시_약탈자를_소환한다() {
    let mut t = arena();
    t.put(0, "gothmog");
    t.end();
    assert_eq!(t.board(0), ["gothmog", "mordor_orc"]);
}
#[test]
fn 쉴로브는_적_하수인_하나를_기절시킨다() {
    let mut t = arena();
    let u = t.put(1, "olog_hai");
    t.play_on("shelob", on(u));
    assert!(t.get(u).stunned && has("shelob", Poison));
}
#[test]
fn 사우론의_입은_상대_손패_1장을_버리고_적_타락을_2_올린다() {
    let mut t = arena();
    t.give(1, "boromir");
    t.give(1, "eowyn");
    t.play("mouth_card");
    assert_eq!((t.foe().hand.len(), t.foe().corruption), (1, 2));
}
#[test]
fn 사우론의_눈은_적_타락을_2_올리고_1장을_뽑는다() {
    let mut t = arena();
    t.play("eye_of_sauron");
    assert_eq!((t.foe().corruption, t.me().hand.len()), (2, 1));
}
#[test]
fn 모르굴_칼날은_적_하수인만_처치하고_적_타락을_1_올린다() {
    let mut t = arena();
    let (mine, foe) = (t.put(0, "olog_hai"), t.put(1, "olog_hai"));
    assert!(!t.try_play("morgul_blade", Some(on(mine)), None));
    t.play_on("morgul_blade", on(foe));
    assert!(t.dead(foe));
    assert_eq!(t.foe().corruption, 1);
}
#[test]
fn 어둠의_징집은_오크_셋을_소환한다() {
    let mut t = arena();
    t.play("muster");
    assert_eq!(t.board(0), ["orc_grunt"; 3]);
}
#[test]
fn 그론드는_적에게_5_피해를_주고_적_지형을_파괴한다() {
    let mut t = arena();
    t.foe().location = Some(Location { uid: 7001, card: CardId::of("minas_tirith"), turns_left: 3 });
    t.play_on("grond", hero(1));
    assert_eq!(t.foe().hero.hp, 25);
    assert!(t.foe().location.is_none());
}
#[test]
fn 오로드루인의_분화는_아군도_포함해_4_피해를_준다() {
    let mut t = arena();
    let (a, b) = (t.put(0, "olog_hai"), t.put(1, "easterling"));
    t.play("orodruin");
    assert_eq!((t.get(a).hp, t.get(b).hp), (3, 1));
}
#[test]
fn 바랏두르는_내_턴_시작_시_약탈자를_소환하고_적_타락을_1_올린다() {
    let mut t = arena();
    t.play("barad_dur");
    t.rounds(1);
    assert_eq!(t.board(0), ["mordor_orc"]);
    assert_eq!(t.foe().corruption, 1);
}
#[test]
fn 미나스_모르굴은_내_턴_종료_시_무작위_적에게_2_피해를_준다() {
    let mut t = arena();
    t.play("minas_morgul");
    t.end();
    assert_eq!(t.foe().hero.hp, 28);
}

// ─── 아이센가드 ───
#[test]
fn 아이센가드의_기본_하수인() {
    assert_eq!(line("dunlending"), (2, 3, 3));
    assert!(has("warg_rider", Rush) && has("berserker", Guard) && has("ugluk", Rush));
}
#[test]
fn 크레바인_떼의_유언은_1장을_뽑는다() {
    let mut t = arena();
    let c = t.put(0, "crebain");
    t.play_on("blasting_fire", on(c));
    assert_eq!(t.me().hand.len(), 1);
}
#[test]
fn 아이센가드_대장장이는_대상이_없어도_방어도를_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("isengard_smith", on(u));
    assert_eq!((t.stats(u), t.me().hero.armor), ((5, 3), 1));
    t.play("isengard_smith");
    assert_eq!(t.me().hero.armor, 2);
}
#[test]
fn 우루크하이_석궁병은_적에게_2_피해를_준다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play_on("uruk_crossbow", on(u));
    assert_eq!(t.get(u).hp, 1);
}
#[test]
fn 그리마는_공격력을_3_줄이지만_0_아래로는_내려가지_않는다() {
    let mut t = arena();
    let u = t.put(1, "gondor_soldier");
    t.play_on("grima", on(u));
    assert_eq!(t.get(u).atk, 0);
}
#[test]
fn 우글룩은_다른_아군_우루크하이에게만_1_1을_준다() {
    let mut t = arena();
    let (a, b, c) = (t.put(0, "uruk_warrior"), t.put(0, "uruk_token"), t.put(0, "dunlending"));
    t.play("ugluk");
    assert_eq!([a, b, c].map(|u| t.stats(u)), [(4, 5), (4, 4), (3, 3)]);
}
#[test]
fn 투석기는_내_턴_종료_시_무작위_적에게_2_피해를_준다() {
    let mut t = arena();
    t.put(0, "siege_ballista");
    t.end();
    assert_eq!(t.foe().hero.hp, 28);
}
#[test]
fn 광전사는_피해를_받고_살아남을_때마다_공격력이_2_오른다() {
    let mut t = arena();
    let (b, a) = (t.put(1, "berserker"), t.put(0, "orc_grunt"));
    t.attack(a, on(b));
    assert_eq!(t.stats(b), (8, 5));
}
#[test]
fn 사루만의_목소리는_공격력_3_이하인_적을_잠든_채로_빼앗는다() {
    let mut t = arena();
    let (big, small) = (t.put(1, "olog_hai"), t.put(1, "dunlending"));
    assert!(!t.try_play("saruman_voice", Some(on(big)), None));
    t.play_on("saruman_voice", on(small));
    assert_eq!(t.board(0), ["dunlending"]);
    assert_eq!(t.get(small).owner, 0);
    assert!(!t.ready(small));
}
#[test]
fn 오르상크의_폭약은_5_피해와_양옆에_2_피해를_준다() {
    let mut t = arena();
    let [l, m, r, far] = ["dunlending", "olog_hai", "gondor_soldier", "dunlending"].map(|id| t.put(1, id));
    t.play_on("blasting_fire", on(m));
    assert_eq!([l, m, far].map(|u| t.get(u).hp), [1, 2, 3]);
    assert!(t.dead(r));
}
#[test]
fn 강철_단조는_방어도_3을_주고_1장을_뽑는다() {
    let mut t = arena();
    t.play("forge_armor");
    assert_eq!((t.me().hero.armor, t.me().hand.len()), (3, 1));
}
#[test]
fn 번식장은_우루크하이_둘을_소환하고_방어도_2를_준다() {
    let mut t = arena();
    t.play("breeding_pits");
    assert_eq!(t.board(0), ["uruk_token"; 2]);
    assert_eq!(t.me().hero.armor, 2);
}
#[test]
fn 용광로의_불길은_영웅을_포함한_모든_적에게_2_피해를_준다() {
    let mut t = arena();
    let (u, mine) = (t.put(1, "dunlending"), t.put(0, "dunlending"));
    t.play("furnace_fire");
    assert_eq!((t.foe().hero.hp, t.get(u).hp, t.get(mine).hp), (28, 1, 3));
}
#[test]
fn 오르상크는_내_턴_종료_시_방어도_3과_무작위_아군에게_1_1을_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play("orthanc");
    t.end();
    assert_eq!((t.me().hero.armor, t.stats(u)), (3, (4, 4)));
}
#[test]
fn 아이센가드_갱도는_내_턴_시작_시_우루크하이를_소환한다() {
    let mut t = arena();
    t.play("isengard_pits");
    t.rounds(1);
    assert_eq!(t.board(0), ["uruk_token"]);
}
#[test]
fn 빼앗은_하수인을_되돌리면_현재_주인의_손으로_간다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play_on("saruman_voice", on(u));
    t.play_on("grey_havens", on(u));
    assert_eq!((t.hand(0), t.hand(1)), (vec!["dunlending"], vec![]));
}
