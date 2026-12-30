use crate::helpers::*;

// ─── 게임 시작 ───
#[test]
fn 선공은_3장_후공은_4장과_희망의_불씨를_받고_선공이_1장을_더_뽑는다() {
    let s = create(&duel("aragorn", "saruman", 1)).0;
    assert_eq!(s.active, 0);
    assert_eq!(s.players.each_ref().map(|p| p.hand.len()), [4, 5]);
    assert_eq!(s.players.each_ref().map(|p| p.deck.len()), [26, 26]);
    assert!(Table(s).hand(1).contains(&"hope_spark"));
}
#[test]
fn first가_1이면_1번_플레이어가_선공이_된다() {
    let t = Table(create(&Setup { first: 1, ..duel("aragorn", "saruman", 1) }).0);
    assert_eq!((t.active, t.players[1].hope), (1, 1));
    assert!(t.hand(0).contains(&"hope_spark"));
}
#[test]
fn 영웅은_정의된_체력으로_시작하고_덮어쓸_수_있다() {
    let hp = |s: Setup| create(&s).0.players.map(|p| (p.hero.hp, p.hero.max_hp));
    assert_eq!(hp(duel("aragorn", "smaug", 1)), [(30, 30), (45, 45)]);
    assert_eq!(hp(Setup { hero_hp: [Some(20), Some(10)], ..duel("aragorn", "smaug", 1) }), [(20, 20), (10, 10)]);
}
#[test]
fn 지정한_카드는_반드시_첫_손패에_들어온다() {
    let mut s = duel("bilbo", "aragorn", 99);
    s.decks[0][29] = CardId::of("one_ring");
    s.opening_hand[0] = cards(&["one_ring"]);
    assert!(Table(create(&s).0).hand(0).contains(&"one_ring"));
}
#[test]
fn 시작_하수인은_깨어_있고_시작_지형은_지속_시간을_가진다() {
    let t = Table(create(&Setup {
        start_board: [cards(&["gondor_soldier"]), cards(&["uruk_warrior", "uruk_warrior"])],
        start_location: [Some(CardId::of("helms_deep")), None],
        ..duel("aragorn", "saruman", 1)
    }).0);
    assert_eq!(t.board(0), ["gondor_soldier"]);
    assert_eq!(t.board(1), ["uruk_warrior", "uruk_warrior"]);
    assert!(!t.first(0).sleeping);
    let l = t.players[0].location.unwrap();
    assert_eq!((l.card, l.turns_left), (CardId::of("helms_deep"), 3));
}
#[test]
fn 같은_시드와_설정이면_완전히_같은_게임이_된다() {
    let game = |seed| {
        let mut s = duel("aragorn", "saruman", seed);
        for d in &mut s.decks { d.splice(..5, cards(&["gondor_soldier", "wall_archer", "beacons", "boromir", "eowyn"])); }
        create(&s).0
    };
    assert_eq!(game(777), game(777));
    assert_ne!(game(777).players[0].deck, game(778).players[0].deck);
}

// ─── 희망 ───
#[test]
fn 매_턴_최대_희망이_1_늘고_가득_찬다() {
    let mut t = Table(create(&duel("aragorn", "saruman", 1)).0);
    let hope = |t: &Table, p: usize| (t.players[p].hope, t.players[p].max_hope);
    assert_eq!(hope(&t, 0), (1, 1));
    t.end();
    assert_eq!(hope(&t, 1), (1, 1));
    t.end();
    assert_eq!(hope(&t, 0), (2, 2));
}
#[test]
fn 최대_희망은_10을_넘지_않는다() {
    let mut t = arena();
    t.rounds(1);
    assert_eq!((t.me().hope, t.me().max_hope), (10, 10));
}
#[test]
fn 카드를_내면_비용만큼_희망이_줄고_모자라면_낼_수_없다() {
    let mut t = arena();
    t.me().hope = 3;
    assert!(!t.try_play("tower_guard", None, None));
    t.play("rohan_rider");
    assert_eq!(t.me().hope, 0);
}
#[test]
fn 희망의_불씨는_이번_턴에만_희망을_1_더_준다() {
    let mut t = arena();
    (t.me().hope, t.me().max_hope) = (2, 2);
    t.play("hope_spark");
    assert_eq!((t.me().hope, t.me().max_hope), (3, 2));
}

// ─── 드로우, 탈진, 한도 ───
#[test]
fn 자기_턴이_시작될_때_1장을_뽑는다() {
    let mut t = arena();
    t.end();
    assert_eq!(t.hand(1).len(), 1);
}
#[test]
fn 덱이_비면_뽑을_때마다_탈진_피해가_1씩_커진다() {
    let mut t = arena();
    t.me().deck.clear();
    t.foe().deck.clear();
    t.end();
    assert_eq!(t.foe().hero.hp, 29);
    t.end();
    t.end();
    assert_eq!((t.foe().hero.hp, t.foe().fatigue), (27, 2));
}
#[test]
fn 손패가_가득_차면_뽑은_카드는_불타_사라진다() {
    let mut t = arena();
    for _ in 0..MAX_HAND { t.give(1, FILLER); }
    t.end();
    assert_eq!((t.foe().hand.len(), t.foe().deck.len()), (MAX_HAND, 19));
}
#[test]
fn 전장에는_하수인이_7개까지만_놓인다() {
    let mut t = arena();
    for _ in 0..MAX_BOARD { t.put(0, FILLER); }
    let uid = t.give(0, "gondor_soldier");
    assert!(!can_play(&t, 0, uid));
    t.play("muster"); // 소환 효과도 빈칸이 없으면 무시된다
    assert_eq!(t.board(0).len(), MAX_BOARD);
}
#[test]
fn 하수인은_원하는_위치에_놓인다() {
    let mut t = arena();
    t.put(0, "gondor_soldier");
    t.put(0, "gondor_soldier");
    t.play_at("huorn", 1);
    assert_eq!(t.board(0), ["gondor_soldier", "huorn", "gondor_soldier"]);
}

// ─── 턴 진행 ───
#[test]
fn 자기_턴이_아니면_아무_행동도_할_수_없다() {
    let mut t = arena();
    let uid = t.give(1, "gondor_soldier");
    assert!(!t.act(Action::Play { uid, target: None, at: None }));
}
#[test]
fn 턴을_넘기면_상대_차례가_되고_턴_수가_늘어난다() {
    let mut t = arena();
    let turn = t.turn;
    t.end();
    assert_eq!((t.active, t.turn), (1, turn + 1));
}
#[test]
fn 영웅_능력은_한_턴에_한_번만_쓸_수_있다() {
    let mut t = arena_of("saruman");
    assert!(t.power());
    assert!(!t.power());
    assert_eq!(t.me().hope, 8);
    t.rounds(1);
    assert!(t.power());
}
#[test]
fn 이번_턴에_소환한_하수인은_다음_내_턴에_깨어난다() {
    let mut t = arena();
    t.play("gondor_soldier");
    assert!(t.first(0).sleeping);
    t.rounds(1);
    assert!(!t.first(0).sleeping);
}
#[test]
fn 영웅의_체력이_0이_되면_상대가_이긴다() {
    let mut t = arena();
    t.foe().hero.hp = 2;
    t.play_on("grond", hero(1));
    assert_eq!(t.winner, Some(Winner::Player(0)));
}
#[test]
fn 두_영웅이_함께_쓰러지면_무승부다() {
    let mut t = arena();
    (t.me().hero.hp, t.foe().hero.hp) = (2, 2);
    t.put(0, "gollum");
    t.put(1, "gollum");
    t.play("orodruin"); // 두 골룸의 유언이 함께 발동
    assert_eq!(t.winner, Some(Winner::Draw));
}
#[test]
fn 게임이_끝나면_더_이상_행동할_수_없다() {
    let mut t = arena();
    t.winner = Some(Winner::Player(0));
    assert!(!t.end());
    assert!(legal_actions(&t).is_empty());
}
#[test]
fn 허용되지_않는_행동은_아무것도_바꾸지_않는다() {
    let mut t = arena();
    let before = t.0.clone();
    assert!(apply(&mut t, Action::Attack { attacker: 999, target: hero(1) }).is_none());
    assert_eq!(t.0, before);
}
