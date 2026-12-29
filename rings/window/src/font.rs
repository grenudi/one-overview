//! The letters as straight edges, once for all sizes: the shader covers each pixel by exactly what lies in the letter.

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

/// One letter; lengths in parts of the writing's height, downwards.
#[derive(Clone, Copy, Default)]
pub struct Letter {
    /// The first of its edges and one past the last.
    pub edges: [u32; 2],
    /// Left, top, right, bottom.
    pub bounds: [f32; 4],
    pub wide: f32,
}
const FIRST: u8 = b' ';
const COUNT: usize = 95;

pub struct Fonts {
    /// Regular, bold.
    letters: [[Letter; COUNT]; 2],
    pub edges: Vec<[f32; 4]>,
}

/// The system's writing, as the page has it; where it is not there, others that most systems have.
const PLACES: [[&str; 2]; 5] = [
    ["/usr/share/fonts/noto/NotoSans-Regular.ttf", "/usr/share/fonts/noto/NotoSans-Bold.ttf"],
    ["/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf", "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf"],
    ["/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf"],
    ["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"],
    ["/usr/share/fonts/liberation/LiberationSans-Regular.ttf", "/usr/share/fonts/liberation/LiberationSans-Bold.ttf"],
];

/// Curves as straight pieces, nowhere further off than this part of the height.
const OFF: f32 = 0.0012;

#[derive(Default)]
struct Pen {
    edges: Vec<[f32; 4]>,
    begin: [f32; 2],
    at: [f32; 2],
}
impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        (self.begin, self.at) = ([x, -y], [x, -y]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let to = [x, -y];
        // level edges cover nothing
        if to[1] != self.at[1] {
            self.edges.push([self.at[0], self.at[1], to[0], to[1]]);
        }
        self.at = to;
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let a = [self.at[0], -self.at[1]];
        let n = ((a[0] - 2.0 * cx + x).hypot(a[1] - 2.0 * cy + y) / 4.0 / OFF).sqrt().ceil().max(1.0);
        for i in 1..=n as usize {
            let t = i as f32 / n;
            let at = |a: f32, c: f32, b: f32| a * (1.0 - t) * (1.0 - t) + 2.0 * c * t * (1.0 - t) + b * t * t;
            self.line_to(at(a[0], cx, x), at(a[1], cy, y));
        }
    }
    fn curve_to(&mut self, cx: f32, cy: f32, dx: f32, dy: f32, x: f32, y: f32) {
        let a = [self.at[0], -self.at[1]];
        for i in 1..=12 {
            let t = i as f32 / 12.0;
            let at = |a: f32, c: f32, d: f32, b: f32| {
                a * (1.0 - t).powi(3) + 3.0 * c * t * (1.0 - t) * (1.0 - t) + 3.0 * d * t * t * (1.0 - t) + b * t * t * t
            };
            self.line_to(at(a[0], cx, dx, x), at(a[1], cy, dy, y));
        }
    }
    fn close(&mut self) {
        self.line_to(self.begin[0], -self.begin[1]);
    }
}

impl Fonts {
    pub fn read() -> Result<Fonts, String> {
        let files = PLACES.iter().find_map(|p| Some([std::fs::read(p[0]).ok()?, std::fs::read(p[1]).ok()?]));
        let files = files.ok_or_else(|| format!("none of the fonts is here: {PLACES:?}"))?;
        let mut fonts = Fonts { letters: [[Letter::default(); COUNT]; 2], edges: vec![] };
        for (file, letters) in files.iter().zip(&mut fonts.letters) {
            let font = FontRef::new(file).map_err(|e| e.to_string())?;
            let (map, outlines, wide) =
                (font.charmap(), font.outline_glyphs(), font.glyph_metrics(Size::new(1.0), LocationRef::default()));
            for (n, l) in letters.iter_mut().enumerate() {
                let Some(id) = map.map(char::from(FIRST + n as u8)) else { continue };
                l.wide = wide.advance_width(id).unwrap_or(0.0);
                let mut pen = Pen::default();
                if let Some(g) = outlines.get(id) {
                    g.draw(DrawSettings::unhinted(Size::new(1.0), LocationRef::default()), &mut pen)
                        .map_err(|e| e.to_string())?;
                }
                l.edges[0] = fonts.edges.len() as u32;
                l.bounds = pen.edges.iter().fold([9.0, 9.0, -9.0, -9.0], |b, e| {
                    [b[0].min(e[0]).min(e[2]), b[1].min(e[1]).min(e[3]), b[2].max(e[0]).max(e[2]), b[3].max(e[1]).max(e[3])]
                });
                fonts.edges.append(&mut pen.edges);
                l.edges[1] = fonts.edges.len() as u32;
            }
        }
        Ok(fonts)
    }
    pub fn letter(&self, bold: bool, c: char) -> &Letter {
        let n = u8::try_from(c).ok().and_then(|c| c.checked_sub(FIRST)).map_or(usize::MAX, usize::from);
        let set = &self.letters[usize::from(bold)];
        set.get(n).unwrap_or(&set[usize::from(b'?' - FIRST)])
    }
    /// How long a line of writing is at height 1. No two letters are drawn nearer together for their shapes.
    pub fn wide(&self, bold: bool, text: &str) -> f32 {
        text.chars().map(|c| self.letter(bold, c).wide).sum()
    }
}
