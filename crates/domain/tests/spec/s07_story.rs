use crate::helpers::*;
use meb_domain::story::{Book, CHAPTERS, Chapter, rules};

// ─── 데이터 ───
#[test]
fn 호빗_5장_다음에_반지의_제왕_10장이_이어진다() {
    let books: Vec<Book> = CHAPTERS.iter().map(|c| c.book).collect();
    assert_eq!(books, [vec![Book::Hobbit; 5], vec![Book::Rings; 10]].concat());
    assert_eq!(CHAPTERS.iter().map(Chapter::number).collect::<Vec<_>>(), (1..=15).collect::<Vec<_>>());
}
#[test]
fn 모든_장은_대사와_규칙이_있고_시작할_수_있다() {
    for ch in CHAPTERS {
        assert!(!ch.intro.is_empty() && !ch.outro.is_empty(), "{}", ch.id);
        assert!(rules(ch.id).is_some(), "{}", ch.id);
        let (s, _) = create(&ch.setup(1));
        assert_eq!((s.winner, s.story), (None, Some(ch.id)));
    }
}

// ─── 버티기 ───
#[test]
fn 정해진_턴을_버티고_다음_턴이_시작되면_승리한다() {
    for (id, turns) in [
        ("trolls", 6), ("barrow", 6), ("weathertop", 7), ("moria", 6), ("amon_hen", 7), ("helm", 9), ("shelob_lair", 7),
        ("blackgate", 10), ("mount_doom", 8),
    ] {
        let mut t = story(id);
        t.rounds(turns - 1);
        assert_eq!(t.winner, None, "{id}");
        t.rounds(1);
        assert_eq!(t.winner, Some(Winner::Player(0)), "{id}");
    }
}
#[test]
fn 버티기가_없는_장은_시간이_지나도_끝나지_않는다() {
    for id in ["goblins", "spiders", "smaug", "five_armies", "isengard_fall", "pelennor"] {
        let mut t = story(id);
        for p in 0..2 { t.deck(p, &[FILLER; 40]); }
        t.rounds(12);
        assert_eq!(t.winner, None, "{id}");
    }
}

// ─── 장마다 일어나는 일 ───
#[test]
fn 안개산맥_아래에서는_적의_3번째_턴마다_고블린_둘이_나타난다() {
    let mut t = story("goblins");
    t.rounds(2);
    assert!(t.board(1).is_empty());
    t.end();
    assert_eq!(t.board(1), ["goblin", "goblin"]);
}
#[test]
fn 어둠숲에서는_적_턴마다_새끼_거미가_나온다() {
    let mut t = story("spiders");
    t.end();
    assert_eq!(t.board(1), ["spiderling"]);
}
#[test]
fn 다섯_군대의_전투에서는_5번째_턴에_독수리_7번째_턴에_베오른이_온다() {
    let mut t = story("five_armies");
    t.rounds(4);
    assert_eq!(t.board(0), ["eagle", "eagle"]);
    t.rounds(2);
    assert_eq!(t.board(0), ["eagle", "eagle", "beorn"]);
}
#[test]
fn 고분구릉에서는_4번째_턴에_톰_봄바딜이_와서_적을_기절시킨다() {
    let mut t = story("barrow");
    let foe = t.put(1, "dunlending");
    t.rounds(3);
    assert_eq!(t.board(0), ["bombadil"]);
    assert!(t.get(foe).stunned);
}
#[test]
fn 바람마루와_운명의_산에서는_적_턴마다_플레이어가_1_타락한다() {
    for id in ["weathertop", "mount_doom"] {
        let mut t = story(id);
        t.end();
        assert_eq!(t.me().corruption, 1);
        t.rounds(1);
        assert_eq!(t.me().corruption, 2);
    }
}
#[test]
fn 모리아에서는_적의_3번째_턴마다_오크가_나타난다() {
    let mut t = story("moria");
    t.rounds(2);
    t.end();
    assert_eq!(t.board(1), ["moria_orc"]);
}
#[test]
fn 아몬_헨에서는_적의_짝수_번째_턴마다_추적자가_나온다() {
    let mut t = story("amon_hen");
    t.rounds(1);
    t.end();
    assert_eq!(t.board(1), ["uruk_tracker"]);
}
#[test]
fn 아이센가드의_몰락에서는_플레이어의_짝수_번째_턴에_엔트가_합류한다() {
    let mut t = story("isengard_fall");
    let mut ents = vec![];
    for _ in 0..3 {
        t.rounds(1);
        ents.push(t.board(0).len());
    }
    assert_eq!(ents, [1, 1, 2]);
}
#[test]
fn 펠렌노르에서는_4번째_턴에_로한_기병_둘이_합류한다() {
    let mut t = story("pelennor");
    t.rounds(2);
    assert!(t.board(0).is_empty());
    t.rounds(1);
    assert_eq!(t.board(0), ["rohan_rider_token"; 2]);
}
#[test]
fn 검은_문에서는_적_턴마다_오크가_나오고_6번째_턴에_독수리_둘이_온다() {
    let mut t = story("blackgate");
    t.end();
    assert_eq!(t.board(1), ["orc_grunt"]);
    t.end();
    t.rounds(4);
    assert_eq!(t.board(0), ["eagle", "eagle"]);
}
