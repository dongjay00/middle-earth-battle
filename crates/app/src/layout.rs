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
pub mod size {
    pub const UNIT: f32 = 0.6;
    pub const HERO: f32 = 0.5;
    pub const POWER: f32 = 0.52;
    pub const HAND: f32 = 0.56;
    pub const FOCUS: f32 = 1.12;
    pub const CAST: f32 = 1.25;
    pub const BACK: f32 = 0.36;
    pub const PILE: f32 = 0.29;
    pub const PLACE: f32 = 0.48;
    pub const DEAL: f32 = 0.78;
}

/// Pairs are indexed by player: me, then the opponent.
#[derive(Clone, Debug)]
pub struct Layout {
    pub w: f32,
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
    step: f32,
}

impl Layout {
    pub fn new(w: f32, left: f32, right: f32) -> Self {
        let mat = [30.0 + left, 100.0, w - 148.0 - left - right, 182.0];
        let cx = mat[0] + mat[2] / 2.0;
        Layout {
            w, inset: [left, right], mat, cx,
            row: [236.0, 146.0],
            hero: [(cx, 318.0), (cx, 50.0)],
            power: [(cx + 74.0, 322.0), (cx + 74.0, 46.0)],
            place: [(cx - 80.0, 320.0), (cx - 80.0, 48.0)],
            deck: [(w - 56.0 - right, 288.0), (w - 56.0 - right, 96.0)],
            hope: [(14.0 + left, 380.0), (w - 250.0 - right, 22.0)],
            end: [w - 106.0 - right, 172.0, 96.0, 40.0],
            menu: [10.0 + left, 10.0, 56.0, 26.0],
            step: ((mat[2] - 16.0) / 7.0).min(76.0),
        }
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
        // peeking in between the menu and the opponent's 지형
        (self.cx - 140.0 + off * 10.0, -14.0 + off.abs() * 0.8, 180.0 - off * 4.0)
    }
    /// The opening hand laid out on the table.
    pub fn deal(&self, i: usize, n: usize) -> (f32, f32) {
        let step = (self.mat[2] / n as f32).min(132.0);
        (self.cx + (i as f32 - (n as f32 - 1.0) / 2.0) * step, 192.0)
    }
}
