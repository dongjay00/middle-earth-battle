use crate::helpers::*;
use Keyword::*;

fn with(t: &mut Table, p: PlayerId, id: &str, k: &[Keyword]) -> Uid {
    let u = t.put(p, id);
    t.unit_mut(u).unwrap().keywords = Keywords::of(k);
    u
}

// ─── 공격 ───
#[test]
fn 하수인끼리_싸우면_서로의_공격력만큼_동시에_피해를_주고받는다() {
    let mut t = arena();
    let (a, b) = (t.put(0, "dunlending"), t.put(1, "uruk_warrior")); // 3/3, 3/4
    assert!(t.attack(a, on(b)));
    assert!(t.dead(a));
    assert_eq!(t.get(b).hp, 1);
}
#[test]
fn 영웅을_공격하면_반격을_받지_않는다() {
    let mut t = arena();
    let a = t.put(0, "dunlending");
    t.attack(a, hero(1));
    assert_eq!((t.foe().hero.hp, t.get(a).hp), (27, 3));
}
#[test]
fn 하수인은_한_턴에_한_번만_공격한다() {
    let mut t = arena();
    let a = t.put(0, "dunlending");
    assert!(t.attack(a, hero(1)));
    assert!(!t.attack(a, hero(1)));
    t.rounds(1);
    assert!(t.attack(a, hero(1)));
}
#[test]
fn 공격력이_0이거나_잠든_하수인은_공격할_수_없다() {
    let mut t = arena();
    let pony = t.put(0, "bill_pony");
    assert!(!t.ready(pony));
    let u = t.put(0, "dunlending");
    t.unit_mut(u).unwrap().sleeping = true;
    assert!(!t.ready(u));
}
#[test]
fn 방어도는_영웅이_받는_피해를_먼저_흡수한다() {
    let mut t = arena();
    t.foe().hero.armor = 2;
    let a = t.put(0, "olog_hai");
    t.attack(a, hero(1));
    assert_eq!((t.foe().hero.armor, t.foe().hero.hp), (0, 26));
}

// ─── 방패벽 ───
#[test]
fn 방패벽이_있으면_그_하수인부터_공격해야_한다() {
    let mut t = arena();
    let (a, g, o) = (t.put(0, "dunlending"), t.put(1, "gondor_soldier"), t.put(1, FILLER));
    assert_eq!(t.targets(a), [on(g)]);
    assert!(!t.attack(a, hero(1)));
    assert!(!t.attack(a, on(o)));
    assert!(t.attack(a, on(g)));
}
#[test]
fn 은신한_방패벽은_작동하지_않는다() {
    let mut t = arena();
    let a = t.put(0, "dunlending");
    with(&mut t, 1, "gondor_soldier", &[Guard, Stealth]);
    assert_eq!(t.targets(a), [hero(1)]);
}
#[test]
fn 주문은_방패벽을_무시한다() {
    let mut t = arena();
    t.put(1, "gondor_soldier");
    t.play_on("grond", hero(1));
    assert_eq!(t.foe().hero.hp, 25);
}

// ─── 돌격과 기습 ───
#[test]
fn 돌격_하수인은_소환된_턴에_영웅도_공격한다() {
    let mut t = arena();
    t.play("rohan_rider");
    let u = t.first(0).uid;
    assert!(t.attack(u, hero(1)));
}
#[test]
fn 기습_하수인은_소환된_턴에_하수인만_공격한다() {
    let mut t = arena();
    let foe = t.put(1, FILLER);
    t.play("warg_rider");
    let u = t.first(0).uid;
    assert_eq!(t.targets(u), [on(foe)]);
    assert!(!t.attack(u, hero(1)));
    assert!(t.attack(u, on(foe)));
}
#[test]
fn 기습_하수인도_다음_턴부터는_영웅을_공격한다() {
    let mut t = arena();
    t.play("warg_rider");
    t.rounds(1);
    let u = t.first(0).uid;
    assert!(t.attack(u, hero(1)));
}

// ─── 가호 ───
#[test]
fn 가호는_처음_받는_피해를_막고_사라진다() {
    let mut t = arena();
    let (w, a) = (t.put(1, "lorien_sentry"), t.put(0, "dunlending"));
    t.attack(a, on(w));
    assert_eq!(t.get(w).hp, 1);
    assert!(!t.get(w).has(Ward));
    assert_eq!(t.get(a).hp, 2); // 반격은 그대로 받는다
}
#[test]
fn 범위_피해도_가호가_한_번_막는다() {
    let mut t = arena();
    let w = t.put(1, "haldir");
    t.play("orodruin");
    assert_eq!(t.get(w).hp, 4);
    assert!(!t.get(w).has(Ward));
}
#[test]
fn 처치_효과는_가호를_무시한다() {
    let mut t = arena();
    let w = t.put(1, "haldir");
    t.play_on("morgul_blade", on(w));
    assert!(t.dead(w));
}

// ─── 은신 ───
#[test]
fn 은신한_적은_공격이나_주문의_대상이_될_수_없다() {
    let mut t = arena();
    let (st, a) = (t.put(1, "ithilien_ranger"), t.put(0, "dunlending"));
    assert_eq!(t.targets(a), [hero(1)]);
    assert!(valid_targets(&t, 0, &TargetSpec::new(TargetKind::EnemyUnit)).is_empty());
    assert!(!t.try_play("morgul_blade", Some(on(st)), None));
}
#[test]
fn 자신의_은신_하수인은_자기_주문의_대상이_된다() {
    let mut t = arena();
    let st = t.put(0, "ithilien_ranger");
    assert_eq!(valid_targets(&t, 0, &TargetSpec::new(TargetKind::FriendlyUnit)), [on(st)]);
}
#[test]
fn 은신_하수인이_공격하면_은신이_풀린다() {
    let mut t = arena();
    let st = t.put(0, "ithilien_ranger");
    t.attack(st, hero(1));
    assert!(!t.get(st).has(Stealth));
}
#[test]
fn 범위_피해는_은신_하수인에게도_들어간다() {
    let mut t = arena();
    let st = t.put(1, "ithilien_ranger");
    t.play("orodruin");
    assert!(t.dead(st));
}

// ─── 모르굴 독 ───
#[test]
fn 독에_피해를_입은_하수인은_체력과_상관없이_처치된다() {
    let mut t = arena();
    let (n, big) = (t.put(0, "nazgul"), t.put(1, "olog_hai"));
    t.attack(n, on(big));
    assert!(t.dead(big) && t.dead(n));
}
#[test]
fn 방어하는_쪽의_독도_공격자를_처치한다() {
    let mut t = arena();
    let (big, n) = (t.put(0, "olog_hai"), t.put(1, "nazgul"));
    t.attack(big, on(n));
    assert!(t.dead(big));
}
#[test]
fn 가호가_피해를_막으면_독도_통하지_않는다() {
    let mut t = arena();
    let (n, w) = (t.put(0, "nazgul"), t.put(1, "haldir"));
    t.attack(n, on(w));
    assert!(!t.dead(w));
}
#[test]
fn 독은_영웅에게는_추가_효과가_없다() {
    let mut t = arena();
    let n = t.put(0, "nazgul");
    t.attack(n, hero(1));
    assert_eq!(t.foe().hero.hp, 28);
}

// ─── 기절 ───
#[test]
fn 기절한_하수인은_다음_자기_턴을_쉬고_그_턴이_끝나면_풀린다() {
    let mut t = arena();
    let u = t.put(1, "dunlending");
    t.play_on("shelob", on(u));
    assert!(t.get(u).stunned);
    t.end();
    assert!(!t.ready(u));
    t.end();
    assert!(!t.get(u).stunned);
    t.end();
    assert!(t.ready(u));
}
