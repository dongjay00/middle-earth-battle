//! 대전 화면의 명세. 손가락과 시간만으로 화면을 다루고, 화면이 보여 주는 것을 확인한다.
use meb_app::battle::{Battle, Config, Id, Key, Mode, Outcome};
use meb_app::layout::Layout;
use meb_app::out::{Out, Sfx};
use meb_domain::ai::{Difficulty, choose_action};
use meb_domain::{CardId, GameState, HeroId, Ref, Rng, Setup, Winner, story::Chapter, tutorial};

const W: f32 = 866.0;

fn cards(ids: &[&str], n: usize) -> Vec<CardId> { ids.iter().cycle().take(n).map(|c| CardId::of(c)).collect() }

/// 덱 순서가 정해진 판. 내 손패는 mine 순서대로 들어온다.
fn config(mine: &[&str], theirs: &[&str]) -> Config {
    let setup = Setup { keep_order: true, ..Setup::new(["aragorn", "witchking"].map(HeroId::of), [cards(mine, 30), cards(theirs, 30)], 7) };
    Config::new(setup, Difficulty::Normal)
}

struct Table(Battle);

impl Table {
    /// 첫 카드 나누기가 끝나고 내가 움직일 수 있는 상태.
    fn new(mine: &[&str], theirs: &[&str]) -> Self { Self::on(Layout::new(W, 0.0, 0.0), mine, theirs) }
    fn on(l: Layout, mine: &[&str], theirs: &[&str]) -> Self {
        let mut t = Table(Battle::new(config(mine, theirs), l));
        t.settle();
        t
    }
    fn run(&mut self, seconds: f32) { for _ in 0..(seconds * 60.0) as usize { self.0.update(1.0 / 60.0) } }
    /// 연출이 모두 끝날 때까지.
    fn settle(&mut self) {
        for _ in 0..60 * 60 {
            self.0.update(1.0 / 60.0);
            if !self.0.busy { return }
        }
        panic!("연출이 끝나지 않는다");
    }
    /// 규칙이 허락하는 상태로 판을 고친다.
    fn edit(&mut self, f: impl FnOnce(&mut GameState)) {
        f(&mut self.0.real);
        self.0.view = self.0.real.clone();
        self.run(0.6);
    }
    fn hand(&self, i: usize) -> (f32, f32) { let n = self.0.view.players[0].hand.len(); let p = self.0.l.hand(i, n); (p.0, 385.0) }
    fn at(&self, r: Ref) -> (f32, f32) { self.0.spot(r) }
    fn drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.0.press(from.0, from.1, !self.0.l.desk);
        for i in 1..=10 {
            let k = i as f32 / 10.0;
            self.0.moved(from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
            self.0.update(1.0 / 60.0);
        }
        self.0.release(to.0, to.1);
    }
    fn tap(&mut self, at: (f32, f32)) { self.0.press(at.0, at.1, true); self.0.update(1.0 / 60.0); self.0.release(at.0, at.1) }
    fn end_turn(&mut self) { let b = self.0.l.end; self.tap((b[0] + b[2] / 2.0, b[1] + b[3] / 2.0)) }
    fn board(&self, p: usize) -> Vec<&'static str> { self.0.view.players[p].board.iter().map(|u| u.def().id).collect() }
    fn field(&self) -> (f32, f32) { (self.0.l.cx, self.0.l.row[0]) }
    fn toast(&self) -> &str { self.0.toast.as_ref().map_or("", |t| &t.0) }
    /// 이 이름표가 붙은 단추를 누른다.
    fn button(&mut self, label: &str) {
        let r = self.0.buttons().into_iter().find(|b| b.label == label).unwrap_or_else(|| panic!("{label} 단추가 없다")).rect;
        self.tap((r[0] + r[2] / 2.0, r[1] + r[3] / 2.0));
    }
}

// ─── 시작 ───────────────────────────────────────────────────

#[test]
fn 누가_먼저인지_알린_뒤_카드를_나눠_주고_내_차례가_된다() {
    let mut b = Battle::new(config(&["gondor_soldier"], &["mordor_orc"]), Layout::new(W, 0.0, 0.0));
    let (mut first, mut dealt, mut turn) = (false, false, false);
    for _ in 0..60 * 12 {
        b.update(1.0 / 60.0);
        first |= b.banner.as_ref().is_some_and(|x| x.text == "당신이 먼저 시작합니다");
        dealt |= first && b.deal.len() == 3;
        turn |= dealt && b.banner.as_ref().is_some_and(|x| x.text == "당신의 차례");
        if !b.busy { break }
    }
    assert!(first && dealt && turn);
    assert!(!b.busy && b.my_turn());
    assert_eq!(b.view.players[0].hand.len(), 4);
}

#[test]
fn 카드를_나눠_주는_동안_누르면_빨리_넘어간다() {
    let time = |tap: bool| {
        let mut b = Battle::new(config(&["gondor_soldier"], &["mordor_orc"]), Layout::new(W, 0.0, 0.0));
        let mut n = 0;
        while b.busy { b.update(1.0 / 60.0); n += 1; if tap && !b.deal.is_empty() { b.press(400.0, 200.0, true); b.release(400.0, 200.0) } }
        n
    };
    assert!(time(true) + 90 < time(false), "1.5초 넘게 줄어든다");
}

// ─── 카드 내기 ──────────────────────────────────────────────

#[test]
fn 손패를_끌어_전장에_놓으면_하수인이_나온다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    assert_eq!(t.board(0), ["gondor_soldier"]);
    assert_eq!(t.0.view.players[0].hope, 0);
}

#[test]
fn 놓은_자리에_따라_줄에서의_순서가_정해진다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.edit(|s| s.players[0].hope = 10);
    t.drag(t.hand(0), t.field());
    t.settle();
    let first = t.0.view.players[0].board[0].uid;
    t.drag(t.hand(0), (200.0, 236.0));
    t.settle();
    assert_eq!(t.0.view.players[0].board[1].uid, first);
}

#[test]
fn 손패에_되돌려_놓으면_내지_않는다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    let from = t.hand(0);
    t.0.press(from.0, from.1, true);
    t.0.moved(from.0, 230.0);
    t.0.moved(from.0, 380.0);
    t.0.release(from.0, 380.0);
    t.run(0.5);
    assert!(t.board(0).is_empty());
    assert_eq!(t.0.mode, Mode::Idle);
}

#[test]
fn 손패_위에서_옆으로_밀면_카드를_훑어본다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    let (a, b) = (t.hand(0), t.hand(2));
    t.0.press(a.0, a.1, true);
    let first = t.0.focus();
    t.0.moved(b.0, b.1);
    assert!(first.is_some() && t.0.focus().is_some() && t.0.focus() != first);
    t.0.release(b.0, b.1);
    t.run(0.5);
    assert!(t.board(0).is_empty());
}

#[test]
fn 희망이_모자라면_까닭을_알리고_카드는_손에_남는다() {
    let mut t = Table::new(&["boromir"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    assert_eq!(t.toast(), "희망이 부족합니다");
    t.run(0.5);
    assert_eq!(t.0.view.players[0].hand.len(), 4);
}

#[test]
fn 마우스로는_카드를_누른_뒤_전장을_눌러도_낼_수_있다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    let (c, f) = (t.hand(0), t.field());
    t.0.press(c.0, c.1, false);
    t.0.release(c.0, c.1);
    assert!(matches!(t.0.mode, Mode::Held { .. }));
    t.0.moved(f.0, f.1);
    t.0.press(f.0, f.1, false);
    t.0.release(f.0, f.1);
    t.settle();
    assert_eq!(t.board(0), ["gondor_soldier"]);
}

// ─── 대상 고르기 ────────────────────────────────────────────

#[test]
fn 대상이_있는_주문은_끌어서_대상에_놓는다() {
    let mut c = config(&["elbereth"], &["mordor_orc"]);
    c.setup.start_board[1] = cards(&["olog_hai"], 1);
    let mut t = Table(Battle::new(c, Layout::new(W, 0.0, 0.0)));
    t.settle();
    t.edit(|s| s.players[0].hope = 10);
    let troll = t.0.view.players[1].board[0];
    t.drag(t.hand(0), t.at(Ref::Unit(troll.uid)));
    t.settle();
    assert_eq!(t.0.view.unit(troll.uid).unwrap().hp, troll.hp - 3);
}

#[test]
fn 전장에_놓은_뒤_대상을_따로_눌러도_된다() {
    let mut t = Table::new(&["wall_archer"], &["mordor_orc"]);
    t.edit(|s| s.players[0].hope = 10);
    let hp = t.0.view.players[1].hero.hp;
    t.drag(t.hand(0), t.field());
    assert!(matches!(t.0.mode, Mode::Aim { .. }));
    assert!(t.0.targets().contains(&Ref::Hero(1)));
    t.tap(t.at(Ref::Hero(1)));
    t.settle();
    assert_eq!(t.0.view.players[1].hero.hp, hp - 1);
    assert_eq!(t.board(0), ["wall_archer"]);
}

#[test]
fn 대상을_고르다_빈_곳을_누르면_없던_일이_된다() {
    let mut t = Table::new(&["wall_archer"], &["mordor_orc"]);
    t.edit(|s| s.players[0].hope = 10);
    t.drag(t.hand(0), t.field());
    let before = t.0.real.clone();
    t.tap((60.0, 350.0));
    assert_eq!(t.0.mode, Mode::Idle);
    assert_eq!(t.0.real, before);
}

#[test]
fn 하수인을_끌어_적에게_놓으면_공격한다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    t.edit(|s| s.players[0].board[0].sleeping = false);
    let me = Ref::Unit(t.0.view.players[0].board[0].uid);
    let hp = t.0.view.players[1].hero.hp;
    t.drag(t.at(me), t.at(Ref::Hero(1)));
    t.settle();
    assert_eq!(t.0.view.players[1].hero.hp, hp - 1);
}

#[test]
fn 갓_나온_하수인을_누르면_왜_공격할_수_없는지_알린다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    t.tap(t.at(Ref::Unit(t.0.view.players[0].board[0].uid)));
    assert_eq!(t.toast(), "이번 턴에 소환되어 아직 공격할 수 없습니다");
    assert!(t.0.look.is_some(), "카드도 크게 보여 준다");
}

#[test]
fn 다른_것을_보던_중에도_영웅을_누르면_바로_설명이_나오고_다시_누르면_닫힌다() {
    use meb_app::battle::Look;
    let mut c = config(&["gondor_soldier"], &["mordor_orc"]);
    c.setup.start_board[1] = cards(&["olog_hai"], 1);
    let mut t = Table(Battle::new(c, Layout::new(W, 0.0, 0.0)));
    t.settle();
    t.tap(t.at(Ref::Unit(t.0.view.players[1].board[0].uid)));
    assert!(matches!(t.0.look, Some(Look::Card(..))));
    t.tap(t.at(Ref::Hero(1)));
    assert_eq!(t.0.look, Some(Look::Hero(1)));
    t.tap(t.at(Ref::Hero(1)));
    assert_eq!(t.0.look, None);
}

#[test]
fn 영웅_능력은_누르고_대상을_고른다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.edit(|s| { s.players[0].hope = 2; s.players[0].hero.hp = 20 });
    t.tap(t.0.l.power[0]);
    t.tap(t.at(Ref::Hero(0)));
    t.settle();
    assert_eq!(t.0.view.players[0].hero.hp, 22);
    t.tap(t.0.l.power[0]);
    assert_eq!(t.toast(), "이번 턴에 이미 사용했습니다");
}

// ─── 차례 ───────────────────────────────────────────────────

#[test]
fn 턴을_넘기면_상대가_스스로_두고_다시_내_차례가_온다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.end_turn();
    let mut mine = false;
    for _ in 0..60 * 30 { t.run(1.0 / 60.0); mine = t.0.my_turn(); if mine { break } }
    assert!(mine);
    assert_eq!(t.0.view.turns_taken, [2, 1]);
    assert!(!t.board(1).is_empty());
}

#[test]
fn 상대_차례에는_카드를_낼_수_없다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.end_turn();
    t.run(0.2);
    let before = t.0.real.clone();
    t.drag(t.hand(0), t.field());
    assert_eq!(t.0.real.players[0].hand, before.players[0].hand);
    assert_eq!(t.toast(), "상대의 턴입니다");
}

#[test]
fn 스페이스로_턴을_넘기고_이스케이프로_고르기를_그만둔다() {
    let mut t = Table::new(&["wall_archer"], &["mordor_orc"]);
    t.edit(|s| s.players[0].hope = 5);
    t.drag(t.hand(0), t.field());
    assert!(matches!(t.0.mode, Mode::Aim { .. }));
    t.0.key(Key::Escape);
    assert_eq!(t.0.mode, Mode::Idle);
    t.0.key(Key::Space);
    assert_eq!(t.0.real.active, 1);
}

// ─── 재생 ───────────────────────────────────────────────────

#[test]
fn 어떤_판이든_연출이_끝나면_화면과_실제_상태가_같고_끝까지_간다() {
    let decks = &meb_domain::deck::DECKS;
    std::thread::scope(|sc| for seed in 0..12u32 {
        sc.spawn(move || {
            let (a, b) = (&decks[seed as usize % decks.len()], &decks[(seed as usize * 3 + 1) % decks.len()]);
            let mut b = Battle::new(Config::new(Setup::new([a.hero(), b.hero()], [a.cards(), b.cards()], seed), Difficulty::Easy), Layout::new(W, 0.0, 0.0));
            let mut rng = Rng(seed);
            for _ in 0..60 * 60 * 40 {
                b.update(1.0 / 30.0);
                if b.over.is_some() { break }
                if b.busy { continue }
                assert_eq!(b.view, b.real);
                for (id, _) in b.movers.iter() {
                    if let Id::Unit(u) = id { assert!(b.view.unit(*u).is_some(), "사라진 하수인이 화면에 남았다") }
                }
                if b.real.active == 0 && b.real.winner.is_none() {
                    let a = choose_action(&b.real, Difficulty::Normal, &mut rng);
                    assert!(b.dispatch(a));
                }
            }
            assert!(b.over.is_some(), "{seed}번 판이 끝나지 않는다");
        });
    });
}

#[test]
fn 화면이_늦게_따라오는_동안에는_실제보다_앞선_것을_보여_주지_않는다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    assert_eq!(t.0.real.players[0].board.len(), 1);
    assert!(t.0.busy);
    t.settle();
    assert_eq!(t.0.view, t.0.real);
}

#[test]
fn 공격하면_소리와_진동이_난다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    t.edit(|s| s.players[0].board[0].sleeping = false);
    t.0.out.clear();
    let me = Ref::Unit(t.0.view.players[0].board[0].uid);
    t.drag(t.at(me), t.at(Ref::Hero(1)));
    t.settle();
    assert!(t.0.out.iter().any(|o| matches!(o, Out::Sound(Sfx::Whoosh, _))));
    assert!(t.0.out.iter().any(|o| matches!(o, Out::Sound(Sfx::Hit, _))));
    assert!(t.0.out.iter().any(|o| matches!(o, Out::Haptic(_))));
}

// ─── 끝 ─────────────────────────────────────────────────────

fn won() -> Table {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    t.edit(|s| { s.players[0].board[0].sleeping = false; s.players[1].hero.hp = 1 });
    let me = Ref::Unit(t.0.view.players[0].board[0].uid);
    t.drag(t.at(me), t.at(Ref::Hero(1)));
    t.run(6.0);
    t
}

#[test]
fn 이긴_뒤_다시_하기를_눌러도_승리로_남는다() {
    let mut t = won();
    assert_eq!(t.0.real.winner, Some(Winner::Player(0)));
    assert_eq!(t.0.over, Some(Outcome::Win));
    t.button("다시 하기");
    let exit = t.0.exit.unwrap();
    assert_eq!(exit.outcome, Some(Outcome::Win));
    assert!(exit.again);
}

#[test]
fn 나가기는_한_번_더_묻고_포기로_나간다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    let m = t.0.l.menu;
    t.tap((m[0] + 20.0, m[1] + 10.0));
    assert!(t.0.exit.is_none());
    t.button("계속 싸우기");
    assert!(t.0.buttons().is_empty());
    t.tap((m[0] + 20.0, m[1] + 10.0));
    t.button("나가기");
    assert_eq!(t.0.exit.unwrap().outcome, None);
}

#[test]
fn 묻는_창이_떠_있으면_뒤의_전장은_눌리지_않는다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    let m = t.0.l.menu;
    t.tap((m[0] + 20.0, m[1] + 10.0));
    t.drag(t.hand(0), t.field());
    t.run(0.5);
    assert!(t.board(0).is_empty());
}

// ─── 스토리와 튜토리얼 ──────────────────────────────────────

#[test]
fn 버티는_장은_남은_턴을_보여_준다() {
    let c = Chapter::find("helm").unwrap();
    let turns = meb_domain::story::rules(c.id).unwrap().survive.unwrap().turns;
    let mut t = Table(Battle::new(Config::chapter(c, 3), Layout::new(W, 0.0, 0.0)));
    t.settle();
    assert_eq!(t.0.turns_left(), Some(turns));
}

#[test]
fn 튜토리얼은_안내대로만_움직이고_끝까지_따라갈_수_있다() {
    let mut t = Table(Battle::new(Config::tutorial(), Layout::new(W, 0.0, 0.0)));
    t.settle();
    assert_eq!(t.0.coach().unwrap().id, "welcome");
    // 읽는 단계에서는 카드를 낼 수 없다
    t.drag(t.hand(0), t.field());
    t.run(0.5);
    assert!(t.board(0).is_empty());

    let mut seen = Vec::new();
    for _ in 0..3000 {
        if !t.0.my_turn() { t.run(0.1); continue }
        let Some(step) = t.0.coach() else { t.run(0.1); continue };
        if seen.last() != Some(&step.id) { seen.push(step.id) }
        match step.wait {
            tutorial::Wait::Tap => t.button("다음"),
            tutorial::Wait::Free => break,
            tutorial::Wait::Act { .. } => {
                let a = meb_domain::legal_actions(&t.0.real).into_iter().find(|a| step.allows(&t.0.real, *a)).unwrap();
                assert!(t.0.dispatch(a));
                t.settle();
            }
        }
    }
    let all: Vec<_> = tutorial::STEPS.iter().map(|s| s.id).collect();
    assert_eq!(seen, all);
    t.button("알겠어요");
    assert!(t.0.coach().is_none());
}

#[test]
fn 튜토리얼에서_안내와_다른_것을_하면_힌트를_준다() {
    let mut t = Table(Battle::new(Config::tutorial(), Layout::new(W, 0.0, 0.0)));
    t.settle();
    while matches!(t.0.coach().unwrap().wait, tutorial::Wait::Tap) { t.button("다음") }
    t.end_turn();
    assert_eq!(t.0.real.active, 0);
    assert_eq!(t.toast(), "곤도르 보병을 전장으로 끌어다 놓으세요");
}

// ─── 배치 ───────────────────────────────────────────────────

#[test]
fn 어떤_화면_비율에서도_조각이_안전_영역_안에_놓인다() {
    for (w, l, r) in [(866.0, 59.0, 34.0), (711.0, 0.0, 0.0), (533.0, 0.0, 0.0), (980.0, 40.0, 40.0)] {
        let l_ = Layout::new(w, l, r);
        assert!(l_.mat[0] >= l && l_.mat[0] + l_.mat[2] <= w - r);
        assert!(l_.end[0] + l_.end[2] <= w - r && l_.menu[0] >= l);
        for i in 0..7 {
            let (x, _) = l_.unit(0, i, 7, None);
            assert!(x - 30.0 >= l_.mat[0] && x + 30.0 <= l_.mat[0] + l_.mat[2], "{w}: {x}");
        }
        for i in 0..10 { let (x, _, _) = l_.hand(i, 10); assert!(x > l && x < w - r) }
    }
}

#[test]
fn 화면_크기가_바뀌어도_하던_판은_이어진다() {
    let mut t = Table::new(&["gondor_soldier"], &["mordor_orc"]);
    t.0.relayout(Layout::new(600.0, 0.0, 0.0));
    t.run(0.5);
    t.drag(t.hand(0), t.field());
    t.settle();
    assert_eq!(t.board(0), ["gondor_soldier"]);
}

#[test]
fn 전투가_시작된_뒤에는_글자_말고는_새로_굽지_않는다() {
    use meb_app::{paint::Canvas, sprites::{Key as Pic, Sprites}};
    let (first, second) = (&meb_domain::deck::DECKS[1], &meb_domain::deck::DECKS[2]);
    for l in [Layout::new(W, 0.0, 0.0), Layout::desk(711.2)] {
        let mut b = Battle::new(Config::new(Setup::new([first.hero(), second.hero()], [first.cards(), second.cards()], 3), Difficulty::Normal), l.clone());
        let mut s = Sprites::new(0.5, l);
        let mut todo = b.pictures();
        while !todo.is_empty() { s.prepare(&mut todo) }
        let ready: std::collections::HashSet<_> = s.keys().cloned().collect();
        let mut rng = Rng(3);
        for _ in 0..60 * 900 {
            b.update(1.0 / 60.0);
            if b.over.is_some() { break }
            if b.my_turn() { let a = choose_action(&b.real, Difficulty::Easy, &mut rng); b.dispatch(a); }
            b.draw(&mut Canvas { f: &mut meb_render::Frame::default(), s: &mut s });
            s.atlas.pending.clear();
        }
        assert!(b.over.is_some(), "끝까지 간다");
        let late: Vec<_> = s.keys().filter(|k| !ready.contains(k) && !matches!(k, Pic::Label(_) | Pic::Box(..))).collect();
        assert!(late.is_empty(), "{late:?}");
    }
}

// ─── PC 화면 ───

fn pc(mine: &[&str], theirs: &[&str]) -> Table { Table::on(Layout::desk(711.2), mine, theirs) }
impl Table {
    fn click(&mut self, at: (f32, f32)) { self.0.press(at.0, at.1, false); self.run(0.05); self.0.release(at.0, at.1) }
    fn hover(&mut self, at: (f32, f32)) { self.0.by_mouse(); self.0.moved(at.0, at.1); self.run(0.6) }
}

#[test]
fn 피시에서는_전장이_가운데에_있고_조각이_서로_겹치지_않는다() {
    for w in [711.2, 800.0, 950.0, 1422.0] {
        let l = Layout::desk(w);
        assert!((l.cx - w / 2.0).abs() < 0.1 && (l.mat[0] + l.mat[2] / 2.0 - w / 2.0).abs() < 0.1);
        assert!(l.end[0] >= l.mat[0] + l.mat[2] - 18.0 && l.end[0] + l.end[2] <= w);
        for i in 0..7 { let (x, _) = l.unit(0, i, 7, None); assert!(x - 25.0 >= l.mat[0] && x + 25.0 <= l.mat[0] + l.mat[2]) }
        let gap = l.unit(0, 1, 7, None).0 - l.unit(0, 0, 7, None).0;
        assert!(gap >= 112.0 * l.s.unit, "하수인이 겹치지 않는다");
        for i in 0..10 { let (x, _, _) = l.hand(i, 10); assert!(x > l.hope_box(0)[0] + l.hope_box(0)[2] && x < l.deck[0].0, "{w}: {x}") }
    }
}

#[test]
fn 피시에서도_끌거나_눌러서_카드를_낸다() {
    let mut t = pc(&["gondor_soldier"], &["mordor_orc"]);
    t.click(t.hand(0));
    t.click(t.field());
    t.settle();
    assert_eq!(t.board(0), ["gondor_soldier"]);
    let mut t = pc(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    assert_eq!(t.board(0), ["gondor_soldier"]);
}

#[test]
fn 피시에서는_턴을_넘기고_상대_차례를_지나_공격할_수_있다() {
    let mut t = pc(&["gondor_soldier"], &["mordor_orc"]);
    t.drag(t.hand(0), t.field());
    t.settle();
    t.end_turn();
    for _ in 0..60 * 60 { t.0.update(1.0 / 60.0); if t.0.my_turn() { break } }
    let me = Ref::Unit(t.0.view.players[0].board[0].uid);
    t.hover(t.at(me));
    assert!(t.0.hot(), "공격할 수 있는 하수인은 손 모양이 된다");
    let foe = Ref::Unit(t.0.view.players[1].board[0].uid);
    t.drag(t.at(me), t.at(foe));
    assert!(t.0.busy, "공격이 시작된다");
}

#[test]
fn 손패에_마우스를_올리면_옆에_크게_보인다() {
    let mut t = pc(&["gondor_soldier"], &["mordor_orc"]);
    t.hover(t.hand(1));
    assert_eq!(t.0.focus(), Some(t.0.view.players[0].hand[1].uid));
    assert_eq!(t.0.shown_large().map(|c| c.def().id), Some("gondor_soldier"));
    assert!(t.0.hot());
    t.hover((t.0.l.cx, 200.0));
    assert!(t.0.shown_large().is_none() && !t.0.hot());
}

#[test]
fn 피시에서_오른쪽_단추는_고르기를_그만둔다() {
    let mut t = pc(&["gondor_soldier"], &["mordor_orc"]);
    t.click(t.hand(0));
    assert!(matches!(t.0.mode, Mode::Held { .. }));
    t.0.cancel();
    assert_eq!(t.0.mode, Mode::Idle);
}

#[test]
fn 피시에서도_튜토리얼_안내가_화면_안에_있다() {
    let mut b = Battle::new(Config::tutorial(), Layout::desk(711.2));
    while b.busy { b.update(1.0 / 60.0) }
    let mut seen = 0;
    while let Some(s) = b.coach() {
        let r = b.coach_rect().unwrap();
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= 711.2 && r[1] + r[3] <= 400.0, "{}: {r:?}", s.title);
        if !matches!(s.wait, tutorial::Wait::Tap) { break }
        let n = b.buttons()[1].rect;
        b.press(n[0] + 3.0, n[1] + 3.0, false);
        b.release(n[0] + 3.0, n[1] + 3.0);
        seen += 1;
    }
    assert!(seen > 0);
}
