use crate::helpers::*;
use Keyword::*;
use meb_domain::deck::{DECKS, DeckProblem, pool_for, problems};

// ─── 발굴 ───
#[test]
fn 발굴은_비용이_가장_높은_카드를_뽑고_같으면_위쪽_카드를_뽑는다() {
    let mut t = arena();
    t.deck(0, &["gondor_soldier", "treebeard", "thorin", "white_gandalf"]);
    t.play("dwarf_miner");
    assert_eq!(t.hand(0), ["treebeard"]);
    assert_eq!(t.me().deck.iter().map(|c| c.card.def().id).collect::<Vec<_>>(), ["gondor_soldier", "thorin", "white_gandalf"]);
}
#[test]
fn 덱이_비었을_때_발굴하면_탈진_피해를_받는다() {
    let mut t = arena();
    t.deck(0, &[]);
    t.play("dwarf_miner");
    assert_eq!(t.me().hero.hp, 29);
}

// ─── 에레보르 (난쟁이) ───
#[test]
fn 다인_대장간_망치는_1_1을_준다() {
    let mut t = arena_of("dain");
    let u = t.put(0, "dunlending");
    t.power_on(on(u));
    assert_eq!(t.stats(u), (4, 4));
}
#[test]
fn 소린_왕의_부름은_방패벽_신병을_소환한다() {
    let mut t = arena_of("thorin_hero");
    t.power();
    assert_eq!(t.board(0), ["dwarf_recruit"]);
    assert!(t.first(0).has(Guard));
}
#[test]
fn 난쟁이의_키워드_하수인() {
    assert!(has("erebor_shield", Guard) && has("durin_veteran", Guard) && has("boar_rider", Charge) && has("dain_card", Rush));
}
#[test]
fn 철산_도끼병은_피해를_받을_때마다_공격력이_1_오른다() {
    let mut t = arena();
    let (a, o) = (t.put(1, "iron_axe"), t.put(0, "orc_grunt"));
    t.attack(o, on(a));
    assert_eq!(t.stats(a), (3, 3));
}
#[test]
fn 청색산맥_대장장이는_1_2를_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("blue_smith", on(u));
    assert_eq!(t.stats(u), (4, 5));
}
#[test]
fn 발린은_다른_아군_난쟁이에게만_1_1을_준다() {
    let mut t = arena();
    let (d, m) = (t.put(0, "erebor_shield"), t.put(0, "dunlending"));
    t.play("balin");
    assert_eq!((t.stats(d), t.stats(m)), ((2, 5), (3, 3)));
}
#[test]
fn 드왈린은_나온_턴에_싸우고_피해를_받으면_공격력이_1_오른다() {
    let mut t = arena();
    t.play("dwalin");
    let (d, foe) = (t.first(0).uid, t.put(1, "dunlending"));
    t.attack(d, on(foe));
    assert_eq!(t.stats(d), (6, 1));
}
#[test]
fn 필리는_기습_킬리를_소환한다() {
    let mut t = arena();
    t.play("fili");
    assert_eq!(t.board(0), ["fili", "kili"]);
    assert!(has("kili", Rush));
}
#[test]
fn 다인_무쇠발은_방어도_5를_준다() {
    let mut t = arena();
    t.play("dain_card");
    assert_eq!(t.me().hero.armor, 5);
}
#[test]
fn 큰까마귀_로악은_1장을_뽑는다() {
    let mut t = arena();
    t.play("roac");
    assert_eq!(t.me().hand.len(), 1);
}
#[test]
fn 아르켄스톤은_1장을_뽑고_아군에게_1_1을_주고_자신이_3_타락한다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play("arkenstone");
    assert_eq!((t.stats(u), t.me().corruption, t.me().hand.len()), ((4, 4), 3, 1));
}
#[test]
fn 미스릴_갑옷은_0_3과_가호를_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play_on("mithril", on(u));
    assert_eq!(t.stats(u), (3, 6));
    assert!(t.get(u).has(Ward));
}
#[test]
fn 산_아래의_노래는_1장을_뽑고_방어도_2를_준다() {
    let mut t = arena();
    t.play("dwarf_song");
    assert_eq!((t.me().hand.len(), t.me().hero.armor), (1, 2));
}
#[test]
fn 도끼_투척은_하수인에게만_2_피해를_준다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    assert!(!t.try_play("axe_throw", Some(hero(1)), None));
    t.play_on("axe_throw", on(u));
    assert_eq!(t.get(u).hp, 1);
}
#[test]
fn 에레보르의_대전당은_내_턴_종료_시_아군에게_0_1과_방어도_2를_준다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.play("erebor_hall");
    t.end();
    assert_eq!((t.stats(u), t.me().hero.armor), ((3, 4), 2));
}
#[test]
fn 깊은_광산은_내_턴_시작_시_발굴한다() {
    let mut t = arena();
    t.play("deep_mines");
    t.end();
    t.deck(0, &["gondor_soldier", "treebeard", FILLER]);
    t.end();
    assert_eq!(t.hand(0), ["treebeard", "gondor_soldier"]);
}

// ─── 샤이어 (호빗) ───
#[test]
fn 샘와이즈_정원사의_손은_호빗을_소환한다() {
    let mut t = arena_of("sam_hero");
    t.power();
    assert_eq!(t.board(0), ["hobbit_token"]);
}
#[test]
fn 샤이어의_방패벽_하수인() {
    assert!(has("hedge_warden", Guard) && has("fatty_bolger", Guard));
    assert_eq!((def("fatty_bolger").attack(), def("fatty_bolger").health()), (1, 6));
}
#[test]
fn 강변마을_궁수는_적에게_1_피해를_준다() {
    let mut t = arena();
    t.play_on("bywater_archer", hero(1));
    assert_eq!(t.foe().hero.hp, 29);
}
#[test]
fn 로벨리아는_적_하수인을_기절시킨다() {
    let mut t = arena();
    let u = t.put(1, "olog_hai");
    t.play_on("lobelia", on(u));
    assert!(t.get(u).stunned);
}
#[test]
fn 햄_감지_영감은_모든_아군을_2_회복한다() {
    let mut t = arena();
    let u = t.put_hp(0, "dunlending", 1);
    t.me().hero.hp = 25;
    t.play("hamfast");
    assert_eq!((t.get(u).hp, t.me().hero.hp), (3, 27));
}
#[test]
fn 로지_코튼은_내_턴_종료_시_다른_아군_호빗에게만_1_1을_준다() {
    let mut t = arena();
    t.put(0, "rosie");
    let (h, m) = (t.put(0, "hedge_warden"), t.put(0, "dunlending"));
    t.end();
    assert_eq!((t.stats(h), t.stats(m)), ((2, 4), (3, 3)));
}
#[test]
fn 매곳_농부는_사냥개_둘을_소환한다() {
    let mut t = arena();
    t.play("maggot");
    assert_eq!(t.board(0), ["maggot", "maggot_dog", "maggot_dog"]);
}
#[test]
fn 툭_노인은_2장을_뽑는다() {
    let mut t = arena();
    t.play("old_took");
    assert_eq!(t.me().hand.len(), 2);
}
#[test]
fn 황소울음_툭은_체력_3_이하인_적만_처치한다() {
    let mut t = arena();
    let (big, small) = (t.put(1, "olog_hai"), t.put(1, "dunlending"));
    assert!(!t.try_play("bullroarer", Some(on(big)), None));
    t.play_on("bullroarer", on(small));
    assert!(t.dead(small));
}
#[test]
fn 두_번째_아침은_아군에게_1_1을_주고_영웅을_2_회복한다() {
    let mut t = arena();
    let u = t.put(0, "dunlending");
    t.me().hero.hp = 20;
    t.play("second_breakfast");
    assert_eq!((t.stats(u), t.me().hero.hp), ((4, 4), 22));
}
#[test]
fn 긴골짜기_담뱃잎은_1장을_뽑고_타락을_2_줄인다() {
    let mut t = arena();
    t.me().corruption = 5;
    t.play("pipeweed");
    assert_eq!((t.me().hand.len(), t.me().corruption), (1, 3));
}
#[test]
fn 호빗_굴은_아군_모두를_숨긴다() {
    let mut t = arena();
    let (a, b) = (t.put(0, "dunlending"), t.put(0, "hedge_warden"));
    t.play("hobbit_hole");
    assert!(t.get(a).has(Stealth) && t.get(b).has(Stealth));
}
#[test]
fn 강변마을_전투는_호빗_셋을_소환한_뒤_아군_호빗의_공격력을_1_올린다() {
    let mut t = arena();
    let (h, m) = (t.put(0, "hedge_warden"), t.put(0, "dunlending"));
    t.play("bywater_battle");
    assert_eq!(t.board(0)[2..], ["hobbit_token"; 3]);
    assert!(t.me().board[2..].iter().all(|u| u.atk == 2));
    assert_eq!((t.get(h).atk, t.get(m).atk), (2, 3));
}
#[test]
fn 샤이어_소탕은_아군_호빗_수만큼_2_피해를_준다() {
    let mut t = arena();
    for id in ["hedge_warden", "hedge_warden", "hobbit_token", "dunlending"] { t.put(0, id); }
    let foe = t.put(1, "olog_hai");
    t.play("scouring");
    assert_eq!(t.get(foe).hp, 1);
}
#[test]
fn 초록용_여관은_내_턴_종료_시_호빗을_소환한다() {
    let mut t = arena();
    t.play("green_dragon");
    t.end();
    assert_eq!(t.board(0), ["hobbit_token"]);
}
#[test]
fn 브랜디_홀은_내_턴_시작_시_아군_호빗에게_1_1을_준다() {
    let mut t = arena();
    let (h, m) = (t.put(0, "hobbit_token"), t.put(0, "dunlending"));
    t.play("brandy_hall");
    t.rounds(1);
    assert_eq!((t.stats(h), t.stats(m)), ((2, 3), (3, 3)));
}

// ─── 중립 ───
#[test]
fn 라다가스트는_돌격_숲새_둘을_소환한다() {
    let mut t = arena();
    t.play("radagast");
    assert_eq!(t.board(0), ["radagast", "thrush", "thrush"]);
    assert!(has("thrush", Charge));
}
#[test]
fn 버드나무_영감과_거미줄_덫은_서로_다른_적_둘을_기절시킨다() {
    for id in ["old_willow", "spider_web"] {
        let mut t = arena();
        for _ in 0..3 { t.put(1, FILLER); }
        t.play(id);
        assert_eq!(t.foe().board.iter().filter(|u| u.stunned).count(), 2);
    }
}
#[test]
fn 두네다인은_은신하고_엔트_파수꾼은_방패벽이다() {
    assert!(has("dunedain", Stealth) && has("ent_watcher", Guard));
}
#[test]
fn 호수마을_궁수는_적_하수인에게_2_피해를_준다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play_on("esgaroth_bowman", on(u));
    assert_eq!(t.get(u).hp, 1);
}
#[test]
fn 팔란티르는_2장을_뽑고_자신이_3_타락한다() {
    let mut t = arena();
    t.play("palantir");
    assert_eq!((t.me().hand.len(), t.me().corruption), (2, 3));
}
#[test]
fn 원정대의_결성은_종족이_3가지_이상이면_2_2를_준다() {
    let mut t = arena();
    let a = t.put(0, "dunlending");
    t.put(0, "erebor_shield");
    t.play("fellowship");
    assert_eq!(t.stats(a), (4, 4));
    t.put(0, "hedge_warden");
    t.play("fellowship");
    assert_eq!(t.stats(a), (6, 6));
}
#[test]
fn 고분구릉의_칼은_공격력_3을_주고_호빗이면_기습도_준다() {
    let mut t = arena();
    let (h, m) = (t.put(0, "hedge_warden"), t.put(0, "dunlending"));
    t.play_on("barrow_blade", on(h));
    t.play_on("barrow_blade", on(m));
    assert_eq!((t.get(h).atk, t.get(h).has(Rush)), (4, true));
    assert_eq!((t.get(m).atk, t.get(m).has(Rush)), (6, false));
}

// ─── 영웅 ───
#[test]
fn 엘론드_현자의_조언은_1장을_뽑고_자신이_타락한다() {
    let mut t = arena_of("elrond_hero");
    t.power();
    assert_eq!((t.me().hand.len(), t.me().corruption), (1, 1));
}
#[test]
fn 우글룩_사냥_명령은_공격력_2를_준다() {
    let mut t = arena_of("ugluk_hero");
    let u = t.put(0, "dunlending");
    t.power_on(on(u));
    assert_eq!(t.stats(u), (5, 3));
}
#[test]
fn 보로미르_곤도르의_뿔나팔은_비용_3으로_아군_모두에게_공격력_1을_준다() {
    let mut t = arena_of("boromir_hero");
    let (a, b) = (t.put(0, "dunlending"), t.put(0, "dunlending"));
    t.power();
    assert_eq!((t.get(a).atk, t.get(b).atk, t.me().hope), (4, 4, 7));
}
#[test]
fn 나무수염과_쉴로브의_능력은_적_하수인에게_2_피해를_준다() {
    for id in ["treebeard_hero", "shelob_boss"] {
        let mut t = arena_of(id);
        let u = t.put(1, "dunlending");
        t.power_on(on(u));
        assert_eq!(t.get(u).hp, 1);
    }
}
#[test]
fn 거미_여왕은_기절시키고_고분악령은_타락까지_준다() {
    let mut t = arena_of("spider_queen");
    let u = t.put(1, "dunlending");
    t.power_on(on(u));
    assert!(t.get(u).stunned);
    let mut t = arena_of("barrow_wight");
    let u = t.put(1, "dunlending");
    t.power();
    assert_eq!((t.get(u).stunned, t.foe().corruption), (true, 1));
}
#[test]
fn 볼그는_와르그를_부르고_골룸은_적을_2_타락시킨다() {
    let mut t = arena_of("bolg");
    t.power();
    assert_eq!(t.board(0), ["warg"]);
    let mut t = arena_of("gollum_boss");
    t.power();
    assert_eq!(t.foe().corruption, 2);
}

// ─── 스토리 전용 ───
#[test]
fn 거미는_모르굴_독을_갖고_추적자는_기습한다() {
    assert!(has("mirkwood_spider", Poison) && has("spiderling", Poison) && has("uruk_tracker", Rush));
    assert_eq!((def("goblin_warrior").attack(), def("goblin_warrior").health()), (2, 3));
}
#[test]
fn 고분악령은_적_하수인을_기절시킨다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play_on("barrow_wight_card", on(u));
    assert!(t.get(u).stunned);
}
#[test]
fn 사우론의_시선은_적_타락을_3_올리고_적_하나를_기절시킨다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play("eye_gaze");
    assert_eq!((t.foe().corruption, t.get(u).stunned), (3, true));
}

// ─── 덱 규칙 ───
#[test]
fn 기본_덱_6개는_모두_규칙을_지키고_진영마다_영웅이_둘이다() {
    assert_eq!(DECKS.len(), 6);
    for d in DECKS {
        assert_eq!(problems(d.faction, &d.cards()), [], "{}", d.id);
        assert!(d.heroes.iter().all(|h| HeroId::find(h).is_some()));
        assert_ne!(d.heroes[0], d.heroes[1]);
    }
}
#[test]
fn 덱의_문제를_플레이어에게_알려_준다() {
    let say = |cards: &[CardId]| problems(Faction::Gondor, cards).iter().map(|p| p.to_string()).collect::<Vec<_>>();
    assert_eq!(say(&[]), ["30장이어야 합니다 (현재 0장)"]);
    let mut d = DECKS[0].cards();
    d[29] = CardId::of("nazgul");
    assert_eq!(say(&d), ["나즈굴은(는) 이 진영에 넣을 수 없습니다"]);
    d[29] = CardId::of("boromir");
    assert_eq!(say(&d), ["보로미르은(는) 1장까지만 넣을 수 있습니다"]);
}
#[test]
fn 토큰과_스토리_전용_카드는_덱에_넣을_수_없다() {
    let mut d = DECKS[0].cards();
    d[29] = CardId::of("one_ring");
    assert_eq!(problems(Faction::Gondor, &d), [DeckProblem::WrongFaction(d[29])]);
}
#[test]
fn 덱_편집기에는_그_진영과_중립의_수집_카드만_비용_순으로_나온다() {
    let pool = pool_for(Faction::Dwarves);
    assert!(pool.iter().all(|c| matches!(c.def().faction, Faction::Dwarves | Faction::Neutral) && c.def().collectible()));
    assert!(pool.contains(&CardId::of("balin")) && !pool.contains(&CardId::of("boromir")));
    assert!(pool.is_sorted_by_key(|c| c.def().cost));
}
#[test]
fn 카드와_영웅의_id는_겹치지_않는다() {
    for c in CardId::all() { assert_eq!(CardId::find(c.def().id), Some(c)); }
    for h in HeroId::all() { assert_eq!(HeroId::find(h.def().id), Some(h)); }
    assert_eq!((CardId::all().count(), HeroId::all().count()), (180, 26));
    assert_eq!((CardId::find("sauron"), HeroId::find("sauron")), (None, None));
}
