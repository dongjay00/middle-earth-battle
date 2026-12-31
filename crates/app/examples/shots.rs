//! Screenshots of the battle in typical situations, without a GPU:
//! cargo run --profile fast -p meb-app --example shots -- <folder> [width] [height] [pc]
use meb_app::{battle::{Battle, Config}, layout::Layout, menu::{Menus, Place}, paint::Canvas, save::{Data, Deck}, sprites::Sprites};
use meb_domain::{Action, HeroId, Ref, Setup, ai::{Difficulty, choose_action}, legal_actions, story::Chapter, tutorial::Wait};
use meb_render::{Frame, soft::Soft};

struct Shots { dir: String, w: u32, h: u32, s: Sprites, soft: Soft, l: Layout }
impl Shots {
    fn menu(&mut self, m: &mut Menus, name: &str) {
        for _ in 0..90 { m.update(1.0 / 60.0) }
        self.s.patient = false;
        let mut f = Frame::default();
        m.page.draw(&mut Canvas { f: &mut f, s: &mut self.s });
        self.soft.upload(&mut self.s.atlas);
        self.soft.render(&f, (self.l.w, 400.0), self.w, self.h).save_png(format!("{}/{name}.png", self.dir)).unwrap();
    }
    fn save(&mut self, b: &Battle, name: &str) {
        let mut f = Frame::default();
        b.draw(&mut Canvas { f: &mut f, s: &mut self.s });
        self.soft.upload(&mut self.s.atlas);
        self.soft.render(&f, (self.l.w, 400.0), self.w, self.h).save_png(format!("{}/{name}.png", self.dir)).unwrap();
    }
}
fn run(b: &mut Battle, s: f32) { for _ in 0..(s * 60.0) as usize { b.update(1.0 / 60.0) } }
fn settle(b: &mut Battle) { while b.busy { b.update(1.0 / 60.0) } run(b, 0.4) }

fn main() {
    let mut a = std::env::args().skip(1);
    let dir = a.next().expect("a folder to write to");
    let w: u32 = a.next().map_or(1300, |v| v.parse().unwrap());
    let h: u32 = a.next().map_or(600, |v| v.parse().unwrap());
    let px = h as f32 / 400.0;
    let pc = a.next().is_some();
    let l = if pc { Layout::desk(w as f32 / px) } else { Layout::new(w as f32 / px, if w > 2 * h { 59.0 } else { 0.0 }, if w > 2 * h { 34.0 } else { 0.0 }) };
    let mut z = Shots { dir, w, h, s: Sprites::new(px, l.clone()), soft: Soft::default(), l: l.clone() };
    let deck = |id: &str| meb_domain::deck::DeckDef::find(id).unwrap_or(&meb_domain::deck::DECKS[0]).cards();

    let first = &meb_domain::deck::DECKS;
    let mut b = Battle::new(Config::new(Setup { first: 1, ..Setup::new(["aragorn", "witchking"].map(HeroId::of), [deck(first[0].id), deck(first[2].id)], 11) }, Difficulty::Normal), l.clone());
    run(&mut b, 1.0); z.save(&b, "1-first");
    run(&mut b, 3.2); z.save(&b, "2-deal");
    settle(&mut b);
    let mut rng = meb_domain::Rng(3);
    let mut cast = false;
    while !cast && b.over.is_none() {
        b.update(1.0 / 60.0);
        if !cast && b.real.turn > 5 && b.cast.is_some_and(|c| c.player == 1) { cast = true; run(&mut b, 0.5); z.save(&b, "3-foe-plays") }
        if b.my_turn() { let a = choose_action(&b.real, Difficulty::Normal, &mut rng); b.dispatch(a); }
    }
    let mut cfg = Config::new(Setup::new(["aragorn", "witchking"].map(HeroId::of), [deck(first[0].id), deck(first[2].id)], 5), Difficulty::Normal);
    cfg.setup.start_board = [["boromir", "gondor_soldier", "olog_hai"], ["olog_hai", "mordor_orc", "olog_hai"]].map(|b| b.iter().map(|c| meb_domain::CardId::of(c)).collect());
    let mut b = Battle::new(cfg, l.clone());
    settle(&mut b);
    b.dispatch(Action::End);
    while !b.my_turn() { b.update(1.0 / 60.0) }
    run(&mut b, 0.5); z.save(&b, "4-board");
    if let Some(Action::Attack { attacker, target }) = legal_actions(&b.real).into_iter().find(|a| matches!(a, Action::Attack { .. })) {
        let (p, q) = (b.spot(Ref::Unit(attacker)), b.spot(target));
        b.press(p.0, p.1, true); b.moved(q.0, q.1); run(&mut b, 0.1); z.save(&b, "5-aim");
        b.release(q.0, q.1); run(&mut b, 0.36); z.save(&b, "6-hit");
        settle(&mut b);
    }
    let (x, _, _) = l.hand(1, b.view.players[0].hand.len());
    if pc {
        // what the mouse does by resting
        for (p, name) in [((x, 385.0), "7-focus"), (b.spot(Ref::Unit(b.view.players[0].board[0].uid)), "7-unit")] { b.by_mouse(); b.moved(p.0, p.1); run(&mut b, 0.6); z.save(&b, name) }
        b.away();
    } else { b.press(x, 385.0, true); run(&mut b, 0.4); z.save(&b, "7-focus"); b.release(x, 385.0); run(&mut b, 0.4) }
    if let Some(u) = b.view.players[1].board.first() { let p = b.spot(Ref::Unit(u.uid)); b.press(p.0, p.1, true); b.release(p.0, p.1); run(&mut b, 0.2); z.save(&b, "8-look") }
    let p = l.hero[1]; b.press(p.0, p.1, true); b.release(p.0, p.1); z.save(&b, "9-hero");
    b.cancel(); b.ask_quit = true; z.save(&b, "10-quit");

    let cleared = meb_domain::story::CHAPTERS[..6].iter().map(|c| c.id.to_string()).collect();
    let own = Deck { id: "d1".into(), name: "숲의 노래".into(), faction: meb_domain::Faction::Elves, hero: HeroId::of("elrond_hero"), cards: first[1].cards() };
    let mut m = Menus::new(Data { cleared, wins: 12, losses: 7, decks: vec![own], sound: true }, l.clone(), 1);
    z.menu(&mut m, "20-menu");
    if pc { m.hover(Some((l.w / 2.0, 230.0))); z.menu(&mut m, "20-menu-hover"); m.hover(None) }
    for (p, name) in [(Place::Versus, "21-versus"), (Place::Decks, "22-decks"), (Place::Collection, "23-collection"), (Place::Credits, "24-credits"), (Place::Story, "25-story")] { m.go(p); z.menu(&mut m, name) }
    m.picked = Some(6); z.menu(&mut m, "26-chapter");
    let id = meb_domain::story::CHAPTERS[6].id;
    m.go(Place::Talk { chapter: id, after: false }); m.line = 1; z.menu(&mut m, "27-talk");
    m.go(Place::Collection); m.big = Some(meb_domain::CardId::of("gimli")); z.menu(&mut m, "28-big");

    let mut t = Battle::new(Config::tutorial(), l.clone());
    settle(&mut t); z.save(&t, "11-coach");
    while matches!(t.coach().unwrap().wait, Wait::Tap) { let r = t.buttons()[1].rect; t.press(r[0] + 5.0, r[1] + 5.0, true); t.release(r[0], r[1]) }
    run(&mut t, 0.2); z.save(&t, "12-coach-act");

    let mut c = Battle::new(Config::chapter(Chapter::find("helm").unwrap(), 2), l.clone());
    settle(&mut c);
    c.real.players[0].corruption = 6; c.real.players[0].hero.armor = 4; c.view = c.real.clone();
    c.view.players[1].board.iter_mut().for_each(|u| u.stunned = true);
    z.save(&c, "13-story");
    c.real.players[1].hero.hp = 0; c.real.players[0].hand.clear();
    c.dispatch(Action::End); run(&mut c, 9.0); z.save(&c, "14-over");
    }
