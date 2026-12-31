//! 카드 도감 and 그림 출처.
use super::decks::grid;
use super::versus::thumb;
use super::*;
use crate::assets::CREDITS;
use crate::ui::{INK, INK2};
use crate::words;

/// Made by other cards, but worth seeing.
const EXTRA: [&str; 4] = ["one_ring", "black_arrow", "white_gandalf", "kili"];
/// Every card the collection shows.
pub(super) fn shown() -> impl Iterator<Item = CardId> { CardId::all().filter(|c| { let c = c.def(); !c.story && (!c.token || EXTRA.contains(&c.id)) }) }
pub(super) const TABS: [Option<Faction>; 8] = [None, Some(Faction::Gondor), Some(Faction::Elves), Some(Faction::Mordor), Some(Faction::Isengard), Some(Faction::Dwarves), Some(Faction::Shire), Some(Faction::Neutral)];
pub(super) const NOTE: &str = "이 게임은 J.R.R. 톨킨의 『호빗』과 『반지의 제왕』에 바치는 «비상업적 팬 프로젝트»입니다. 작품 속 이름과 이야기에 대한 권리는 톨킨 재단과 각 권리자에게 있습니다. 카드 그림은 귀스타브 도레, 아서 래컴, 하워드 파일, 욘 바우에르, 테오도르 키텔센 등 저작권이 만료된 19~20세기 초 화가들의 작품을 가져와 다듬었습니다. 지도는 Ian Alexander의 「Sketch Map of Middle-earth」(CC BY-SA 4.0)를 바탕으로 했습니다. 글꼴은 나눔명조와 Cinzel(SIL OFL)입니다.";

impl Menus {
    /// The cards of the chosen tab, cheapest first.
    pub(super) fn listed(&self) -> Vec<CardId> {
        let mut list: Vec<CardId> = shown().filter(|c| self.tab.is_none_or(|t| t == c.def().faction)).collect();
        list.sort_by_key(|c| (c.def().cost, c.def().name));
        list
    }

    pub(super) fn collection(&self, p: &mut Page<Act>) {
        let list = self.listed();
        let [x, y, w, h] = p.sheet(&self.l, "카드 도감", &format!("{}장 · 카드를 누르면 크게 봅니다", list.len()), Act::Back);
        let top = y + 2.0 + p.seg(x, y + 2.0, w, 11.0, TABS.map(|t| (t.map_or("전체", words::faction).to_string(), self.tab == t, Act::Tab(t)))) + 6.0;
        p.scroll(7, [x, top, w, y + h - top - 4.0], false, self.scrolled(7), |p, from| grid(p, x, w - 6.0, from, 100.0, &list, |p, c, r| {
            thumb(p, c, r, 1.0, None);
            p.hit(r, c.def().name, Act::Look(c));
        }));
    }

    pub(super) fn credits(&self, p: &mut Page<Act>) {
        let [x, y, w, h] = p.sheet(&self.l, "그림 출처", "모든 삽화는 위키미디어 커먼즈의 퍼블릭 도메인 작품입니다", Act::Back);
        p.scroll(8, [x, y, w, h - 4.0], false, self.scrolled(8), |p, from| {
            let w = w - 8.0;
            let note = plain(NOTE, 10.5, INK).left().top().width(w - 24.0).line_height(1.55).strong(INK);
            let mut y = from + note.high() + 26.0;
            p.boxed(Skin::Paper, [x, from + 2.0, w, note.high() + 18.0]);
            p.text(note, x + 12.0, from + 11.0);
            let cols = (w / 104.0).floor().max(2.0);
            let cw = w / cols;
            // CREDITS is sorted by painter
            for group in by_painter() {
                let name = label(spelled(CREDITS[group[0]].2), 13.0, INK).left();
                if p.sees([x, y, w, 20.0]) {
                    p.text(plain(format!("{}점", group.len()), 10.0, INK2).left(), x + name.wide() + 8.0, y + 11.0);
                    p.text(name, x, y + 10.0);
                    p.rect([x, y + 21.0, w, 0.8], [0.42, 0.27, 0.07, 0.35]);
                }
                y += 28.0;
                for (i, k) in group.iter().enumerate() {
                    let r = [x + (i as f32 % cols) * cw, y + (i as f32 / cols).floor() * 92.0, cw - 8.0, 86.0];
                    if !p.sees(r) { continue }
                    let c = &CREDITS[*k];
                    p.pic(Pic::Art(c.0, 96, 60, 3), Tf::at(r[0], r[1]), 1.0);
                    let title: String = spelled(c.1.trim_end_matches(".jpg")).chars().take(44).collect();
                    p.text_within(plain(title, 7.6, INK2).left().top().width(cw - 8.0).line_height(1.2), r[0], r[1] + 63.0, [r[0], r[1] + 60.0, cw - 8.0, 22.0]);
                    p.hit(r, c.1, Act::Link(*k));
                }
                y += (group.len() as f32 / cols).ceil() * 92.0 + 8.0;
            }
            y
        });
    }
}

/// The Korean fonts have no accented letters; leave the accents out rather than the letters.
pub(super) fn spelled(s: &str) -> String {
    const FROM: &str = "àáâãäåçèéêëìíîïñòóôõöøùúûüýÿšžřčěÀÁÂÃÄÅÇÈÉÊËÌÍÎÏÑÒÓÔÕÖØÙÚÛÜÝŠŽŘČ";
    const TO: &str = "aaaaaaceeeeiiiinoooooouuuuyyszrceAAAAAACEEEEIIIINOOOOOOUUUUYSZRC";
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().map(|c| FROM.chars().position(|f| f == c).and_then(|i| TO.chars().nth(i)).unwrap_or(c)).filter(|c| crate::assets::fonts().text.has(*c)).collect()
}

/// Indices of CREDITS by painter, the most used first.
pub(super) fn by_painter() -> Vec<Vec<usize>> {
    let mut v: Vec<Vec<usize>> = CREDITS.chunk_by(|a, b| a.2 == b.2).scan(0, |at, g| { *at += g.len(); Some((*at - g.len()..*at).collect()) }).collect();
    v.sort_by_key(|g| std::cmp::Reverse(g.len()));
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn 화가_이름의_글자가_빠지지_않는다() {
        for c in super::CREDITS { assert_eq!(super::spelled(c.2).chars().filter(|c| *c != ' ').count(), c.2.chars().filter(|c| !c.is_whitespace()).count(), "{}", c.2) }
    }
}
