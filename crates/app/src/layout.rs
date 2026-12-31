//! Where things are on the table. The surface is always 400 units tall and as wide as the screen's shape makes it
//! (about 866 on a phone, 711 on a 16:9 monitor, 533 on an iPad).
use meb_domain::PlayerId;

pub const H: f32 = 400.0;
/// x, y, width, height.
pub type Rect = [f32; 4];
pub fn inside(r: Rect, x: f32, y: f32) -> bool { x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3] }
pub fn around(x: f32, y: f32, hw: f32, hh: f32) -> Rect { [x - hw, y - hh, hw * 2.0, hh * 2.0] }
pub fn grow(r: Rect, d: f32) -> Rect { [r[0] - d, r[1] - d, r[2] + d * 2.0, r[3] + d * 2.0] }

/// How large pieces are drawn, relative to their own unit boxes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub unit: f32, pub hero: f32, pub power: f32, pub place: f32,
    pub hand: f32, pub focus: f32, pub held: f32, pub cast: f32, pub look: f32, pub deal: f32,
    pub back: f32, pub pile: f32,
    /// Text that floats over the table, relative to its size under a finger.
    pub text: f32,
}
impl Sizes {
    const TOUCH: Sizes = Sizes { unit: 0.6, hero: 0.5, power: 0.52, place: 0.48, hand: 0.56, focus: 1.12, held: 0.62, cast: 1.25, look: 1.25, deal: 0.78, back: 0.36, pile: 0.29, text: 1.0 };
    const DESK: Sizes = Sizes { unit: 0.444, hero: 0.444, power: 0.444, place: 0.444, hand: 0.444, focus: 0.516, held: 0.49, cast: 0.84, look: 0.778, deal: 0.6, back: 0.296, pile: 0.219, text: 0.72 };
}

/// The width of the desk layout; a wider window shows more of the table.
pub const DESK: f32 = H * 16.0 / 9.0;

/// Pairs are indexed by player: me, then the opponent.
#[derive(Clone, Debug)]
pub struct Layout {
    pub w: f32,
    /// For a mouse and a monitor: smaller pieces around a table in the middle, as 1.x had it in the browser.
    pub desk: bool,
    pub s: Sizes,
    /// Keeps clear of the camera cut-out and the rounded corners.
    pub inset: [f32; 2],
    pub mat: Rect,
    pub cx: f32,
    pub row: [f32; 2],
    pub hero: [(f32, f32); 2],
    pub power: [(f32, f32); 2],
    pub place: [(f32, f32); 2],
    pub deck: [(f32, f32); 2],
    pub hope: [(f32, f32); 2],
    pub end: Rect,
    pub menu: Rect,
    /// Where the card just picked waits while its target is chosen.
    pub aside: (f32, f32),
    step: f32,
}

impl Layout {
    pub fn new(w: f32, left: f32, right: f32) -> Self {
        let mat = [30.0 + left, 100.0, w - 148.0 - left - right, 182.0];
        let cx = mat[0] + mat[2] / 2.0;
        Layout {
            w, desk: false, s: Sizes::TOUCH, inset: [left, right], mat, cx,
            row: [236.0, 146.0],
            hero: [(cx, 318.0), (cx, 50.0)],
            power: [(cx + 74.0, 322.0), (cx + 74.0, 46.0)],
            place: [(cx - 80.0, 320.0), (cx - 80.0, 48.0)],
            deck: [(w - 56.0 - right, 288.0), (w - 56.0 - right, 96.0)],
            hope: [(14.0 + left, 380.0), (w - 250.0 - right, 22.0)],
            end: [w - 106.0 - right, 172.0, 96.0, 40.0],
            menu: [10.0 + left, 10.0, 56.0, 26.0],
            aside: (w - 66.0 - right, 318.0),
            step: ((mat[2] - 16.0) / 7.0).min(76.0),
        }
    }

    /// The places of 1.x's 1600 × 900 page, at 4/9 of their size.
    pub fn desk(w: f32) -> Self {
        let (x, cx) = ((w - DESK) / 2.0, w / 2.0);
        Layout {
            w, desk: true, s: Sizes::DESK, inset: [x.max(0.0); 2], mat: [x + 57.8, 86.0, DESK - 115.6, 183.0], cx,
            row: [220.5, 133.0],
            hero: [(cx, 304.0), (cx, 47.6)],
            power: [(cx + 82.2, 304.5), (cx + 82.2, 48.5)],
            place: [(cx - 82.7, 305.5), (cx - 82.7, 48.0)],
            deck: [(x + 678.7, 232.0), (x + 678.7, 116.4)],
            hope: [(x + 144.6, 380.0), (x + 494.0, 47.6)],
            end: [x + 638.5, 160.4, 68.0, 28.4],
            menu: [x + 8.0, 7.0, 44.0, 17.0],
            aside: (x + 495.0, 313.0),
            step: 56.9,
        }
    }

    /// The bar that shows hope, as drawn: the tray with its ten gems, and the medal's radius.
    pub fn hope_tray(&self, p: PlayerId) -> (Rect, f32) {
        let ((x, y), me) = (self.hope[p], p == 0);
        if self.desk { return if me { ([x - 136.0, y - 8.5, 126.0, 17.0], 14.5) } else { ([x + 5.0, y - 7.0, 98.0, 14.0], 11.0) } }
        let step = if me { 19.0 } else { 16.0 };
        ([x + 28.0, y - 12.0, step * 10.0 + 16.0, 24.0], step)
    }
    pub fn hope_medal(&self, p: PlayerId) -> (f32, f32) { let (x, y) = self.hope[p]; (if self.desk { x } else { x + 14.0 }, y) }
    /// Gem `i` of ten: x, y, scale.
    pub fn hope_gem(&self, p: PlayerId, i: i32) -> (f32, f32, f32) {
        let ((x, y), me, i) = (self.hope[p], p == 0, i as f32);
        match (self.desk, me) {
            (true, true) => (x - 128.0 + i * 11.6, y, 0.52),
            (true, false) => (x + 18.0 + i * 8.7, y, 0.4),
            (_, me) => (x + 46.0 + i * if me { 19.0 } else { 16.0 }, y, if me { 0.85 } else { 0.7 }),
        }
    }
    pub fn hope_box(&self, p: PlayerId) -> Rect {
        let ((x, y), me) = (self.hope[p], p == 0);
        if !self.desk { return [x - 9.0, y - if me { 23.0 } else { 20.0 }, if me { 246.0 } else { 216.0 }, if me { 46.0 } else { 40.0 }] }
        if me { [x - 139.0, y - 18.0, 158.0, 36.0] } else { [x - 15.0, y - 15.0, 121.0, 30.0] }
    }

    /// The cards played last, at the left edge, and how many there is room for.
    pub fn past(&self, i: usize) -> Rect {
        if self.desk { [self.inset[0] + 7.0, 104.0 + i as f32 * 25.8, 22.0, 22.0] } else { [4.0 + self.inset[0], 106.0 + i as f32 * 29.0, 22.0, 27.0] }
    }
    pub fn past_room(&self) -> usize { if self.desk { 8 } else { 6 } }

    /// Where a card is shown large before it takes effect.
    pub fn cast(&self, p: PlayerId) -> (f32, f32) {
        if p == 0 { (self.cx, H / 2.0 - 8.0) } else if self.desk { (self.inset[0] + 104.0, 170.0) } else { (self.w - 165.0 - self.inset[1], H / 2.0 - 8.0) }
    }
    /// Where a hand card goes to be looked at.
    pub fn focus(&self, x: f32) -> (f32, f32) {
        if self.desk { (x, 334.0) } else { (x.clamp(100.0 + self.inset[0], self.w - 100.0 - self.inset[1]), H - 128.0) }
    }

    pub fn bottom(&self) -> f32 { self.mat[1] + self.mat[3] }

    /// Unit `i` of `n`. With a gap (where a held card would land) the row spreads to make room.
    pub fn unit(&self, p: PlayerId, i: usize, n: usize, gap: Option<usize>) -> (f32, f32) {
        let (slot, n) = match gap { Some(g) => (i + (i >= g) as usize, n + 1), None => (i, n) };
        (self.cx + (slot as f32 - (n as f32 - 1.0) / 2.0) * self.step, self.row[p])
    }
    /// Where in the row a card dropped at x would stand.
    pub fn slot(&self, x: f32, n: usize) -> usize { (0..n).find(|&i| x < self.unit(0, i, n, None).0).unwrap_or(n) }

    /// My hand, a gentle fan mostly below the edge: x, y, rotation.
    pub fn hand(&self, i: usize, n: usize) -> (f32, f32, f32) {
        let mid = i as f32 - (n as f32 - 1.0) / 2.0;
        if self.desk { return (self.cx + mid * (364.0 / n.max(1) as f32).min(49.8), 381.0 + mid * mid * 1.42, mid * 3.2) }
        // between my hope and my deck where there is room; a narrow screen has to overlap a little
        let (from, to) = (self.hope[0].0 + 276.0, self.deck[0].0 - 74.0);
        let gaps = (n as f32 - 1.0).max(1.0);
        let step = ((to - from) / gaps).clamp(26.0, 62.0);
        let half = step * (n as f32 - 1.0) / 2.0;
        let middle = (self.cx + 40.0).max(from + half).min((to - half).max(self.cx));
        let off = i as f32 - (n as f32 - 1.0) / 2.0;
        (middle + off * step, H + 8.0 + off * off * 1.6, off * 3.2)
    }
    pub fn foe_hand(&self, i: usize, n: usize) -> (f32, f32, f32) {
        let off = i as f32 - (n as f32 - 1.0) / 2.0;
        if self.desk { return (self.cx - 178.0 + off * (230.0 / n.max(1) as f32).min(27.0), -12.0 - off * off * 0.4, 180.0 - off * 4.0) }
        // peeking in between the menu and the opponent's 지형
        (self.cx - 140.0 + off * 10.0, -14.0 + off.abs() * 0.8, 180.0 - off * 4.0)
    }
    /// The opening hand laid out on the table.
    pub fn deal(&self, i: usize, n: usize) -> (f32, f32) {
        let step = (self.mat[2] / n as f32).min(if self.desk { 104.0 } else { 132.0 });
        (self.cx + (i as f32 - (n as f32 - 1.0) / 2.0) * step, 192.0)
    }
}
