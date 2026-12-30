//! 대열: 하수인을 어느 자리에 놓느냐에 따라 효과가 달라진다. 자리 0이 맨 왼쪽이다.

use crate::helpers::*;
use Keyword::*;
use meb_domain::deck::DECKS;

/// 내 전장에 3/5 하수인 셋: L, M, R.
fn row() -> (Table, Uid, Uid, Uid) {
    let mut t = arena();
    let [l, m, r] = [(); 3].map(|_| t.put(0, FILLER));
    (t, l, m, r)
}
fn spots(t: &mut Table, id: &str) -> Vec<Option<usize>> {
    let card = t.give(0, id);
    legal_actions(t).into_iter().filter_map(|a| match a { Action::Play { uid, at, .. } if uid == card => Some(at), _ => None }).collect()
}

// ─── 공통 ───
#[test]
fn 대열_카드는_12장이며_모두_하수인이고_문구가_대열로_시작한다() {
    let all: Vec<_> = CardId::all().map(CardId::def).filter(|c| c.positional).collect();
    assert_eq!(all.len(), 12);
    assert!(all.iter().all(|c| c.is_unit() && c.text.starts_with("대열")));
}
#[test]
fn 대열_카드는_놓을_수_있는_모든_자리가_별개의_수다() {
    assert_eq!(spots(&mut row().0, "citadel_banner"), [Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(spots(&mut arena(), "citadel_banner"), [None]);
}
#[test]
fn 일반_하수인은_자리별로_나누지_않는다() {
    assert_eq!(spots(&mut row().0, "gondor_soldier"), [None]);
}
#[test]
fn 기본_덱은_모두_대열_카드를_갖는다() {
    assert!(DECKS.iter().all(|d| d.cards().iter().any(|c| c.def().positional)));
}

// ─── 등장 ───
#[test]
fn 성채의_기수는_양옆에만_1_1을_준다() {
    let (mut t, l, m, r) = row();
    t.play_at("citadel_banner", 1);
    assert_eq!([l, m, r].map(|u| t.stats(u)), [(4, 6), (4, 6), (3, 5)]);
}
#[test]
fn 성채의_기수를_맨_끝에_놓으면_이웃_하나만_강해진다() {
    let (mut t, l, m, r) = row();
    t.play_at("citadel_banner", 0);
    assert_eq!([l, m, r].map(|u| t.stats(u)), [(4, 6), (3, 5), (3, 5)]);
}
#[test]
fn 에오레드_대장은_두_하수인_사이에서만_모두의_공격력을_2_올린다() {
    let (mut t, l, m, _) = row();
    let c = t.play_at("eored_captain", 1);
    assert_eq!([l, c, m].map(|u| t.stats(u)), [(5, 5), (5, 4), (5, 5)]);
    let (mut t, .., r) = row();
    let c = t.play_at("eored_captain", 3);
    assert_eq!([c, r].map(|u| t.stats(u)), [(3, 4), (3, 5)]);
}
#[test]
fn 엘라단과_엘로히르는_양옆에_가호를_준다() {
    let (mut t, l, m, r) = row();
    t.play_at("elrond_twins", 1);
    assert_eq!([l, m, r].map(|u| t.get(u).has(Ward)), [true, true, false]);
}
#[test]
fn 노예_감독은_양옆에_1_피해를_준_뒤_공격력_2를_준다() {
    let (mut t, l, m, _) = row();
    t.play_at("slave_driver", 1);
    assert_eq!([l, m].map(|u| t.stats(u)), [(5, 4), (5, 4)]);
}
#[test]
fn 노예_감독의_피해로_죽은_이웃은_강화되지_않는다() {
    let mut t = arena();
    t.put_hp(0, FILLER, 1);
    t.play_at("slave_driver", 1);
    assert_eq!(t.board(0), ["slave_driver"]);
}
#[test]
fn 우루크하이_밀집대는_사이에_놓으면_1_2와_방패벽을_얻는다() {
    for (at, stats, guard) in [(2, (4, 5), true), (0, (3, 3), false)] {
        let (mut t, ..) = row();
        let u = t.play_at("uruk_phalanx", at);
        assert_eq!((t.stats(u), t.get(u).has(Guard)), (stats, guard));
    }
}
#[test]
fn 에레보르_방패_형제는_양옆에_방패벽을_준다() {
    let (mut t, l, m, r) = row();
    t.play_at("shield_brothers", 2);
    assert_eq!([l, m, r].map(|u| t.get(u).has(Guard)), [false, true, true]);
}
#[test]
fn 잔치의_주인은_양옆의_호빗_하나당_1장을_뽑는다() {
    for (board, drawn) in [(["hobbit_token", FILLER], 1), (["hobbit_token", "hobbit_token"], 2), ([FILLER, FILLER], 0)] {
        let mut t = arena();
        for id in board { t.put(0, id); }
        assert!(t.try_play("party_host", None, Some(1)));
        assert_eq!(t.me().hand.len(), drawn);
    }
}
#[test]
fn 울타리_너머_이웃은_사이에_놓으면_1_1을_얻는다() {
    let (mut t, ..) = row();
    let (a, b) = (t.play_at("hobbit_hedge", 1), t.play_at("hobbit_hedge", 0));
    assert_eq!((t.stats(a), t.stats(b)), ((2, 3), (1, 2)));
}
#[test]
fn 변경의_순찰자는_맨_끝에_놓으면_은신한다() {
    let (mut t, ..) = row();
    let units = [0, 4, 2].map(|at| t.play_at("border_ranger", at));
    assert_eq!(units.map(|u| t.get(u).has(Stealth)), [true, true, false]);
    let mut t = arena();
    t.play("border_ranger"); // 빈 전장에서도 끝이다
    assert!(t.first(0).has(Stealth));
}

// ─── 턴 종료와 유언 ───
#[test]
fn 갈라드림_대열은_내_턴_종료_시_양옆을_2_회복한다() {
    let (mut t, l, m, r) = row();
    for u in &mut t.me().board { u.hp -= 3 }
    t.play_at("galadhrim_line", 1);
    t.end();
    assert_eq!([l, m, r].map(|u| t.get(u).hp), [4, 4, 2]);
}
#[test]
fn 카잣둠의_북잡이는_내_턴이_끝날_때마다_양옆의_공격력을_1_올린다() {
    let (mut t, l, m, r) = row();
    t.play_at("khazad_drummer", 3);
    t.rounds(1);
    t.end();
    assert_eq!([l, m, r].map(|u| t.get(u).atk), [3, 3, 5]);
}
#[test]
fn 키리스_웅골의_감시자의_유언은_죽은_자리의_양옆에_2_2를_준다() {
    let mut t = arena();
    let [l, w, r, far] = [FILLER, "ungol_watcher", FILLER, FILLER].map(|id| t.put(1, id));
    t.unit_mut(w).unwrap().hp = 1;
    let a = t.put(0, FILLER);
    t.attack(a, on(w));
    assert_eq!([l, r, far].map(|u| t.stats(u)), [(5, 7), (5, 7), (3, 5)]);
}
#[test]
fn 감시자가_맨_끝에서_죽으면_이웃_하나만_강해진다() {
    let mut t = arena();
    let [w, r, far] = ["ungol_watcher", FILLER, FILLER].map(|id| t.put(1, id));
    t.unit_mut(w).unwrap().hp = 1;
    let a = t.put(0, FILLER);
    t.attack(a, on(w));
    assert_eq!([r, far].map(|u| t.stats(u)), [(5, 7), (3, 5)]);
}
