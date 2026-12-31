//! 메뉴, 대전 설정, 덱 편집기, 도감, 스토리의 명세. 화면에 보이는 이름을 눌러서 다룬다.
use meb_app::battle::{Exit, Outcome};
use meb_app::layout::{H, Layout};
use meb_app::menu::{Fight, Menus, Place, TUTORIAL};
use meb_app::out::{Mood, Out};
use meb_app::save::{Data, Deck};
use meb_app::update::{DESKTOP, Device, newer};
use meb_domain::{CardId, Faction, HeroId, ai::Difficulty, deck::DECKS, story::CHAPTERS};

struct Player(Menus);
impl Player {
    fn new(data: Data) -> Self { Self::on(data, Layout::new(866.0, 0.0, 0.0)) }
    fn on(data: Data, l: Layout) -> Self { let mut p = Player(Menus::new(data, l, 7)); p.wait(1.0); p }
    fn wait(&mut self, s: f32) { for _ in 0..(s * 60.0).ceil() as usize { self.0.update(1.0 / 60.0) } }
    fn find(&self, name: &str) -> Option<(f32, f32)> {
        let hits = &self.0.page.hits;
        let h = hits.iter().rev().find(|h| h.name == name).or_else(|| hits.iter().rev().find(|h| h.name.contains(name)))?;
        Some((h.rect[0] + h.rect[2] / 2.0, h.rect[1] + h.rect[3] / 2.0))
    }
    fn tap(&mut self, name: &str) {
        // 보이지 않으면 밀어 내려 찾는다
        for _ in 0..80 {
            if self.find(name).is_some() { break }
            for a in self.0.page.areas.clone() { self.0.wheel(a.rect[0] + 5.0, a.rect[1] + 5.0, 40.0) }
        }
        let (x, y) = self.find(name).unwrap_or_else(|| panic!("'{name}'이(가) 없다: {:?}", self.0.page.hits.iter().map(|h| &h.name).collect::<Vec<_>>()));
        self.0.press(x, y);
        self.wait(0.05);
        self.0.release(x, y);
        self.wait(0.05);
    }
    fn hold(&mut self, name: &str) {
        let (x, y) = self.find(name).unwrap();
        self.0.press(x, y);
        self.wait(0.5);
        self.0.release(x, y);
        self.wait(0.05);
    }
    fn says(&self, text: &str) -> bool { self.0.page.texts.iter().any(|t| t.contains(text)) }
    fn saved(&mut self) -> Option<Data> { std::mem::take(&mut self.0.out).iter().rev().find_map(|o| if let Out::Save(s) = o { Some(Data::parse(s)) } else { None }) }
}
fn fresh() -> Player { Player::new(Data::default()) }
fn elf_deck() -> Deck { Deck { id: "d1".into(), name: "숲의 노래".into(), faction: Faction::Elves, hero: HeroId::of("elrond_hero"), cards: DECKS[1].cards() } }
const WON: Exit = Exit { outcome: Some(Outcome::Win), again: false };

// ─── 저장 ───

#[test]
fn 저장한_것을_그대로_다시_읽는다() {
    let d = Data { cleared: vec!["shire".into()], wins: 3, losses: 2, decks: vec![elf_deck()], sound: false };
    assert_eq!(Data::parse(&d.json()), d);
}

#[test]
fn 일점대_앱이_저장한_것을_읽는다() {
    let d = Data::parse(r#"{"progress":{"cleared":["tutorial"],"wins":5,"losses":4},"decks":[{"id":"d9","name":"내 덱","faction":"dwarves","hero":"없는영웅","cards":["gimli","없는카드","gimli"]}],"sound":true}"#);
    assert_eq!((d.wins, d.losses, d.has_cleared(TUTORIAL)), (5, 4, true));
    assert_eq!(d.decks[0].hero, DECKS.iter().find(|x| x.faction == Faction::Dwarves).unwrap().hero(), "모르는 영웅은 기본 영웅으로");
    assert_eq!(d.decks[0].cards, [CardId::of("gimli"); 2], "모르는 카드는 뺀다");
}

#[test]
fn 일점대_웹에서_옮겨_온_것은_빠진_칸이_있어도_읽는다() {
    assert_eq!(Data::parse(r#"{"sound":true}"#), Data::default());
    let d = Data::parse(r#"{"progress":{"cleared":["x"],"wins":1,"losses":0},"sound":false}"#);
    assert_eq!((d.wins, d.sound, d.decks.len()), (1, false, 0));
}

#[test]
fn 망가진_저장_파일로도_시작할_수_있다() {
    for s in ["", "{", "null", "[]", r#"{"progress":7,"decks":[1,{"id":3}],"sound":"x"}"#] { assert_eq!(Data::parse(s), Data::default(), "{s}") }
}

// ─── 메뉴 ───

#[test]
fn 메뉴에서_모든_화면에_갔다가_돌아온다() {
    for (name, place) in [("스토리", Place::Story), ("1인 대전", Place::Versus), ("덱 편집", Place::Decks), ("카드 도감", Place::Collection), ("그림 출처", Place::Credits)] {
        let mut p = fresh();
        p.tap(name);
        assert_eq!(p.0.at, place);
        p.tap("돌아가기");
        assert_eq!(p.0.at, Place::Menu);
        p.tap(name);
        p.0.back();
        assert_eq!(p.0.at, Place::Menu, "뒤로 단추로도 돌아온다");
    }
}

#[test]
fn 메뉴에서_뒤로를_누르면_앱을_나간다() {
    let mut p = fresh();
    p.0.back();
    assert!(p.0.out.contains(&Out::Leave));
}

#[test]
fn 소리를_끄면_저장한다() {
    let mut p = fresh();
    p.tap("소리 켜짐");
    assert!(!p.saved().unwrap().sound);
    assert!(p.find("소리 꺼짐").is_some());
}

#[test]
fn 누른_뒤_다른_데서_떼면_아무_일도_없다() {
    let mut p = fresh();
    let (x, y) = p.find("스토리").unwrap();
    p.0.press(x, y);
    p.0.moved(x, y + 150.0);
    p.0.release(x, y + 150.0);
    assert_eq!(p.0.at, Place::Menu);
}

#[test]
fn 튜토리얼을_마치면_완료로_남고_전적에는_들어가지_않는다() {
    let mut p = fresh();
    p.tap("튜토리얼");
    let f = p.0.fight.take().unwrap();
    assert!(f.config(1).tutorial);
    assert!(p.0.finished(f, WON).is_none());
    let d = p.saved().unwrap();
    assert_eq!((d.has_cleared(TUTORIAL), d.wins), (true, 0));
    assert!(p.says("완료"));
}

// ─── 1인 대전 ───

#[test]
fn 고른_대로_대전이_시작된다() {
    let mut p = Player::new(Data { decks: vec![elf_deck()], ..Data::default() });
    p.tap("1인 대전");
    for name in ["첫째 자손", "숲의 노래", "모르도르", "어려움", "상대가 먼저", "40", "전투 시작"] { p.tap(name) }
    let Some(Fight::Quick(s, level)) = p.0.fight.take() else { panic!() };
    assert_eq!(s.heroes[0], HeroId::of("elrond_hero"), "내 덱을 고르면 그 덱의 영웅이 나온다");
    assert!(DECKS[2].heroes.contains(&s.heroes[1].def().id));
    assert_eq!((s.decks[1].clone(), s.first, s.hero_hp, level), (DECKS[2].cards(), 1, [Some(40); 2], Difficulty::Hard));
    assert_eq!(s.decks[0], elf_deck().cards);
}

#[test]
fn 완성되지_않은_덱은_대전에_나오지_않는다() {
    let mut d = elf_deck();
    d.cards.pop();
    let mut p = Player::new(Data { decks: vec![d], ..Data::default() });
    p.tap("1인 대전");
    p.tap("첫째 자손");
    assert!(p.find("숲의 노래").is_none());
}

#[test]
fn 이긴_뒤_다시_하면_승리로_남고_같은_상대와_다시_겨룬다() {
    let mut p = fresh();
    p.tap("1인 대전");
    p.tap("전투 시작");
    let f = p.0.fight.take().unwrap();
    let foe = f.config(1).setup.heroes[1];
    let again = p.0.finished(f, Exit { outcome: Some(Outcome::Win), again: true }).unwrap();
    assert_eq!(again.config(2).setup.heroes[1], foe);
    assert_eq!((p.0.data.wins, p.0.data.losses), (1, 0));
}

#[test]
fn 대전을_포기하면_패배로_남고_무승부는_남지_않는다() {
    let mut p = fresh();
    let fight = |p: &mut Player| { p.0.go(Place::Versus); p.tap("전투 시작"); p.0.fight.take().unwrap() };
    let f = fight(&mut p);
    p.0.finished(f, Exit { outcome: None, again: false });
    assert_eq!((p.0.data.wins, p.0.data.losses), (0, 1));
    let f = fight(&mut p);
    p.0.finished(f, Exit { outcome: Some(Outcome::Draw), again: false });
    assert_eq!((p.0.data.wins, p.0.data.losses), (0, 1));
}

#[test]
fn 덱_보기는_아무_곳이나_누르면_닫히고_뒤의_것은_눌리지_않는다() {
    let mut p = fresh();
    p.tap("1인 대전");
    p.tap("덱 보기");
    assert!(p.says("30장") && p.find("전투 시작").is_none());
    p.tap("닫기");
    assert!(p.find("전투 시작").is_some());
}

// ─── 덱 편집기 ───

#[test]
fn 덱에_카드를_넣고_빼고_저장한다() {
    let mut p = fresh();
    p.tap("덱 편집");
    p.tap("곤도르 보병");
    p.tap("곤도르 보병");
    assert_eq!(p.0.deck.cards.len(), 2);
    p.tap("곤도르 보병");
    assert_eq!(p.0.deck.cards.len(), 2, "같은 카드는 두 장까지");
    assert!(p.says("2장까지"));
    p.tap("빼기 곤도르 보병");
    assert_eq!(p.0.deck.cards.len(), 1);
    p.tap("저장");
    assert_eq!(p.saved().unwrap().decks, [p.0.deck.clone()]);
}

#[test]
fn 서른_장이_차면_더_넣을_수_없다() {
    let mut p = fresh();
    p.tap("덱 편집");
    p.tap("기본 덱");
    assert!(p.0.deck.ready());
    p.tap("팔란티르");
    assert_eq!(p.0.deck.cards.len(), 30);
    assert!(p.says("가득 찼습니다"));
}

#[test]
fn 길게_누르면_넣지_않고_크게_본다() {
    let mut p = fresh();
    p.tap("덱 편집");
    p.hold("곤도르 보병");
    assert_eq!((p.0.big, p.0.deck.cards.len()), (Some(CardId::of("gondor_soldier")), 0));
    p.tap("덱에 넣기");
    assert_eq!(p.0.deck.cards.len(), 1);
    p.0.back();
    assert_eq!((p.0.big, p.0.at), (None, Place::Decks));
}

#[test]
fn 진영을_바꾸면_중립_카드만_남는다() {
    let mut p = fresh();
    p.tap("덱 편집");
    p.tap("기본 덱");
    p.tap("진영 바꾸기");
    p.tap("모르도르");
    assert_eq!(p.0.deck.faction, Faction::Mordor);
    assert!(!p.0.deck.cards.is_empty() && p.0.deck.cards.iter().all(|c| c.def().faction == Faction::Neutral));
    assert_eq!(p.0.deck.hero.def().faction, Faction::Mordor);
}

#[test]
fn 덱_이름을_바꾼다() {
    let mut p = fresh();
    p.tap("덱 편집");
    p.tap("이름");
    assert!(p.0.out.iter().any(|o| matches!(o, Out::Ask(_))));
    p.0.named("  아주아주아주아주 긴 이름을 붙여 본다  ");
    assert_eq!(p.0.deck.name.chars().count(), 16);
    p.0.named("   ");
    assert_eq!(p.0.deck.name.chars().count(), 16, "빈 이름은 받지 않는다");
}

#[test]
fn 새_덱과_삭제() {
    let mut p = Player::new(Data { decks: vec![elf_deck()], ..Data::default() });
    p.tap("덱 편집");
    p.tap("새 덱");
    assert!(p.0.deck.cards.is_empty() && p.0.deck.id != "d1");
    p.tap("저장");
    assert_eq!(p.saved().unwrap().decks.len(), 2);
    p.tap("삭제");
    assert_eq!(p.saved().unwrap().decks, [elf_deck()]);
    assert_eq!(p.0.deck, elf_deck());
}

#[test]
fn 대전_화면에서_간_덱_편집기는_대전_화면으로_돌아온다() {
    let mut p = fresh();
    p.tap("1인 대전");
    p.tap("덱 편집기");
    assert_eq!(p.0.at, Place::Decks);
    p.tap("돌아가기");
    assert_eq!(p.0.at, Place::Versus);
}

// ─── 도감과 출처 ───

#[test]
fn 도감은_끝까지_밀어_볼_수_있고_누르면_크게_보인다() {
    let mut p = fresh();
    p.tap("카드 도감");
    p.tap("요정");
    let a = p.0.page.areas[0];
    let (x, y) = (a.rect[0] + 100.0, a.rect[1] + 200.0);
    let row = |p: &Player| p.0.page.hits.last().unwrap().rect;
    let first = row(&p);
    // 손가락으로 튕기면 손을 뗀 뒤에도 조금 더 간다
    p.0.press(x, y);
    for i in 1..=10 { p.0.moved(x, y - i as f32 * 12.0); p.wait(0.016) }
    p.0.release(x, y - 120.0);
    p.wait(0.6);
    assert_eq!(p.0.big, None, "밀기는 누르기가 아니다");
    assert_ne!(row(&p), first);
    for _ in 0..200 { p.0.wheel(x, y, 100.0) }
    let end = p.0.page.hits.iter().map(|h| h.rect[1] + h.rect[3]).fold(0.0, f32::max);
    assert!(end <= H, "마지막 줄이 화면 안에 다 들어온다: {end}");
    let name = p.0.page.hits.last().unwrap().name.clone();
    p.tap(&name);
    assert_eq!(p.0.big.unwrap().def().name, name);
}

#[test]
fn 그림을_누르면_출처를_연다() {
    let mut p = fresh();
    p.tap("그림 출처");
    let name = p.0.page.hits.last().unwrap().name.clone();
    p.tap(&name);
    assert!(p.0.out.iter().any(|o| matches!(o, Out::Link(u) if u.starts_with("https://"))));
}

// ─── 스토리 ───

#[test]
fn 장은_앞_장을_이겨야_열린다() {
    let mut p = fresh();
    p.tap("스토리");
    assert!(p.find(CHAPTERS[0].title).is_some() && p.find(CHAPTERS[1].title).is_none());
    let mut p = Player::new(Data { cleared: vec![CHAPTERS[0].id.into()], ..Data::default() });
    p.tap("스토리");
    assert!(p.find(CHAPTERS[1].title).is_some());
}

#[test]
fn 장을_시작하면_이야기를_듣고_싸우고_이기면_뒷이야기가_나온다() {
    let mut p = fresh();
    let c = &CHAPTERS[0];
    p.tap("스토리");
    p.tap(c.title);
    p.tap("여정 시작");
    assert_eq!(p.0.at, Place::Talk { chapter: c.id, after: false });
    p.tap("다음");
    assert_eq!(p.0.line, 0, "말하는 중에 누르면 끝까지 보여 준다");
    p.tap("다음");
    assert_eq!(p.0.line, 1);
    for _ in 0..c.intro.len() * 2 { if p.0.fight.is_none() { p.tap("다음") } }
    let f = p.0.fight.take().unwrap();
    assert!(matches!(&f, Fight::Chapter(x) if x.id == c.id));
    assert!(p.0.finished(f, WON).is_none());
    assert_eq!(p.0.at, Place::Talk { chapter: c.id, after: true });
    assert!(p.saved().unwrap().has_cleared(c.id));
    p.tap("건너뛰기");
    assert_eq!(p.0.at, Place::Story);
    assert!(p.0.open(1));
}

#[test]
fn 장에서_지면_지도로_돌아온다() {
    let mut p = fresh();
    p.0.finished(Fight::Chapter(&CHAPTERS[0]), Exit { outcome: Some(Outcome::Lose), again: false });
    assert_eq!(p.0.at, Place::Story);
    assert!(!p.0.open(1));
    assert!(p.0.out.contains(&Out::Music(Mood::Calm)));
}

// ─── 업데이트 ───

const HOME: &str = "https://github.com/dongjay00/middle-earth-battle/releases/";
fn feed(tag: &str, home: &str) -> String {
    format!(r#"{{"tag_name":"{tag}","html_url":"{home}tag/{tag}","draft":false,"prerelease":false,"assets":[{{"browser_download_url":"{home}download/{tag}/a.apk"}},{{"browser_download_url":"{home}download/{tag}/a.ipa"}}]}}"#)
}

#[test]
fn 더_새로운_버전만_알린다() {
    let has = |tag: &str, now: &str| newer(&feed(tag, HOME), now, Device::Android).is_some();
    assert!(has("v2.0.1", "2.0.0") && has("v2.0.10", "2.0.9") && has("v2.1.0", "2.0.9") && has("v2.0.0", "2.0.0-alpha.0"));
    assert!(!has("v2.0.0", "2.0.0") && !has("v1.0.7", "2.0.0-alpha.0") && !has("v1.9.9", "2.0.0") && !has("이상한 이름", "2.0.0"));
}

#[test]
fn 기기에_맞는_것을_고른다() {
    let get = |d| newer(&feed("v2.0.1", HOME), "2.0.0", d);
    let a = get(Device::Android).unwrap();
    assert!(a.installs && a.url.ends_with("a.apk"));
    let i = get(Device::Ios).unwrap();
    assert!(!i.installs && i.url.ends_with("tag/v2.0.1"), "iOS는 스스로 설치할 수 없어 받는 곳을 연다");
    assert_eq!(get(Device::Web), None, "웹은 늘 최신이다");
}

#[test]
fn 데스크톱은_서명이_함께_있을_때만_스스로_설치한다() {
    let with = |files: &[String]| {
        let list: Vec<String> = files.iter().map(|f| format!(r#"{{"browser_download_url":"{HOME}download/v2.0.1/{f}"}}"#)).collect();
        newer(&format!(r#"{{"tag_name":"v2.0.1","html_url":"{HOME}tag/v2.0.1","assets":[{}]}}"#, list.join(",")), "2.0.0", Device::Desktop).unwrap()
    };
    let (file, sig) = (format!("meb{DESKTOP}"), format!("meb{DESKTOP}.sig"));
    let r = with(&[sig.clone(), file.clone()]);
    assert!(r.installs && r.url.ends_with(&file) && r.signature.unwrap().ends_with(&sig));
    assert!(!with(&[file]).installs && !with(&[]).installs, "없으면 받는 곳을 연다");
}

#[test]
fn 다_받아도_누르기_전에는_설치하지_않는다() {
    let mut p = fresh();
    p.0.release = newer(&feed("v9.0.0", HOME), "2.0.0", Device::Android);
    p.wait(0.05);
    p.tap("새 버전");
    p.0.progress(100);
    p.wait(0.05);
    assert!(!p.0.out.contains(&Out::Install));
    p.tap("지금 설치");
    assert!(p.0.out.contains(&Out::Install));
    assert!(p.find("설치하는 중").is_some());
}

#[test]
fn 메뉴와_도감이_같은_장수를_말한다() {
    let mut p = fresh();
    let n = p.0.page.texts.iter().find_map(|t| t.strip_suffix("장의 카드").map(String::from)).unwrap();
    p.tap("카드 도감");
    assert!(p.says(&format!("{n}장")), "{n}");
}

#[test]
fn 이_저장소가_아닌_곳의_파일과_읽을_수_없는_답은_무시한다() {
    assert_eq!(newer(&feed("v2.0.1", "https://example.com/"), "2.0.0", Device::Android), None);
    for s in ["", "{}", "<html>", r#"{"message":"rate limit"}"#] { assert_eq!(newer(s, "2.0.0", Device::Android), None) }
}

#[test]
fn 새_버전을_한_번만_받고_실패하면_다시_누를_수_있다() {
    let mut p = fresh();
    assert!(p.find("새 버전").is_none());
    p.0.release = newer(&feed("v9.0.0", HOME), "2.0.0", Device::Android);
    p.wait(0.05);
    let asked = |p: &mut Player| std::mem::take(&mut p.0.out).iter().filter(|o| matches!(o, Out::Update(_))).count();
    p.tap("새 버전 9.0.0 받기");
    p.tap("받는 중 0%");
    assert_eq!(asked(&mut p), 1);
    p.0.progress(43);
    p.wait(0.05);
    assert!(p.find("받는 중 43%").is_some());
    p.0.progress(-1);
    p.wait(0.05);
    assert!(p.says("업데이트하지 못했습니다"));
    p.tap("새 버전");
    assert_eq!(asked(&mut p), 1);
}

// ─── 화면 크기 ───

#[test]
fn 어떤_화면에서도_누를_것이_안전_영역_안에_있고_글자보다_작지_않다() {
    for (w, a, b) in [(533.0, 0.0, 0.0), (711.0, 0.0, 0.0), (866.0, 59.0, 59.0), (930.0, 40.0, 0.0)] {
        for place in [Place::Menu, Place::Versus, Place::Decks, Place::Collection, Place::Credits, Place::Story, Place::Talk { chapter: CHAPTERS[0].id, after: false }] {
            let mut p = Player::on(Data { cleared: CHAPTERS.iter().map(|c| c.id.into()).collect(), decks: vec![elf_deck()], ..Data::default() }, Layout::new(w, a, b));
            p.0.go(place);
            p.wait(0.1);
            for h in p.0.page.hits.iter().filter(|h| h.rect[2] < w && place != Place::Story) {
                assert!(h.rect[0] >= a - 0.5 && h.rect[0] + h.rect[2] <= w - b + 0.5, "{w} {place:?} {}: {:?}", h.name, h.rect);
                assert!(h.rect[1] >= 0.0 && h.rect[1] + h.rect[3] <= H, "{w} {place:?} {}: {:?}", h.name, h.rect);
            }
        }
    }
}

// ─── PC 화면: 마우스로 다루고, 1.x 웹처럼 한눈에 보인다 ───

fn pc() -> Player {
    let mut p = Player::on(Data { decks: vec![elf_deck()], ..Data::default() }, Layout::desk(711.2));
    p.0.touch = false;
    p
}
impl Player {
    fn at(place: Place) -> Self { let mut p = pc(); p.0.go(place); p.wait(0.1); p }
    fn shown(&self, name: &str) -> bool { self.0.page.hits.iter().any(|h| h.name == name && h.rect[2] > 8.0 && h.rect[3] > 8.0) }
    /// 카드가 놓인 칸: 한 줄에 몇 장인지, 온전히 보이는 줄이 몇인지.
    fn cards(&self) -> (usize, usize) {
        let hits: Vec<_> = self.0.page.hits.iter().filter(|h| CardId::all().any(|c| c.def().name == h.name)).collect();
        let top = hits[0].rect[1];
        let high = hits[0].rect[3];
        let mut rows: Vec<i32> = hits.iter().filter(|h| h.rect[3] > high - 0.5).map(|h| h.rect[1] as i32).collect();
        rows.dedup();
        (hits.iter().filter(|h| (h.rect[1] - top).abs() < 0.5).count(), rows.len())
    }
}

#[test]
fn 피시에서는_대전_설정이_모두_한_화면에_보인다() {
    let p = Player::at(Place::Versus);
    for d in DECKS { assert!(p.shown(d.name), "{}", d.name) }
    for n in ["아라곤", "세오덴", "기본 덱", "덱 보기", "무작위", "모르도르", "샤이어", "쉬움", "어려움", "상대가 먼저", "20", "40", "전투 시작"] { assert!(p.shown(n), "{n}") }
    assert!(p.0.page.areas.iter().all(|a| a.max() == 0.0), "밀어야 보이는 것이 없다");
}

#[test]
fn 피시에서는_카드가_여러_줄로_한눈에_보인다() {
    let (across, rows) = Player::at(Place::Decks).cards();
    assert!(across >= 7 && rows >= 3, "덱 편집기: {across} × {rows}");
    let (across, rows) = Player::at(Place::Collection).cards();
    assert!(across >= 8 && rows >= 3, "도감: {across} × {rows}");
}

#[test]
fn 피시에서는_덱의_진영을_바로_고른다() {
    let mut p = Player::at(Place::Decks);
    p.tap("모르도르");
    assert_eq!(p.0.deck.faction, Faction::Mordor);
}

#[test]
fn 덱이_아주_많아도_피시_화면을_벗어나지_않는다() {
    let decks: Vec<Deck> = (0..30).map(|i| Deck { id: format!("d{i}"), name: format!("아주 긴 이름의 덱 {i}"), ..elf_deck() }).collect();
    let mut p = Player::on(Data { decks, ..Data::default() }, Layout::desk(711.2));
    for place in [Place::Versus, Place::Decks] {
        p.0.go(place);
        if place == Place::Versus { p.tap("첫째 자손"); }
        p.wait(0.1);
        for h in &p.0.page.hits { assert!(h.rect[1] + h.rect[3] <= H, "{place:?} {}: {:?}", h.name, h.rect) }
    }
}

#[test]
fn 오른쪽_단추로_카드를_크게_본다() {
    let mut p = Player::at(Place::Decks);
    let name = p.0.page.hits.iter().find(|h| h.long.is_some()).unwrap().name.clone();
    let (x, y) = p.find(&name).unwrap();
    p.0.secondary(x, y);
    assert_eq!(p.0.big.map(|c| c.def().name), Some(name.as_str()));
    assert!(p.0.deck.cards.len() == 30, "덱은 그대로다");
    p.0.secondary(x, y);
    assert_eq!(p.0.big, None, "한 번 더 누르면 닫힌다");
}

#[test]
fn 마우스는_오래_눌러도_누른_것이다() {
    let mut p = Player::at(Place::Decks);
    p.tap("+ 새 덱");
    let name = p.0.page.hits.iter().find(|h| h.long.is_some()).unwrap().name.clone();
    p.hold(&name);
    assert_eq!((p.0.big, p.0.deck.cards.len()), (None, 1));
}

#[test]
fn 마우스를_올리면_누를_수_있는_것이_반응한다() {
    let mut p = pc();
    let (x, y) = p.find("스토리").unwrap();
    assert!(!p.0.hot());
    p.0.hover(Some((x, y)));
    p.wait(0.1);
    assert!(p.0.hot());
    p.0.hover(Some((3.0, 390.0)));
    p.wait(0.1);
    assert!(!p.0.hot());
}

#[test]
fn 목록의_막대를_끌면_그만큼_내려간다() {
    let mut p = Player::at(Place::Collection);
    let a = p.0.page.areas[0];
    let (x, y) = (a.rect[0] + a.rect[2] - 2.0, a.rect[1] + 5.0);
    p.0.press(x, y);
    p.0.moved(x, y + a.rect[3]);
    p.wait(0.1);
    p.0.release(x, y + a.rect[3]);
    p.wait(0.5);
    let last = CardId::all().filter(|c| c.def().collectible()).max_by_key(|c| (c.def().cost, c.def().name)).unwrap();
    assert!(p.shown(last.def().name), "맨 아래까지 간다");
}

#[test]
fn 피시에서는_손가락으로_하는_말을_쓰지_않는다() {
    for place in [Place::Menu, Place::Versus, Place::Decks, Place::Collection, Place::Credits, Place::Story] {
        let p = Player::at(place);
        for t in &p.0.page.texts { for w in ["누르", "눌러", "밀어", "길게"] { assert!(!t.contains(w), "{place:?}: {t}") } }
    }
}

#[test]
fn 어떤_피시_화면에서도_누를_것이_화면_안에_있다() {
    for w in [711.2, 760.0, 950.0, 1422.0] {
        for place in [Place::Menu, Place::Versus, Place::Decks, Place::Collection, Place::Credits, Place::Story, Place::Talk { chapter: CHAPTERS[0].id, after: false }] {
            let mut p = Player::on(Data { decks: vec![elf_deck()], ..Data::default() }, Layout::desk(w));
            p.0.go(place);
            p.wait(0.1);
            for h in &p.0.page.hits { assert!(h.rect[0] >= -0.5 && h.rect[0] + h.rect[2] <= w + 0.5 && h.rect[1] >= 0.0 && h.rect[1] + h.rect[3] <= H, "{w} {place:?} {}: {:?}", h.name, h.rect) }
        }
    }
}

#[test]
fn 피시_창이_좁고_길어도_화면이_잘리지_않는다() {
    use meb_app::Screen;
    let s = Screen { w: 1200, h: 900, left: 0.0, right: 0.0, desk: true };
    let (l, top) = (s.layout(), s.top());
    assert!((l.w - 711.2).abs() < 0.2, "{}", l.w);
    assert!((s.px() - 1200.0 / 711.2).abs() < 0.01);
    assert!((top - (900.0 - 400.0 * s.px()) / 2.0 / s.px()).abs() < 0.5, "위아래로 고르게 남긴다");
    let wide = Screen { w: 2560, h: 1080, ..s };
    assert_eq!((wide.top(), wide.layout().w.round()), (0.0, 948.0));
    let phone = Screen { w: 2400, h: 1080, desk: false, ..s };
    assert!(!phone.layout().desk && phone.top() == 0.0);
}
