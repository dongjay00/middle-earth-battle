use crate::helpers::*;
use Keyword::*;

#[test]
fn 소환된_하수인은_카드에_적힌_능력치를_가진다() {
    for (id, cost, atk, hp) in [
        ("gondor_soldier", 1, 1, 2), ("ithilien_ranger", 2, 2, 2), ("rohan_rider", 3, 3, 2), ("tower_guard", 4, 3, 5),
        ("lorien_sentry", 1, 1, 1), ("haldir", 4, 2, 4), ("rivendell_loremaster", 4, 2, 4),
    ] {
        let mut t = arena();
        t.play(id);
        assert_eq!((10 - t.me().hope, t.first(0).atk, t.first(0).hp), (cost, atk, hp), "{id}");
    }
}

// ─── 곤도르 · 로한 ───
#[test]
fn 곤도르의_키워드_하수인() {
    assert!(has("gondor_soldier", Guard) && has("tower_guard", Guard));
    assert!(has("ithilien_ranger", Stealth) && has("rohan_rider", Charge));
}
#[test]
fn 성벽_궁수는_적에게_1_피해를_준다() {
    let mut t = arena();
    t.play_on("wall_archer", hero(1));
    assert_eq!(t.foe().hero.hp, 29);
}
#[test]
fn 대상_종류에_맞지_않는_대상을_고르면_낼_수_없다() {
    let mut t = arena();
    assert!(!t.try_play("wall_archer", Some(hero(0)), None));
    assert!(t.board(0).is_empty());
    assert_eq!(t.me().hope, 10);
}
#[test]
fn 하수인의_등장_대상은_생략할_수_있다() {
    let mut t = arena();
    t.play("wall_archer");
    assert_eq!((t.board(0).len(), t.foe().hero.hp), (1, 30));
}
#[test]
fn 돌_암로스의_기사는_가호를_갖고_아군에게_1_1을_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("swan_knight", on(u));
    assert_eq!(t.stats(u), (4, 4));
    assert!(has("swan_knight", Ward));
    t.play("swan_knight");
}
#[test]
fn 에오메르는_다른_아군_기병마다_1_1을_얻는다() {
    let mut t = arena();
    for id in ["rohan_rider", "rohan_rider_token", "eowyn", FILLER] { t.put(0, id); }
    t.play("eomer");
    let e = t.me().board[4].uid;
    assert_eq!(t.stats(e), (8, 6));
    assert!(t.ready(e));
}
#[test]
fn 파라미르는_1장과_은신한_다른_아군마다_1장을_더_뽑는다() {
    let mut t = arena();
    for id in ["ithilien_ranger", "merry", FILLER] { t.put(0, id); }
    t.play("faramir");
    assert_eq!(t.me().hand.len(), 3);
}
#[test]
fn 보로미르의_유언은_아군_모두에게_2_1을_준다() {
    let mut t = arena();
    let (b, x) = (t.put_hp(0, "boromir", 1), t.put(0, FILLER));
    t.play("muster");
    let killer = t.put(1, "dunlending");
    t.end();
    t.attack(killer, on(b));
    assert!(t.dead(b));
    assert_eq!(t.stats(x), (5, 6));
    assert!(t.me().board[1..].iter().all(|u| (u.atk, u.hp) == (3, 2)));
}
#[test]
fn 에오윈은_공격력_5_이상인_적만_처치한다() {
    let mut t = arena();
    let (big, small) = (t.put(1, "olog_hai"), t.put(1, "dunlending"));
    assert!(!t.try_play("eowyn", Some(on(small)), None));
    t.play_on("eowyn", on(big));
    assert!(t.dead(big) && !t.dead(small));
}
#[test]
fn 세오덴은_양옆에_돌격_기병을_소환한다() {
    let mut t = arena();
    t.play("theoden_card");
    assert_eq!(t.board(0), ["rohan_rider_token", "theoden_card", "rohan_rider_token"]);
    assert!(t.players[0].board.iter().all(|u| can_attack(&t, u)));
}
#[test]
fn 곤도르의_봉화는_2장을_뽑는다() {
    let mut t = arena();
    t.play("beacons");
    assert_eq!(t.me().hand.len(), 2);
}
#[test]
fn 방패_대형은_1_2와_방패벽을_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("shield_wall", on(u));
    assert_eq!(t.stats(u), (4, 5));
    assert!(t.get(u).has(Guard));
}
#[test]
fn 대상이_필요한_주문은_대상이_없으면_낼_수_없다() {
    assert!(!arena().try_play("shield_wall", None, None));
}
#[test]
fn 아셀라스는_최대_체력까지_6을_회복하고_1장을_뽑는다() {
    let mut t = arena();
    t.me().hero.hp = 27;
    t.play_on("athelas", hero(0));
    assert_eq!((t.me().hero.hp, t.me().hand.len()), (30, 1));
}
#[test]
fn 로히림의_돌격은_1_1을_주고_잠든_아군을_깨운다() {
    let mut t = arena();
    t.play("dunlending");
    let u = t.first(0).uid;
    assert!(!t.ready(u));
    t.play("rohirrim_charge");
    assert_eq!(t.stats(u), (4, 4));
    assert!(t.ready(u));
}
#[test]
fn 사자의_군대는_돌격_3_2_셋을_소환한다() {
    let mut t = arena();
    t.play("army_of_dead");
    assert_eq!(t.board(0), ["oathbreaker"; 3]);
    assert!(t.players[0].board.iter().all(|u| can_attack(&t, u)));
}
#[test]
fn 헬름_협곡은_내_턴_종료_시_방패벽_수비병을_소환한다() {
    let mut t = arena();
    t.play("helms_deep");
    t.end();
    assert_eq!(t.board(0), ["helm_defender"]);
    assert!(t.first(0).has(Guard));
}
#[test]
fn 미나스_티리스는_내_턴_시작_시_영웅을_3_회복하고_아군에게_0_1을_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play("minas_tirith");
    t.me().hero.hp = 20;
    t.rounds(1);
    assert_eq!((t.me().hero.hp, t.stats(u)), (23, (3, 4)));
}

// ─── 요정 ───
#[test]
fn 요정의_키워드_하수인() {
    assert!(has("lorien_sentry", Ward) && has("mirkwood_scout", Stealth));
    assert_eq!(def("haldir").keywords, Keywords::of(&[Guard, Ward]));
}
#[test]
fn 갈라드림_궁수는_적에게_1_피해를_준다() {
    let mut t = arena();
    let u = t.put(1, "gondor_soldier");
    t.play_on("galadhrim_archer", on(u));
    assert_eq!(t.get(u).hp, 1);
}
#[test]
fn 어둠숲_정찰병의_유언은_1장을_뽑는다() {
    let mut t = arena();
    t.put(0, "mirkwood_scout");
    t.play("orodruin");
    assert_eq!(t.me().hand.len(), 1);
}
#[test]
fn 깊은골_학자는_내_턴_종료_시_1장을_뽑고_자신이_타락한다() {
    let mut t = arena();
    t.put(0, "rivendell_loremaster");
    t.end();
    assert_eq!((t.me().hand.len(), t.me().corruption), (1, 1));
}
#[test]
fn 레골라스는_내_턴_종료_시_무작위_적에게_1_피해를_두_번_준다() {
    let mut t = arena();
    t.put(0, "legolas");
    t.end();
    assert_eq!(t.foe().hero.hp, 28);
}
#[test]
fn 아르웬은_2_2와_가호를_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("arwen", on(u));
    assert_eq!(t.stats(u), (5, 5));
    assert!(t.get(u).has(Ward));
}
#[test]
fn 글로르핀델은_적_하수인에게_4_피해를_준다() {
    let mut t = arena();
    let u = t.put(1, "olog_hai");
    t.play_on("glorfindel", on(u));
    assert_eq!(t.get(u).hp, 3);
    assert!(t.first(0).has(Ward));
}
#[test]
fn 엘론드는_2장을_뽑고_영웅을_5_회복하고_타락을_없앤다() {
    let mut t = arena();
    (t.me().hero.hp, t.me().corruption) = (20, 7);
    t.play("elrond");
    assert_eq!((t.me().hand.len(), t.me().hero.hp, t.me().corruption), (2, 25, 0));
}
#[test]
fn 엘베레스는_3_피해를_주고_망령이면_처치한다() {
    let mut t = arena();
    let (a, w) = (t.put(1, "olog_hai"), t.put_hp(1, "nazgul", 9));
    t.play_on("elbereth", on(a));
    t.play_on("elbereth", on(w));
    assert_eq!(t.get(a).hp, 4);
    assert!(t.dead(w));
}
#[test]
fn 브루이넨의_홍수는_적_하수인에게만_3_피해를_준다() {
    let mut t = arena();
    let (mine, a, b) = (t.put(0, "dunlending"), t.put(1, "dunlending"), t.put(1, "olog_hai"));
    t.play("bruinen_flood");
    assert!(t.dead(a));
    assert_eq!((t.get(b).hp, t.get(mine).hp), (4, 3));
}
#[test]
fn 갈라드리엘의_거울은_뽑은_주문의_비용을_1_줄인다() {
    let mut t = arena();
    t.deck(0, &["beacons", FILLER]);
    t.play("mirror");
    assert_eq!(t.me().hand.iter().map(|c| (c.card.def().id, c.cost())).collect::<Vec<_>>(), [("beacons", 1), (FILLER, 3)]);
}
#[test]
fn 렘바스는_1_2를_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("lembas", on(u));
    assert_eq!(t.stats(u), (4, 5));
}
#[test]
fn 요정_망토는_은신을_주고_1장을_뽑는다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("elven_cloak", on(u));
    assert!(t.get(u).has(Stealth));
    assert_eq!(t.me().hand.len(), 1);
}
#[test]
fn 회색_항구로는_하수인을_소유자의_손으로_되돌린다() {
    let mut t = arena();
    let u = t.put_hp(1, "olog_hai", 20);
    t.play_on("grey_havens", on(u));
    assert!(t.dead(u));
    assert_eq!(t.hand(1), ["olog_hai"]);
}
#[test]
fn 로슬로리엔은_모든_아군을_2_회복하고_가호_없는_아군_하나에_가호를_준다() {
    let mut t = arena();
    let u = t.put_hp(0, "dunlending", 1);
    t.me().hero.hp = 25;
    t.play("lothlorien");
    t.end();
    assert_eq!((t.me().hero.hp, t.get(u).hp), (27, 3));
    assert!(t.get(u).has(Ward));
}
#[test]
fn 깊은골은_내_턴_시작_시_1장을_뽑고_타락을_2_줄인다() {
    let mut t = arena();
    t.play("rivendell");
    t.me().corruption = 1;
    t.rounds(1);
    assert_eq!((t.me().corruption, t.me().hand.len()), (0, 2));
}
