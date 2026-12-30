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
    pub pending: Vec<(Tile, Vec<u8>)>,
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
        let mut tiles = Vec::new();
        let mut y = 0;
        while y < ph {
            let h = (ph - y).min(LAYER);
            let mut x = 0;
            while x < pw {
                let w = (pw - x).min(LAYER);
                let (layer, ax, ay) = self.place(w, h);
                let mut data = Vec::with_capacity((w * h * 4) as usize);
                for row in y..y + h {
                    let a = ((row * pw + x) * 4) as usize;
                    data.extend_from_slice(&pm.data()[a..a + (w * 4) as usize]);
                }
                let (sx, sy) = (rect[2] / pw as f32, rect[3] / ph as f32);
                let tile = Tile {
                    layer,
                    px: [ax, ay, w, h],
                    rect: [rect[0] + x as f32 * sx, rect[1] + y as f32 * sy, w as f32 * sx, h as f32 * sy],
                };
                self.pending.push((tile, data));
                tiles.push(tile);
                x += w;
            }
            y += h;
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
}
