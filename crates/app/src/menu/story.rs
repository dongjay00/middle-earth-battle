//! 스토리: the map with its fifteen chapters, and what is said before and after each battle.
use super::*;
use crate::sprites::Face;
use crate::ui::{INK, INK2};
use meb_domain::content::{find_card, find_hero};
use meb_domain::story::Line;

/// Seconds for each character of a line to appear.
const SPEED: f32 = 0.028;
const LINE: f32 = 23.0;

fn portrait(l: &Line) -> Option<&'static str> {
    if l.who == "해설" || l.portrait.is_empty() { return None }
    if let Some(h) = l.portrait.strip_prefix("hero_").and_then(find_hero) { return Some(h.def().art) }
    Some(find_card(l.portrait).map_or(l.portrait, |c| c.def().art))
}

impl Menus {
    /// A chapter opens once the one before it is won.
    pub fn open(&self, i: usize) -> bool { i == 0 || self.data.has_cleared(CHAPTERS[i - 1].id) }
    fn lines(&self) -> &'static [Line] {
        match self.at { Place::Talk { chapter, after } => { let c = Chapter::find(chapter).expect("a chapter"); if after { c.outro } else { c.intro } } _ => &[] }
    }

    pub(super) fn story_act(&mut self, a: Act) {
        match a {
            Act::Pick(i) => self.picked = Some(i),
            Act::Begin => if let Some(i) = self.picked { self.sound(Sfx::Horn); self.go(Place::Talk { chapter: CHAPTERS[i].id, after: false }) },
            Act::Next => {
                let lines = self.lines();
                let whole = lines[self.line].text.chars().count() as f32 * SPEED;
                if self.said < whole { self.said = whole; return }
                self.sound(Sfx::Page);
                if self.line + 1 < lines.len() { self.line += 1; self.said = 0.0 } else { self.told() }
            }
            Act::Skip => self.told(),
            _ => {}
        }
    }
    fn told(&mut self) {
        let Place::Talk { chapter, after } = self.at else { return };
        if after { self.go(Place::Story) } else { self.fight = Chapter::find(chapter).map(Fight::Chapter) }
    }

    pub(super) fn map(&self, p: &mut Page<Act>) {
        let l = &self.l;
        // the map keeps its 16:9 shape
        let (mw, mh) = (l.w.min(H * 16.0 / 9.0), l.w.min(H * 16.0 / 9.0) * 9.0 / 16.0);
        let (ox, oy) = ((l.w - mw) / 2.0, (H - mh) / 2.0);
        let at = |c: &Chapter| (ox + c.map.0 / 100.0 * mw, oy + c.map.1 / 100.0 * mh);
        p.rect([0.0, 0.0, l.w, H], [0.05, 0.035, 0.024, 1.0]);
        p.pic(Pic::Art("map_world", mw.round() as u16, mh.round() as u16, 0), Tf::at(ox, oy), 1.0);
        // the scan ends in a pale line
        p.rect([ox + mw - 1.5, 0.0, 3.0, H], [0.05, 0.035, 0.024, 1.0]);
        for (a, b) in CHAPTERS.iter().zip(&CHAPTERS[1..]).filter(|(a, b)| a.book == b.book) {
            let done = self.data.has_cleared(b.id);
            let (a, b) = (at(a), at(b));
            let far = (b.0 - a.0).hypot(b.1 - a.1);
            let (dash, gap) = if done { (7.0, 4.0) } else { (5.0, 6.0) };
            let point = |d: f32| (a.0 + (b.0 - a.0) * d / far, a.1 + (b.1 - a.1) * d / far);
            let mut d = 0.0;
            while d < far {
                p.line(point(d), point((d + dash).min(far)), if done { 2.4 } else { 1.8 }, if done { [0.56, 0.11, 0.09, 0.85] } else { [0.35, 0.23, 0.08, 0.5] });
                d += dash + gap;
            }
        }
        for (i, c) in CHAPTERS.iter().enumerate() {
            let ((x, y), done, open) = (at(c), self.data.has_cleared(c.id), self.open(i));
            let near = p.hot([x - 15.0, y - 15.0, 30.0, 30.0]) && self.picked.is_none();
            let s = if self.picked == Some(i) { 1.18 } else if near && (open || done) { 1.12 } else if open || done { 1.0 } else { 0.68 };
            p.pic(Pic::Seal(if done { 1 } else if open { 0 } else { 2 }), Tf::at(x, y).scale(s), 1.0);
            if self.picked == Some(i) { p.pic(Pic::Seal(3), Tf::at(x, y).scale(s), 1.0) }
            if !open && !done {
                // a monitor has room for what is still to come
                if l.desk {
                    let name = label(c.title, 6.6, 0x2a1606aa);
                    p.boxed(Skin::Slip, [x - name.wide() / 2.0 - 3.0, y + 12.0, name.wide() + 6.0, 10.0]);
                    p.text(name, x, y + 17.0);
                }
                continue;
            }
            p.text(label((i + 1).to_string(), 12.5, if done { 0xe0c48cff } else { 0xf6e8c2ff }).face(Face::Number), x, y);
            let (size, h) = if l.desk { (7.4, 11.0) } else { (9.6, 15.0) };
            let name = label(c.title, size, 0x2a1606ff);
            let w = name.wide() + 10.0;
            p.boxed(Skin::Slip, [x - w / 2.0, y + 17.0, w, h]);
            p.text(name, x, y + 17.0 + h / 2.0);
            p.hit([x - 22.0, y - 20.0, 44.0, 52.0], c.title, Act::Pick(i));
        }
        if l.desk { self.desk_map_head(p) } else {
        let left = l.inset[0].max(12.0);
        p.button([left, 10.0, 74.0, 25.0], "‹ 돌아가기", Style::Tab, Act::Back);
        let title = label("스토리", 20.0, 0x2a1606ff).left().stroke(0xf3e6c4cc, 4.0).spacing(4.0);
        let w = title.wide();
        p.text(title, left + 86.0, 22.0);
        let done = CHAPTERS.iter().filter(|c| self.data.has_cleared(c.id)).count();
        let sub = label(format!("{done}/{}장 · 뜻밖의 여정에서 반지의 귀환까지", CHAPTERS.len()), 10.0, 0x3b2a12ff).left();
        p.boxed(Skin::Slip, [left + 98.0 + w, 14.0, sub.wide() + 14.0, 18.0]);
        p.text(sub, left + 105.0 + w, 23.0);
        }

        if let Some(c) = self.picked.map(|i| &CHAPTERS[i]) {
            if l.desk { return self.desk_chapter(p, c) }
            let r = [l.w - l.inset[1].max(12.0) - 250.0, 12.0, 250.0, 376.0];
            let (x, w) = (r[0] + 15.0, 220.0);
            p.boxed(Skin::Parchment, r);
            p.hit(r, "장 안내", Act::Nothing);
            p.pic(Pic::Art(c.art, w as u16, 96, 3), Tf::at(x, 27.0), 1.0);
            p.text(label(format!("『{}』 제{}장", c.book.name(), c.number()), 10.5, INK2).left(), x, 138.0);
            p.text(label(c.title, 18.0, INK).left(), x, 158.0);
            p.text(plain(c.place, 10.5, INK2).left(), x, 177.0);
            let [me, foe] = c.battle.heroes.map(|h| HeroId::of(h).def().name);
            p.text(label(format!("{me}  대  {foe}"), 12.0, 0x8e1b17ff).left(), x, 201.0);
            let goal = plain(c.goal, 11.0, INK).left().top().width(w - 22.0).line_height(1.5);
            p.rect([x, 217.0, w, goal.high() + 16.0], [0.0, 0.0, 0.0, 0.06]);
            p.rect([x, 217.0, 3.0, goal.high() + 16.0], [0.42, 0.27, 0.07, 1.0]);
            p.text(goal, x + 12.0, 225.0);
            p.button([x, 344.0, 62.0, 32.0], "닫기", Style::Tab, Act::Close);
            p.button([x + 70.0, 344.0, w - 70.0, 32.0], "여정 시작", Style::Gold, Act::Begin);
        }
    }

    pub(super) fn talk(&self, p: &mut Page<Act>, c: &'static Chapter, after: bool) {
        let l = &self.l;
        let lines = if after { c.outro } else { c.intro };
        let line = &lines[self.line.min(lines.len() - 1)];
        let (left, right) = (l.inset[0].max(18.0), l.inset[1].max(18.0));
        p.hit([0.0, 0.0, l.w, H], "다음", Act::Next);
        p.pic(Pic::Art(c.art, l.w.ceil() as u16, H as u16, 0), Tf::at(0.0, 0.0), 1.0);
        p.rect([0.0, 0.0, l.w, H], [0.05, 0.035, 0.024, 0.63]);
        p.text(label(format!("제{}장 · {}", c.number(), c.title), 14.5, GOLD).left().stroke(0x000000aa, 2.5).spacing(2.5), left, 24.0);
        let narrator = line.who == "해설";
        let slide = crate::motion::out(self.said / 0.32);
        let from = match portrait(line) {
            Some(art) => {
                let x = left + 4.0 - 22.0 * (1.0 - slide);
                p.rect([x - 5.0, 201.0, 146.0, 182.0], [0.16, 0.09, 0.02, slide]);
                p.rect([x - 3.0, 203.0, 142.0, 178.0], [0.83, 0.66, 0.29, slide]);
                p.pic(Pic::Art(art, 136, 172, 2), Tf::at(x, 206.0), slide);
                left + 156.0
            }
            None => left,
        };
        let r = [from, 270.0, l.w - right - from, 112.0];
        p.boxed(Skin::Leather, r);
        if !narrator {
            let who = label(line.who, 13.0, GOLD).spacing(2.0);
            let w = who.wide() + 28.0;
            p.boxed(Skin::Plate, [r[0] + 18.0, r[1] - 14.0, w, 25.0]);
            p.text(who, r[0] + 18.0 + w / 2.0, r[1] - 1.5);
        }
        // the whole text is one picture; lines are uncovered one after another, left to right
        let wide = r[2] - 44.0;
        let text = plain(line.text, 14.0, if narrator { 0xe8dcc0ff } else { 0xf3ead6ff }).left().top().width(wide).line_height(LINE / 14.0);
        let rows = (text.high() / LINE).round().max(1.0);
        let whole = line.text.chars().count() as f32 * SPEED;
        let shown = (self.said / whole).min(1.0) * rows;
        let (x, y) = (r[0] + 22.0, r[1] + 20.0);
        for i in 0..rows as usize {
            let k = (shown - i as f32).clamp(0.0, 1.0);
            if k > 0.0 { p.text_within(text.clone(), x, y, [x - 4.0, y + i as f32 * LINE, (wide + 8.0) * k, LINE]) }
        }
        if self.said >= whole { p.text(plain(if l.desk { "클릭해서 계속" } else { "눌러서 계속" }, if l.desk { 7.5 } else { 9.5 }, 0xc9a24aff), r[0] + r[2] - 38.0, r[1] + r[3] - 13.0) }
        let (bw, bh) = if l.desk { (46.0, 17.0) } else { (78.0, 26.0) };
        p.button([l.w - right - bw, 12.0, bw, bh], "건너뛰기", Style::Leather, Act::Skip);
    }
}
