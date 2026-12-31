//! CPU baking: draws card faces, frames, text and blurred shadows into pixmaps, once.
//! `Bake` works in the art's own units (a card is 150 × 210) at a chosen density (pixels per unit).
pub use tiny_skia as tiny;
use tiny_skia::*;
use ttf_parser::{Face, OutlineBuilder};

pub fn rgba(hex: u32) -> Color {
    let [r, g, b, a] = hex.to_be_bytes();
    Color::from_rgba8(r, g, b, a)
}

/// Decode a JPEG or WebP into premultiplied RGBA.
pub fn decode(bytes: &[u8]) -> Pixmap {
    let img = image::load_from_memory(bytes).expect("bundled image decodes").into_rgba8();
    let (w, h) = img.dimensions();
    let mut data = img.into_raw();
    for p in data.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * a + 127) / 255) as u8;
            }
        }
    }
    Pixmap::from_vec(data, IntSize::from_wh(w, h).unwrap()).unwrap()
}

/// The absolute-coordinate subset of SVG path syntax the art uses: M L H V Q C Z.
pub fn svg(d: &str) -> Path {
    let mut pb = PathBuilder::new();
    let (mut cx, mut cy) = (0.0f32, 0.0f32);
    let mut rest = d;
    while let Some(i) = rest.find(|c: char| c.is_ascii_alphabetic()) {
        let cmd = rest.as_bytes()[i];
        let body = &rest[i + 1..];
        let end = body.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(body.len());
        let n = numbers(&body[..end]);
        rest = &body[end..];
        match cmd {
            b'M' => n.chunks_exact(2).enumerate().for_each(|(k, p)| {
                if k == 0 { pb.move_to(p[0], p[1]) } else { pb.line_to(p[0], p[1]) }
                (cx, cy) = (p[0], p[1]);
            }),
            b'L' => n.chunks_exact(2).for_each(|p| {
                pb.line_to(p[0], p[1]);
                (cx, cy) = (p[0], p[1]);
            }),
            b'H' => n.iter().for_each(|&x| { cx = x; pb.line_to(cx, cy) }),
            b'V' => n.iter().for_each(|&y| { cy = y; pb.line_to(cx, cy) }),
            b'Q' => n.chunks_exact(4).for_each(|p| {
                pb.quad_to(p[0], p[1], p[2], p[3]);
                (cx, cy) = (p[2], p[3]);
            }),
            b'C' => n.chunks_exact(6).for_each(|p| {
                pb.cubic_to(p[0], p[1], p[2], p[3], p[4], p[5]);
                (cx, cy) = (p[4], p[5]);
            }),
            b'Z' => pb.close(),
            c => panic!("unsupported path command {}", c as char),
        }
    }
    pb.finish().expect("path is not empty")
}

fn numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut flush = |cur: &mut String| {
        if !cur.is_empty() { out.push(cur.parse().expect("path number")); cur.clear(); }
    };
    for c in s.chars() {
        match c {
            '-' => { flush(&mut cur); cur.push(c) }
            '0'..='9' | '.' => cur.push(c),
            _ => flush(&mut cur),
        }
    }
    flush(&mut cur);
    out
}

pub fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let k = r * 0.4477;
    let (x1, y1) = (x + w, y + h);
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x1 - r, y);
    p.cubic_to(x1 - k, y, x1, y + k, x1, y + r);
    p.line_to(x1, y1 - r);
    p.cubic_to(x1, y1 - k, x1 - k, y1, x1 - r, y1);
    p.line_to(x + r, y1);
    p.cubic_to(x + k, y1, x, y1 - k, x, y1 - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + k, x + k, y, x + r, y);
    p.close();
    p.finish().unwrap()
}

/// Several shapes as one.
pub fn union(paths: &[Path]) -> Path {
    let mut pb = PathBuilder::new();
    for p in paths { pb.push_path(p) }
    pb.finish().expect("paths are not empty")
}

pub fn circle(x: f32, y: f32, r: f32) -> Path {
    PathBuilder::from_circle(x, y, r).unwrap()
}

/// How an illustration is toned: engravings are aged and multiplied into the parchment, paintings gently aged.
/// Rows of r, g, b with a constant term, matching the CSS filters of the 1.x cards.
fn tone(mono: bool) -> [[f32; 4]; 3] {
    let sepia = |t: f32| {
        let u = 1.0 - t;
        [
            [0.393 + 0.607 * u, 0.769 - 0.769 * u, 0.189 - 0.189 * u, 0.0],
            [0.349 - 0.349 * u, 0.686 + 0.314 * u, 0.168 - 0.168 * u, 0.0],
            [0.272 - 0.272 * u, 0.534 - 0.534 * u, 0.131 + 0.869 * u, 0.0],
        ]
    };
    let sat = |s: f32| {
        let (r, g, b) = (0.213, 0.715, 0.072);
        [
            [r + (1.0 - r) * s, g - g * s, b - b * s, 0.0],
            [r - r * s, g + (1.0 - g) * s, b - b * s, 0.0],
            [r - r * s, g - g * s, b + (1.0 - b) * s, 0.0],
        ]
    };
    let gain = |m: [[f32; 4]; 3], c: f32, o: f32| m.map(|r| [r[0] * c, r[1] * c, r[2] * c, r[3] * c + o]);
    let mul = |a: [[f32; 4]; 3], b: [[f32; 4]; 3]| {
        let mut o = [[0.0; 4]; 3];
        for r in 0..3 {
            for c in 0..4 {
                o[r][c] = (0..3).map(|k| a[r][k] * b[k][c]).sum::<f32>() + if c == 3 { a[r][3] } else { 0.0 };
            }
        }
        o
    };
    if mono {
        gain(gain(sepia(0.6), 1.18, 0.5 * (1.0 - 1.18)), 1.04, 0.0)
    } else {
        gain(mul(sat(0.85), sepia(0.2)), 1.06, 0.5 * (1.0 - 1.06))
    }
}

pub struct Bake {
    pub pm: Pixmap,
    /// Covered area in units: x, y, w, h.
    pub rect: [f32; 4],
    d: f32,
}

impl Bake {
    pub fn new(x: f32, y: f32, w: f32, h: f32, density: f32) -> Self {
        let (pw, ph) = ((w * density).ceil().max(1.0) as u32, (h * density).ceil().max(1.0) as u32);
        Bake { pm: Pixmap::new(pw, ph).unwrap(), rect: [x, y, pw as f32 / density, ph as f32 / density], d: density }
    }

    fn tf(&self) -> Transform {
        Transform::from_row(self.d, 0.0, 0.0, self.d, -self.rect[0] * self.d, -self.rect[1] * self.d)
    }

    fn paint(color: Color) -> Paint<'static> {
        Paint { shader: Shader::SolidColor(color), anti_alias: true, ..Default::default() }
    }

    pub fn fill(&mut self, p: &Path, color: Color) -> &mut Self {
        self.pm.fill_path(p, &Self::paint(color), FillRule::Winding, self.tf(), None);
        self
    }

    pub fn stroke(&mut self, p: &Path, color: Color, width: f32) -> &mut Self {
        let s = Stroke { width, line_join: LineJoin::Round, line_cap: LineCap::Round, ..Default::default() };
        self.pm.stroke_path(p, &Self::paint(color), &s, self.tf(), None);
        self
    }

    fn gradient(from: (f32, f32), to: (f32, f32), stops: &[(f32, u32)]) -> Paint<'static> {
        let st = stops.iter().map(|&(p, c)| GradientStop::new(p, rgba(c))).collect();
        let sh = LinearGradient::new(Point::from_xy(from.0, from.1), Point::from_xy(to.0, to.1), st, SpreadMode::Pad, Transform::identity());
        Paint { shader: sh.expect("valid gradient"), anti_alias: true, ..Default::default() }
    }

    pub fn fill_gradient(&mut self, p: &Path, from: (f32, f32), to: (f32, f32), stops: &[(f32, u32)]) -> &mut Self {
        self.pm.fill_path(p, &Self::gradient(from, to, stops), FillRule::Winding, self.tf(), None);
        self
    }

    pub fn stroke_gradient(&mut self, p: &Path, width: f32, from: (f32, f32), to: (f32, f32), stops: &[(f32, u32)]) -> &mut Self {
        let s = Stroke { width, ..Default::default() };
        self.pm.stroke_path(p, &Self::gradient(from, to, stops), &s, self.tf(), None);
        self
    }

    pub fn fill_radial(&mut self, p: &Path, c: (f32, f32), r: f32, stops: &[(f32, u32)]) -> &mut Self {
        let st = stops.iter().map(|&(p, c)| GradientStop::new(p, rgba(c))).collect();
        let c = Point::from_xy(c.0, c.1);
        let sh = RadialGradient::new(c, c, r, st, SpreadMode::Pad, Transform::identity());
        let paint = Paint { shader: sh.expect("valid gradient"), anti_alias: true, ..Default::default() };
        self.pm.fill_path(p, &paint, FillRule::Winding, self.tf(), None);
        self
    }

    /// Stretch an image over a rectangle, optionally clipped to a path.
    pub fn image(&mut self, img: &Pixmap, x: f32, y: f32, w: f32, h: f32, opacity: f32, clip: Option<&Path>) -> &mut Self {
        self.image_with(img, [x, y, w, h], opacity, clip, BlendMode::SourceOver);
        self
    }

    fn image_with(&mut self, img: &Pixmap, [x, y, w, h]: [f32; 4], opacity: f32, clip: Option<&Path>, blend_mode: BlendMode) {
        // tiny-skia does not filter when shrinking far, so halve first until within 2×
        let mut src = std::borrow::Cow::Borrowed(img);
        while src.width() as f32 > 2.0 * w * self.d && src.width() > 2 && src.height() > 2 {
            src = std::borrow::Cow::Owned(halve(&src));
        }
        let t = Transform::from_row(w / src.width() as f32, 0.0, 0.0, h / src.height() as f32, x, y);
        let paint = Paint {
            shader: Pattern::new(src.as_ref().as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, opacity, t),
            anti_alias: true,
            blend_mode,
            ..Default::default()
        };
        let rect = PathBuilder::from_rect(Rect::from_xywh(x, y, w, h).unwrap());
        let mask = clip.map(|c| self.mask(c));
        self.pm.fill_path(&rect, &paint, FillRule::Winding, self.tf(), mask.as_ref());
    }

    fn mask(&self, p: &Path) -> Mask {
        let mut m = Mask::new(self.pm.width(), self.pm.height()).unwrap();
        m.fill_path(p, FillRule::Winding, true, self.tf());
        m
    }

    /// An illustration filling a box (CSS `object-fit: cover`) over parchment, clipped to its window.
    pub fn art(&mut self, img: &Pixmap, [x, y, w, h]: [f32; 4], focus: (f32, f32), mono: bool, clip: &Path) -> &mut Self {
        let m = tone(mono);
        let mut toned = img.clone();
        for p in toned.data_mut().chunks_exact_mut(4) {
            let c = [p[0] as f32, p[1] as f32, p[2] as f32];
            for k in 0..3 {
                p[k] = (m[k][0] * c[0] + m[k][1] * c[1] + m[k][2] * c[2] + m[k][3] * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
        self.fill(clip, rgba(0xe2cc9cff));
        let (iw, ih) = (img.width() as f32, img.height() as f32);
        let s = (w / iw).max(h / ih);
        let (dw, dh) = (iw * s, ih * s);
        let at = [x - (dw - w) * focus.0, y - (dh - h) * focus.1, dw, dh];
        self.image_with(&toned, at, 1.0, Some(clip), if mono { BlendMode::Multiply } else { BlendMode::SourceOver });
        self
    }

    /// Gaussian-like blur of everything drawn so far (three box passes). `sigma` is in units.
    pub fn blur(&mut self, sigma: f32) -> &mut Self {
        let r = (sigma * self.d * 0.94).round().max(1.0) as usize;
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        let mut a = self.pm.data().to_vec();
        let mut b = vec![0u8; a.len()];
        for _ in 0..3 {
            box_blur(&a, &mut b, w, h, r, 4, w * 4);
            box_blur(&b, &mut a, h, w, r, w * 4, 4);
        }
        self.pm.data_mut().copy_from_slice(&a);
        self
    }

    /// Keep only what lies inside the path.
    pub fn clip(&mut self, p: &Path) -> &mut Self {
        let m = self.mask(p);
        self.pm.apply_mask(&m);
        self
    }

    /// Draw another bake with the same area on top.
    pub fn density(&self) -> f32 { self.pm.width() as f32 / self.rect[2] }
    /// Lay over a picture of the same place baked at another density.
    pub fn over_scaled(&mut self, o: &Bake) -> &mut Self { let [x, y, w, h] = o.rect; self.image(&o.pm, x, y, w, h, 1.0, None) }
    pub fn over(&mut self, o: &Bake) -> &mut Self {
        self.pm.draw_pixmap(0, 0, o.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        self
    }

    pub fn text(&mut self, font: &Font, t: &Text) -> &mut Self {
        let lines = t.lines(font);
        let lh = t.size * t.line_height;
        let top = if t.top { t.y } else { t.y - lh * lines.len() as f32 / 2.0 };
        for (i, line) in lines.iter().enumerate() {
            let x = if t.left { t.x } else { t.x - t.measure(font, line) / 2.0 };
            let base = top + lh * (i as f32 + 0.5) + t.size * font.middle();
            let [plain, strong] = t.outline(font, line, x, base);
            for p in [&plain, &strong].into_iter().flatten() {
                if let Some((c, sw)) = t.stroke { self.stroke(p, rgba(c), sw); }
            }
            if let Some(p) = plain { self.fill(&p, rgba(t.color)); }
            if let Some(p) = strong { self.fill(&p, rgba(t.strong.map_or(t.color, |s| s.1))); }
        }
        self
    }
}

fn halve(p: &Pixmap) -> Pixmap {
    let (w, h) = (p.width() / 2, p.height() / 2);
    let mut o = Pixmap::new(w, h).unwrap();
    let (sw, s) = (p.width() as usize * 4, p.data());
    for (y, row) in o.data_mut().chunks_exact_mut(w as usize * 4).enumerate() {
        for (i, c) in row.iter_mut().enumerate() {
            let a = y * 2 * sw + (i / 4) * 8 + i % 4;
            *c = ((s[a] as u16 + s[a + 4] as u16 + s[a + sw] as u16 + s[a + sw + 4] as u16 + 2) / 4) as u8;
        }
    }
    o
}

/// One box pass along lines of `n` pixels (`step` bytes apart); there are `lines` lines, `stride` bytes apart.
fn box_blur(src: &[u8], dst: &mut [u8], n: usize, lines: usize, r: usize, step: usize, stride: usize) {
    let div = (2 * r + 1) as u32;
    for l in 0..lines {
        for c in 0..4 {
            let at = |i: usize| l * stride + i * step + c;
            let mut sum: u32 = (0..=r.min(n - 1)).map(|i| src[at(i)] as u32).sum();
            for i in 0..n {
                dst[at(i)] = (sum / div) as u8;
                if i + r + 1 < n { sum += src[at(i + r + 1)] as u32 }
                if i >= r { sum -= src[at(i - r)] as u32 }
            }
        }
    }
}

/// A paragraph, centred on (x, y) unless told otherwise. Lines break at spaces and at newlines.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub size: f32,
    pub color: u32,
    pub stroke: Option<(u32, f32)>,
    pub spacing: f32,
    pub line_height: f32,
    /// Lines start at x instead of being centred on it.
    pub left: bool,
    /// y is the top of the paragraph instead of its middle.
    pub top: bool,
    /// Font and colour of the words written in «…».
    pub strong: Option<(&'a Font, u32)>,
}

/// A character, and whether it is emphasised.
type Glyph = (char, bool);

impl<'a> Text<'a> {
    pub fn new(text: &'a str, x: f32, y: f32, width: f32, size: f32, color: u32) -> Self {
        Text { text, x, y, width, size, color, stroke: None, spacing: 0.0, line_height: 1.25, left: false, top: false, strong: None }
    }
    pub fn stroke(mut self, color: u32, width: f32) -> Self { self.stroke = Some((color, width)); self }
    pub fn spacing(mut self, s: f32) -> Self { self.spacing = s; self }
    pub fn line_height(mut self, h: f32) -> Self { self.line_height = h; self }
    pub fn left(mut self) -> Self { self.left = true; self }
    pub fn top(mut self) -> Self { self.top = true; self }
    pub fn strong(mut self, font: &'a Font, color: u32) -> Self { self.strong = Some((font, color)); self }

    pub fn height(&self, font: &Font) -> f32 { self.lines(font).len() as f32 * self.size * self.line_height }
    /// Width of the longest line.
    pub fn widest(&self, font: &Font) -> f32 { self.lines(font).iter().map(|l| self.measure(font, l)).fold(0.0, f32::max) }

    fn font<'f>(&'f self, plain: &'f Font, strong: bool) -> &'f Font { self.strong.filter(|_| strong).map_or(plain, |s| s.0) }

    fn measure(&self, font: &Font, line: &[Glyph]) -> f32 {
        line.iter().map(|&(c, b)| self.font(font, b).advance(c, self.size)).sum::<f32>() + self.spacing * line.len().saturating_sub(1) as f32
    }

    fn lines(&self, font: &Font) -> Vec<Vec<Glyph>> {
        let mut out = Vec::new();
        let mut strong = false;
        for para in self.text.split('\n') {
            let mut line: Vec<Glyph> = Vec::new();
            for word in para.split(' ') {
                let mut glyphs = Vec::new();
                for c in word.chars() {
                    match c {
                        '«' if self.strong.is_some() => strong = true,
                        '»' if self.strong.is_some() => strong = false,
                        c => glyphs.push((c, strong)),
                    }
                }
                let kept = line.len();
                if kept > 0 { line.push((' ', false)) }
                line.extend_from_slice(&glyphs);
                if self.measure(font, &line) <= self.width { continue }
                line.truncate(kept);
                if kept > 0 { out.push(std::mem::take(&mut line)) }
                // a word wider than the line is broken between characters
                for g in glyphs {
                    line.push(g);
                    if line.len() > 1 && self.measure(font, &line) > self.width {
                        line.pop();
                        out.push(std::mem::replace(&mut line, vec![g]));
                    }
                }
            }
            out.push(line);
        }
        out
    }

    /// Outlines of the plain and the emphasised characters of a line.
    fn outline(&self, font: &Font, line: &[Glyph], mut x: f32, y: f32) -> [Option<Path>; 2] {
        let mut pb = [PathBuilder::new(), PathBuilder::new()];
        for &(c, b) in line {
            let f = self.font(font, b);
            if let Some(g) = f.face.glyph_index(c) {
                f.face.outline_glyph(g, &mut Pen { pb: &mut pb[b as usize], s: self.size / f.em, x, y });
            }
            x += f.advance(c, self.size) + self.spacing;
        }
        pb.map(PathBuilder::finish)
    }
}

pub struct Font {
    face: Face<'static>,
    em: f32,
}

struct Pen<'a> { pb: &'a mut PathBuilder, s: f32, x: f32, y: f32 }
impl OutlineBuilder for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) { self.pb.move_to(self.x + x * self.s, self.y - y * self.s) }
    fn line_to(&mut self, x: f32, y: f32) { self.pb.line_to(self.x + x * self.s, self.y - y * self.s) }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.pb.quad_to(self.x + a * self.s, self.y - b * self.s, self.x + x * self.s, self.y - y * self.s)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let (s, ox, oy) = (self.s, self.x, self.y);
        self.pb.cubic_to(ox + a * s, oy - b * s, ox + c * s, oy - d * s, ox + x * s, oy - y * s)
    }
    fn close(&mut self) { self.pb.close() }
}

impl Font {
    pub fn new(bytes: &'static [u8]) -> Self {
        let face = Face::parse(bytes, 0).expect("bundled font parses");
        let em = face.units_per_em() as f32;
        Font { face, em }
    }

    /// Choose the weight of a variable font.
    pub fn weight(mut self, w: f32) -> Self {
        self.face.set_variation(ttf_parser::Tag::from_bytes(b"wght"), w);
        self
    }

    pub fn has(&self, c: char) -> bool { self.face.glyph_index(c).is_some() }

    /// Distance from a line's visual middle down to its baseline, per unit of font size.
    fn middle(&self) -> f32 {
        self.face.capital_height().filter(|&h| h > 0).map_or(0.36, |h| h as f32 / self.em / 2.0)
    }

    fn advance(&self, c: char, size: f32) -> f32 {
        let g = self.face.glyph_index(c).unwrap_or_default();
        self.face.glyph_hor_advance(g).unwrap_or(0) as f32 / self.em * size
    }

    pub fn width(&self, s: &str, size: f32, spacing: f32) -> f32 {
        let n = s.chars().count();
        s.chars().map(|c| self.advance(c, size)).sum::<f32>() + spacing * n.saturating_sub(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> Font { Font::new(include_bytes!("../../../apps/mobile/assets/fonts/NanumMyeongjo-Regular.ttf")) }
    fn lines(t: &Text) -> Vec<String> { t.lines(&font()).iter().map(|l| l.iter().map(|g| g.0).collect()).collect() }

    #[test]
    fn 문단은_띄어쓰기에서_줄을_바꾸고_폭을_넘지_않는다() {
        let t = Text::new("아군 하수인 모두에게 은신을 부여합니다", 0.0, 0.0, 60.0, 10.0, 0);
        let l = lines(&t);
        assert!(l.len() > 1);
        assert_eq!(l.join(" "), t.text);
        assert!(t.widest(&font()) <= 60.0);
    }

    #[test]
    fn 한_줄보다_긴_낱말은_글자_사이에서_끊는다() {
        let t = Text::new("가나다라마바사아자차카타파하", 0.0, 0.0, 40.0, 10.0, 0);
        assert!(lines(&t).len() > 2);
        assert_eq!(lines(&t).concat(), t.text);
    }

    #[test]
    fn 강조_표시는_글자로_나오지_않는다() {
        let f = font();
        let t = Text::new("«방패벽»을 먼저\n무너뜨리세요", 0.0, 0.0, 900.0, 10.0, 0).strong(&f, 1);
        let l = t.lines(&f);
        assert_eq!(l.iter().map(|l| l.iter().map(|g| g.0).collect::<String>()).collect::<Vec<_>>(), ["방패벽을 먼저", "무너뜨리세요"]);
        assert_eq!(l[0].iter().filter(|g| g.1).count(), 3);
    }
}
