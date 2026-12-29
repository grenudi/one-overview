//! The page's colours, light and dark.

use rings::scene::{Paint, Tint};

type Rgb = [f32; 3];
#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: Rgb,
    ink: Rgb,
    soft: Rgb,
    line: Rgb,
    shell: Rgb,
    layers: [Rgb; 4],
    /// What a band's colour is mixed with between two of its numbers.
    pale: Rgb,
}

const fn hex(v: u32) -> Rgb {
    [(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}
pub const LIGHT: Palette = Palette {
    paper: hex(0xfbfaf7),
    ink: hex(0x22262b),
    soft: hex(0x5d656e),
    line: hex(0xd9d6cd),
    shell: hex(0xffffff),
    layers: [hex(0x8a5a00), hex(0x7a3fb0), hex(0x1261b5), hex(0x0b7a53)],
    pale: hex(0x8a877f),
};
pub const DARK: Palette = Palette {
    paper: hex(0x15181c),
    ink: hex(0xe7e9ec),
    soft: hex(0xa3abb4),
    line: hex(0x363c44),
    shell: hex(0x1f242a),
    layers: [hex(0xe0a83e), hex(0xc08af0), hex(0x6fb1f5), hex(0x4fc798)],
    pale: hex(0x949ca5),
};
/// Full under a number, a little paler between two.
const TONES: [f32; 5] = [1.0, 0.95, 0.9, 0.85, 0.8];

impl Palette {
    pub fn of(&self, (tint, there): Paint) -> [f32; 4] {
        let [r, g, b] = match tint {
            Tint::Paper => self.paper,
            Tint::Ink => self.ink,
            Tint::Soft => self.soft,
            Tint::Line => self.line,
            Tint::Box => self.shell,
            Tint::Aim => self.layers[2],
            Tint::Layer(l) => self.layers[l % 4],
        };
        [r, g, b, there as f32]
    }
    /// Five tones for each of four layers.
    pub fn tones(&self) -> Vec<[f32; 4]> {
        let mixed = |c: Rgb, part: f32| {
            let (a, b) = (oklab(c), oklab(self.pale));
            let [r, g, b] = rgb([0, 1, 2].map(|i| a[i] * part + b[i] * (1.0 - part)));
            [r, g, b, 1.0]
        };
        self.layers.iter().flat_map(|&c| TONES.map(|t| mixed(c, t))).collect()
    }
}

fn rows(m: [[f32; 3]; 3], v: Rgb) -> Rgb {
    m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
}
fn oklab(c: Rgb) -> Rgb {
    let c = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    let l = rows(
        [
            [0.412_221_46, 0.536_332_55, 0.051_445_995],
            [0.211_903_5, 0.680_699_5, 0.107_396_96],
            [0.088_302_46, 0.281_718_85, 0.629_978_7],
        ],
        c,
    )
    .map(f32::cbrt);
    rows(
        [
            [0.210_454_26, 0.793_617_8, -0.004_072_047],
            [1.977_998_5, -2.428_592_2, 0.450_593_7],
            [0.025_904_037, 0.782_771_77, -0.808_675_77],
        ],
        l,
    )
}
fn rgb(c: Rgb) -> Rgb {
    let l =
        rows([[1.0, 0.396_337_78, 0.215_803_76], [1.0, -0.105_561_346, -0.063_854_17], [1.0, -0.089_484_18, -1.291_485_5]], c)
            .map(|v| v * v * v);
    let c = rows(
        [
            [4.076_741_7, -3.307_711_6, 0.230_969_94],
            [-1.268_438, 2.609_757_4, -0.341_319_4],
            [-0.004_196_086_3, -0.703_418_6, 1.707_614_7],
        ],
        l,
    );
    c.map(|v| if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }).map(|v| v.clamp(0.0, 1.0))
}
