//! What stands around the picture: a button for each layer above it, the things without ties below. In the window's own points.

use crate::font::Fonts;
use rings::place::Rect;
use rings::scene::{Block, Paint, Sheet, Stroke, Tint, Words};
use rings::sizes::Layers;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Switch(usize),
    AllBack,
}

/// What the panel tells.
pub struct Told<'a> {
    pub names: &'a [String],
    pub layers: &'a Layers,
    /// Some box has a size of its own.
    pub own: bool,
    pub alone: &'a [String],
    pub times: Option<String>,
}

pub struct Panel<'a> {
    pub sheet: Sheet<'a>,
    pub buttons: Vec<(Rect, Action)>,
    /// The room left for the picture.
    pub room: Rect,
}

const EDGE: f64 = 12.0;
const HIGH: f64 = 44.0;
const GAP: f64 = 6.0;
const NONE: Paint = (Tint::Ink, 0.0);

/// The room does not hang on what is told, only on how many things there are to name: nothing moves when a button changes.
pub fn panel<'a>(told: &Told<'a>, fonts: &Fonts, [w, h]: [f64; 2]) -> Panel<'a> {
    let mut s = Sheet::default();
    let mut buttons = vec![];
    let wide = ((w - 2.0 * EDGE + GAP) / told.names.len() as f64 - GAP).min(160.5);
    for (n, name) in told.names.iter().enumerate() {
        let at = Rect { x: EDGE + n as f64 * (wide + GAP), y: EDGE, w: wide, h: HIGH };
        let behind = told.layers.behind(n);
        let (own, there) = (Tint::Layer(n), if behind.is_none() { 0.45 } else { 1.0 });
        let front = behind == Some(0);
        let inside = Rect { x: at.x + 1.0, y: at.y + 1.0, w: at.w - 2.0, h: at.h - 2.0 };
        s.blocks.push(Block {
            at: inside,
            round: 7.0,
            fill: if front { (own, 1.0) } else { NONE },
            line: if behind.is_some() { (own, 1.0) } else { NONE },
            thick: 2.0,
        });
        if behind.is_none() {
            dashes(&mut s.strokes, &inside, (own, there));
        }
        let paint = (if front { Tint::Paper } else { own }, there);
        let middle = at.x + at.w / 2.0;
        let says = match behind {
            None => Cow::Borrowed("hidden"),
            Some(0) => Cow::Borrowed("in front"),
            Some(n) => Cow::Owned(format!("{n} behind")),
        };
        s.words.push(Words { at: [middle, at.y + 20.0], high: 15.0, bold: true, paint, text: Cow::Borrowed(name) });
        s.words.push(Words { at: [middle, at.y + 35.0], high: 12.0, bold: false, paint, text: says });
        buttons.push((at, Action::Switch(n)));
    }
    let mut right = w - EDGE;
    if told.own {
        let text = "All automatic";
        let wide = f64::from(fonts.wide(true, text)) * 15.0 + 28.0;
        let at = Rect { x: right - wide, y: EDGE, w: wide, h: HIGH };
        if at.x > EDGE + told.names.len() as f64 * 166.5 {
            s.blocks.push(Block { at, round: 8.0, fill: NONE, line: (Tint::Soft, 1.0), thick: 1.5 });
            s.words.push(Words {
                at: [at.x + wide / 2.0, at.y + 27.0],
                high: 15.0,
                bold: true,
                paint: (Tint::Ink, 1.0),
                text: Cow::Borrowed(text),
            });
            buttons.push((at, Action::AllBack));
            right = at.x - EDGE;
        }
    }
    if let Some(times) = &told.times {
        for (n, line) in times.lines().enumerate() {
            let wide = f64::from(fonts.wide(false, line)) * 12.0;
            s.words.push(Words {
                at: [right - wide / 2.0, EDGE + 11.0 + 15.0 * n as f64],
                high: 12.0,
                bold: false,
                paint: (Tint::Soft, 1.0),
                text: Cow::Owned(line.to_string()),
            });
        }
    }

    // the things without ties, in as many rows as they need, each row in the middle
    // how long a row is, and in it from where each word goes, the word, and whether it is a thing
    type Row<'a> = (f64, Vec<(f64, &'a str, bool)>);
    let mut rows: Vec<Row> = vec![(0.0, vec![])];
    let head = "No ties here:";
    let word = |t: &str| f64::from(fonts.wide(false, t)) * 13.0;
    for (text, chip) in
        std::iter::once((head, false)).filter(|_| !told.alone.is_empty()).chain(told.alone.iter().map(|a| (&a[..], true)))
    {
        let wide = word(text) + if chip { 14.0 + 6.0 } else { 6.0 };
        if rows[rows.len() - 1].0 + wide > w - 2.0 * EDGE && !rows[rows.len() - 1].1.is_empty() {
            rows.push((0.0, vec![]));
        }
        let row = rows.last_mut().expect("there is a row");
        row.1.push((row.0, text, chip));
        row.0 += wide;
    }
    const ROW: f64 = 25.0;
    let below = if told.alone.is_empty() { EDGE } else { rows.len() as f64 * ROW + 10.0 };
    for (n, (long, row)) in rows.iter().enumerate() {
        let y = h - below + 2.0 + n as f64 * ROW;
        for &(x, text, chip) in row {
            let x = (w - long) / 2.0 + x;
            let wide = word(text) + if chip { 14.0 } else { 0.0 };
            if chip {
                s.blocks.push(Block {
                    at: Rect { x: x + 0.5, y: y + 0.5, w: wide - 1.0, h: 20.5 },
                    round: 3.5,
                    fill: (Tint::Box, 1.0),
                    line: (Tint::Soft, 1.0),
                    thick: 1.0,
                });
            }
            s.words.push(Words {
                at: [x + wide / 2.0, y + 15.0],
                high: 13.0,
                bold: false,
                paint: (if chip { Tint::Ink } else { Tint::Soft }, 1.0),
                text: Cow::Borrowed(text),
            });
        }
    }
    let top = EDGE + HIGH + 8.0;
    Panel { sheet: s, buttons, room: Rect { x: 2.0, y: top, w: (w - 4.0).max(100.0), h: (h - below - 6.0 - top).max(100.0) } }
}

fn dashes(out: &mut Vec<Stroke>, r: &Rect, paint: Paint) {
    let (a, b) = ([r.x, r.y], [r.x + r.w, r.y + r.h]);
    for [from, to] in [[a, [b[0], a[1]]], [[b[0], a[1]], b], [b, [a[0], b[1]]], [[a[0], b[1]], a]] {
        let long = (to[0] - from[0]).hypot(to[1] - from[1]);
        let on = |v: f64| [from[0] + (to[0] - from[0]) * v / long, from[1] + (to[1] - from[1]) * v / long];
        let n = ((long - 8.0) / 9.0).floor().max(1.0);
        let step = (long - 8.0) / n;
        out.extend((0..n as usize).map(|i| 4.0 + step * (i as f64 + 0.2)).map(|v| Stroke {
            from: on(v),
            to: on(v + step * 0.6),
            thick: 2.0,
            paint,
        }));
    }
}

/// The same on a screen with so many pixels to a point.
pub fn scaled<'a>(s: &Sheet<'a>, zoom: f64) -> Sheet<'a> {
    let p = |q: [f64; 2]| q.map(|v| v * zoom);
    Sheet {
        blocks: s
            .blocks
            .iter()
            .map(|b| Block {
                at: Rect { x: b.at.x * zoom, y: b.at.y * zoom, w: b.at.w * zoom, h: b.at.h * zoom },
                round: b.round * zoom,
                thick: b.thick * zoom,
                ..*b
            })
            .collect(),
        strokes: s.strokes.iter().map(|l| Stroke { from: p(l.from), to: p(l.to), thick: l.thick * zoom, ..*l }).collect(),
        words: s.words.iter().map(|w| Words { at: p(w.at), high: w.high * zoom, ..w.clone() }).collect(),
    }
}
