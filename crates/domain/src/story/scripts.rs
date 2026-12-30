//! What happens on its own at the start of turns in each chapter.

use super::{Banner, StoryRules, Survive};
use crate::card::CardId;
use crate::rules::Resolver;
use crate::state::PlayerId;

const ME: PlayerId = 0;
const FOE: PlayerId = 1;

/// Whose turn starts, and how many they have started.
fn now(r: &Resolver) -> (PlayerId, u32) { (r.s.active, r.s.turns_taken[r.s.active]) }
fn come(r: &mut Resolver, p: PlayerId, card: &str, n: usize) { for _ in 0..n { r.summon(p, CardId::of(card), None); } }
fn say(out: &mut Vec<Banner>, text: &str, sub: &'static str) { out.push((text.into(), sub)) }

const fn hold(turns: u32, until: &'static str, win_text: &'static str) -> Option<Survive> { Some(Survive { turns, until, win_text }) }
const fn script(survive: Option<Survive>, on_turn_start: fn(&mut Resolver<'_>, &mut Vec<Banner>)) -> Option<StoryRules> {
    Some(StoryRules { survive, on_turn_start })
}

pub fn rules(chapter: &str) -> Option<StoryRules> {
    match chapter {
        "trolls" => script(hold(6, "새벽까지", "해가 떴다! 트롤들이 돌로 변한다!"), |r, out| {
            if let (ME, t @ 1..=6) = now(r) {
                let text = if t == 6 { "동이 트기 직전…".into() } else { format!("새벽까지 {}턴", 7 - t) };
                out.push((text, "간달프가 돌아오고 있다"));
            }
        }),
        "goblins" => script(None, |r, out| {
            if let (FOE, t) = now(r) && t % 3 == 0 {
                come(r, FOE, "goblin", 2);
                say(out, "고블린들이 몰려온다!", "어둠 속에서 더 많은 고블린이 나타났다");
            }
        }),
        "spiders" => script(None, |r, out| {
            if let (FOE, t) = now(r) {
                come(r, FOE, "spiderling", 1);
                if t == 1 { say(out, "거미들이 기어 나온다", "적의 턴마다 새끼 거미가 나타납니다") }
            }
        }),
        "smaug" => script(None, |r, out| {
            if now(r) == (FOE, 5) { say(out, "스마우그가 호수마을로 날아오른다", "불길이 하늘을 덮는다") }
        }),
        "five_armies" => script(None, |r, out| match now(r) {
            (ME, 5) => {
                come(r, ME, "eagle", 2);
                say(out, "독수리들이 온다!", "안개산맥의 독수리들이 산비탈로 내려온다");
            }
            (ME, 7) => {
                come(r, ME, "beorn", 1);
                say(out, "베오른이 나타났다!", "거대한 곰이 전장을 가른다");
            }
            _ => {}
        }),
        "barrow" => script(hold(6, "해 뜰 때까지", "톰 봄바딜이 무덤을 열었다!"), |r, out| match now(r) {
            (ME, 4) => {
                come(r, ME, "bombadil", 1);
                for u in &mut r.s.players[FOE].board { u.stunned = true }
                say(out, "\"호, 톰 봄바딜!\"", "노래를 들은 톰이 달려왔다 — 적 하수인이 모두 기절합니다");
            }
            (ME, t @ ..=6) => out.push((format!("해 뜰 때까지 {}턴", 7 - t), "")),
            _ => {}
        }),
        "weathertop" => script(hold(7, "깊은골까지", "브루이넨 여울을 건넜다!"), |r, out| match now(r) {
            (FOE, t) => {
                r.corrupt(ME, 1);
                if t == 1 { say(out, "반지가 그들을 부른다", "매 턴 타락 +1") }
            }
            (_, t @ ..=7) => out.push((format!("깊은골까지 {}턴", 8 - t), "")),
            _ => {}
        }),
        "moria" => script(hold(6, "다리까지", "원정대가 다리를 건넜다!"), |r, out| match now(r) {
            (FOE, t) if t % 3 == 0 => {
                come(r, FOE, "moria_orc", 1);
                say(out, "둠… 둠… 둠…", "깊은 곳에서 북소리가 울린다");
            }
            (ME, t @ ..=6) => out.push((format!("크하잣둠의 다리까지 {}턴", 7 - t), "")),
            _ => {}
        }),
        "amon_hen" => script(hold(7, "아라곤이 올 때까지", "아라곤과 레골라스, 김리가 도착했다!"), |r, out| match now(r) {
            (ME, t @ ..=7) => out.push((format!("아라곤이 오기까지 {}턴", 8 - t), "")),
            (FOE, t) if t % 2 == 0 => come(r, FOE, "uruk_tracker", 1),
            _ => {}
        }),
        "helm" => script(hold(9, "새벽까지", "동쪽에 백색 기사가 나타났다!"), |r, out| match now(r) {
            (ME, t @ ..=9) => out.push((format!("닷새째 새벽까지 {}턴", 10 - t), "")),
            (FOE, 4) => say(out, "성벽이 폭파되었다!", "배수로가 무너진다"),
            _ => {}
        }),
        "isengard_fall" => script(None, |r, out| {
            if let (ME, t @ 2..) = now(r) && t % 2 == 0 {
                come(r, ME, "ent_token", 1);
                say(out, "엔트가 합류했다", "숲이 아이센가드로 걸어온다");
            }
        }),
        "shelob_lair" => script(hold(7, "빛이 비칠 때까지", "갈라드리엘의 유리병이 어둠을 갈랐다!"), |r, out| {
            if let (ME, t @ ..=7) = now(r) { out.push((format!("굴을 빠져나가기까지 {}턴", 8 - t), "")) }
        }),
        "pelennor" => script(None, |r, out| {
            if now(r) == (ME, 4) {
                come(r, ME, "rohan_rider_token", 2);
                say(out, "로한이 왔다!", "육천의 창이 펠렌노르로 쏟아진다");
            }
        }),
        "blackgate" => script(hold(10, "반지 파괴까지", "반지가 파괴되었다!"), |r, out| match now(r) {
            (ME, t) => {
                if t <= 10 { out.push((format!("프로도가 운명의 산을 오른다 ({t}/10)"), "")) }
                if t == 6 {
                    come(r, ME, "eagle", 2);
                    say(out, "독수리들이 온다!", "");
                }
            }
            _ => come(r, FOE, "orc_grunt", 1),
        }),
        "mount_doom" => script(hold(8, "반지 파괴까지", "반지가 불길 속에 떨어졌다!"), |r, out| match now(r) {
            (FOE, t) => {
                r.corrupt(ME, 1);
                if t == 1 { say(out, "반지가 무거워진다", "적의 턴마다 타락 +1") }
            }
            (_, t @ ..=8) => out.push((format!("불의 틈까지 {}턴", 9 - t), "")),
            _ => {}
        }),
        _ => None,
    }
}
