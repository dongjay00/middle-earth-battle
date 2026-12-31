//! Shelf packer for the layers of an array texture. Pixmaps larger than a layer are split into tiles.
use tiny_skia::Pixmap;

pub const LAYER: u32 = 2048;
const GAP: u32 = 2;

/// One rectangle of a sprite: where it sits in the atlas and in the sprite's own unit space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub layer: u32,
    /// Atlas rectangle in pixels: x, y, width, height.
    pub px: [u32; 4],
    /// Rectangle in sprite units: x, y, width, height.
    pub rect: [f32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct Sprite {
    pub tiles: Vec<Tile>,
}

#[derive(Default)]
struct Shelf {
    y: u32,
    h: u32,
    x: u32,
}

#[derive(Default)]
struct Layer {
    shelves: Vec<Shelf>,
    bottom: u32,
}

#[derive(Default)]
pub struct Atlas {
    layers: Vec<Layer>,
    /// Pixels waiting to be uploaded.
    pub pending: Vec<Patch>,
}

/// Pixels for a rectangle (x, y, width, height) of a layer.
pub struct Patch {
    pub layer: u32,
    pub px: [u32; 4],
    pub data: Vec<u8>,
}

/// Cut a length into parts that leave room for a pixel of the neighbours: (start, length).
fn split(n: u32) -> impl Iterator<Item = (u32, u32)> {
    let step = if n <= LAYER { LAYER } else { LAYER - 2 };
    (0..n.div_ceil(step)).map(move |i| (i * step, (n - i * step).min(step)))
}

impl Atlas {
    pub fn layer_count(&self) -> u32 {
        self.layers.len() as u32
    }

    fn place(&mut self, w: u32, h: u32) -> (u32, u32, u32) {
        assert!(w <= LAYER && h <= LAYER, "tile {w}x{h} does not fit a layer");
        let (gw, gh) = ((w + GAP).min(LAYER), (h + GAP).min(LAYER));
        for (li, l) in self.layers.iter_mut().enumerate() {
            // the tightest shelf that is tall enough, unless it would waste over a third of its height
            let best = l
                .shelves
                .iter_mut()
                .filter(|s| s.h >= gh && LAYER - s.x >= gw && gh * 3 >= s.h * 2)
                .min_by_key(|s| s.h);
            if let Some(s) = best {
                let at = (li as u32, s.x, s.y);
                s.x += gw;
                return at;
            }
            if LAYER - l.bottom >= gh {
                let y = l.bottom;
                l.shelves.push(Shelf { y, h: gh, x: gw });
                l.bottom += gh;
                return (li as u32, 0, y);
            }
        }
        self.layers.push(Layer { shelves: vec![Shelf { y: 0, h: gh, x: gw }], bottom: gh });
        (self.layers.len() as u32 - 1, 0, 0)
    }

    /// Add a pixmap covering `rect` (sprite units: x, y, w, h).
    pub fn add(&mut self, pm: &Pixmap, rect: [f32; 4]) -> Sprite {
        let (pw, ph) = (pm.width(), pm.height());
        let (sx, sy) = (rect[2] / pw as f32, rect[3] / ph as f32);
        let mut tiles = Vec::new();
        for (y, h) in split(ph) {
            for (x, w) in split(pw) {
                // where a picture is cut, each part keeps a pixel of its neighbour, or filtering would show the seam
                let (l, t) = (x.min(1), y.min(1));
                let (fw, fh) = (l + w + (x + w < pw) as u32, t + h + (y + h < ph) as u32);
                let (layer, ax, ay) = self.place(fw, fh);
                let mut data = Vec::with_capacity((fw * fh * 4) as usize);
                for row in y - t..y - t + fh {
                    let a = ((row * pw + x - l) * 4) as usize;
                    data.extend_from_slice(&pm.data()[a..a + (fw * 4) as usize]);
                }
                self.pending.push(Patch { layer, px: [ax, ay, fw, fh], data });
                tiles.push(Tile { layer, px: [ax + l, ay + t, w, h], rect: [rect[0] + x as f32 * sx, rect[1] + y as f32 * sy, w as f32 * sx, h as f32 * sy] });
            }
        }
        Sprite { tiles }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlap(a: &Tile, b: &Tile) -> bool {
        a.layer == b.layer
            && a.px[0] < b.px[0] + b.px[2]
            && b.px[0] < a.px[0] + a.px[2]
            && a.px[1] < b.px[1] + b.px[3]
            && b.px[1] < a.px[1] + a.px[3]
    }

    #[test]
    fn 조각들은_서로_겹치지_않고_레이어_안에_들어간다() {
        let mut a = Atlas::default();
        let mut all = Vec::new();
        for i in 0..200u32 {
            let pm = Pixmap::new(40 + (i * 37) % 500, 30 + (i * 53) % 600).unwrap();
            all.extend(a.add(&pm, [0.0, 0.0, 1.0, 1.0]).tiles);
        }
        for (i, t) in all.iter().enumerate() {
            assert!(t.px[0] + t.px[2] <= LAYER && t.px[1] + t.px[3] <= LAYER);
            assert!(all[i + 1..].iter().all(|o| !overlap(t, o)));
        }
    }

    #[test]
    fn 레이어보다_큰_그림은_나뉘어도_전체_영역을_덮는다() {
        let mut a = Atlas::default();
        let s = a.add(&Pixmap::new(5000, 100).unwrap(), [10.0, 0.0, 500.0, 10.0]);
        assert_eq!(s.tiles.len(), 3);
        let w: f32 = s.tiles.iter().map(|t| t.rect[2]).sum();
        assert!((w - 500.0).abs() < 1e-3);
        assert_eq!(s.tiles[0].rect[0], 10.0);
    }

    #[test]
    fn 나뉜_조각은_이웃의_한_줄을_함께_가져_이음새가_없다() {
        let mut pm = Pixmap::new(3000, 4).unwrap();
        for (i, p) in pm.data_mut().chunks_exact_mut(4).enumerate() { let x = i % 3000; p.copy_from_slice(&[(x >> 8) as u8, x as u8, 0, 255]) }
        let mut a = Atlas::default();
        let s = a.add(&pm, [0.0, 0.0, 3000.0, 4.0]);
        let at = |p: &Patch, x: u32| { let i = ((x - p.px[0]) * 4) as usize; (p.data[i] as u32) << 8 | p.data[i + 1] as u32 };
        let (left, right) = (&s.tiles[0], &s.tiles[1]);
        let cut = left.rect[2] as u32;
        assert_eq!(at(&a.pending[0], left.px[0] + left.px[2]), cut);
        assert_eq!(at(&a.pending[1], right.px[0] - 1), cut - 1);
        assert_eq!(at(&a.pending[1], right.px[0]), cut);
    }
}
