use crate::helpers::*;
use Difficulty::*;
use meb_domain::ai::{Difficulty, choose_action};
use meb_domain::deck::{DECKS, DeckDef};
use meb_domain::story::CHAPTERS;

fn versus(a: &DeckDef, b: &DeckDef, seed: u32) -> Setup { Setup::new([a.hero(), b.hero()], [a.cards(), b.cards()], seed) }

/// 끝까지 두고 승자를 돌려준다. AI가 고른 수는 언제나 둘 수 있는 수여야 한다.
fn fight(setup: &Setup, levels: [Difficulty; 2]) -> Winner {
    let mut s = create(setup).0;
    let mut rng = Rng(setup.seed);
    for _ in 0..1500 {
        if let Some(w) = s.winner { return w }
        let a = choose_action(&s, levels[s.active], &mut rng);
        assert!(apply_in_place(&mut s, a), "{a:?}");
    }
    panic!("끝나지 않는 대국");
}

#[test]
fn 모든_진영_조합의_대국이_끝난다() {
    for a in DECKS { for b in DECKS { for seed in 1..=8 { fight(&versus(a, b, seed * 7919), [Normal, Normal]); } } }
}
#[test]
fn 모든_장의_대국이_끝난다() {
    for ch in CHAPTERS { for seed in 1..=4 { fight(&ch.setup(seed * 31), [Normal, ch.level]); } }
}
#[test]
fn 어려움은_쉬움을_대부분_이긴다() {
    let won = (0..24).filter(|i| {
        let d = &DECKS[*i as usize % DECKS.len()];
        let me = (*i as usize / DECKS.len()) % 2; // 선공과 후공을 번갈아
        let levels = if me == 0 { [Hard, Easy] } else { [Easy, Hard] };
        fight(&versus(d, d, i + 1), levels) == Winner::Player(me)
    }).count();
    assert!(won >= 18, "24판 중 {won}승");
}
#[test]
fn 이길_수_있으면_이기는_수를_둔다() {
    for level in [Normal, Hard] {
        let mut t = arena();
        t.foe().hero.hp = 3;
        t.put(1, FILLER);
        let a = t.put(0, "dunlending");
        assert_eq!(choose_action(&t, level, &mut Rng(1)), Action::Attack { attacker: a, target: hero(1) });
    }
}
#[test]
fn 할_수_있는_일이_없으면_턴을_넘긴다() {
    let mut t = arena();
    t.me().hope = 0;
    assert_eq!(choose_action(&t, Easy, &mut Rng(1)), Action::End);
}
