//! What there is to draw, as plain data in the pixels of the screen, from the back to the front: `under`, the links, `over`. No colour is
//! named here but by what it is for; whoever draws has the colours, the letters and the layers' names' widths.

use crate::frame::Frame;
use crate::place::Rect;
use crate::rows::Rows;
use crate::sizes;
use std::borrow::Cow;

/// What a colour is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    Paper,
    Ink,
    Soft,
    Line,
    Box,
    /// What is pointed at.
    Aim,
    Layer(usize),
}
/// A colour and how much of it covers what is behind.
pub type Paint = (Tint, f64);
const NONE: Paint = (Tint::Ink, 0.0);

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub at: Rect,
    pub round: f64,
    pub fill: Paint,
    pub line: Paint,
    pub thick: f64,
}
/// A line of writing around its middle, standing on `at[1]`.
#[derive(Clone, Debug)]
pub struct Words<'a> {
    pub at: [f64; 2],
    pub high: f64,
    pub bold: bool,
    pub paint: Paint,
    pub text: Cow<'a, str>,
}
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub thick: f64,
    pub paint: Paint,
}

/// One piece of a link: straight, or an arc of centre, radius, first angle and turn. A band is as wide as `most`, `start` and `end` allow.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub arc: Option<([f64; 2], f64, f64, f64)>,
    pub at: f64,
    pub long: f64,
    pub most: f64,
    pub start: f64,
    pub end: f64,
}
#[derive(Clone, Debug)]
pub struct Link<'a> {
    pub tie: usize,
    pub layer: usize,
    pub there: f64,
    /// It is among those that lead to the picked box.
    pub lit: bool,
    pub pieces: Vec<Piece>,
    pub number: &'a str,
    /// In lengths along the link, as `carve` has them.
    pub texts: Vec<crate::carve::Text>,
    pub gaps: Vec<[crate::carve::End; 2]>,
}

#[derive(Clone, Debug, Default)]
pub struct Sheet<'a> {
    pub blocks: Vec<Block>,
    pub strokes: Vec<Stroke>,
    pub words: Vec<Words<'a>>,
}
#[derive(Clone, Debug, Default)]
pub struct Scene<'a> {
    pub under: Sheet<'a>,
    pub links: Vec<Link<'a>>,
    pub over: Sheet<'a>,
}

/// What does not stand on the picked box is so pale.
const QUIET: f64 = 0.16;
/// Writing smaller than this is left out.
const READ: f64 = 5.0;

/// All that stands on a box, straight or through others: the boxes and the ties.
pub fn reaching(rows: &Rows, f: &Frame, id: usize) -> (Vec<bool>, Vec<bool>) {
    let order = &rows.kept[f.kept].order;
    let (mut boxes, mut ties) = (vec![false; order.widths.len()], vec![false; order.ties.len()]);
    boxes[id] = true;
    let mut more = true;
    while more {
        more = false;
        for (n, t) in order.ties.iter().enumerate() {
            if !ties[n] && boxes[t.inner] && f.drawn.layers[t.layer].there > 0.02 {
                (ties[n], boxes[t.outer], more) = (true, true, true);
            }
        }
    }
    (boxes, ties)
}

/// `aim`: the box under the pointer; `told`: the picked one. The room begins at `from` on the screen and is drawn `zoom` times as large.
pub fn scene<'a>(rows: &'a Rows, f: &Frame, aim: Option<usize>, told: Option<usize>, from: [f64; 2], zoom: f64) -> Scene<'a> {
    let kept = &rows.kept[f.kept];
    let p = &*f.picture;
    let on = |q: [f64; 2]| f.on(q).map(|v| v * zoom);
    let on = |q: [f64; 2]| {
        let [x, y] = on(q);
        [x + from[0], y + from[1]]
    };
    let z = f.k * zoom;
    let rect = |r: &Rect| {
        let [x, y] = on([r.x, r.y]);
        Rect { x, y, w: r.w * z, h: r.h * z }
    };
    let leads = told.map(|id| reaching(rows, f, id));
    let mut s = Scene::default();
    for b in p.bands.iter().rev() {
        s.under.blocks.push(Block { at: rect(b), round: 14.0 * z, fill: (Tint::Ink, 0.028), line: (Tint::Line, 1.0), thick: z });
    }

    for (id, b) in p.boxes.iter().enumerate() {
        let seen = if leads.as_ref().is_some_and(|l| !l.0[id]) { QUIET } else { 1.0 };
        let (u, at, middle) = (b.size, &b.at, b.at.x + b.at.w / 2.0);
        let (line, thick) = if aim == Some(id) { (Tint::Aim, (1.2 * u).max(2.0 / f.k)) } else { (Tint::Ink, 1.2 * u) };
        s.under.blocks.push(Block {
            at: rect(at),
            round: 3.0 * u * z,
            fill: (Tint::Box, seen),
            line: (line, seen),
            thick: thick * z,
        });
        if 12.0 * u * f.k >= READ {
            s.under.words.push(Words {
                at: on([middle, at.y + 14.5 * u]),
                high: 12.0 * u * z,
                bold: true,
                paint: (Tint::Ink, seen),
                text: Cow::Borrowed(&kept.names[id]),
            });
        }
        for (layer, &(top, high)) in b.nodes.iter().enumerate() {
            if high * f.k < 0.3 {
                continue;
            }
            let l = &f.drawn.layers[layer];
            let tied = f.plan.nodes[id][layer].iter().any(|n| !n.is_empty());
            let there = seen * if tied { l.dim.max(0.3 * l.there) } else { l.there };
            let (fill, line) = if tied { ((Tint::Layer(layer), there), NONE) } else { (NONE, (Tint::Line, there)) };
            let place = Rect { x: at.x + b.inset, y: top, w: at.w - 2.0 * b.inset, h: high };
            s.under.blocks.push(Block {
                at: rect(&place),
                round: (3.0 * u).min(high / 3.0) * z,
                fill,
                line,
                thick: if tied { 0.0 } else { z },
            });
            // a layer's writing is as large as its share of the box
            let own = u * l.size;
            if 9.5 * own * f.k >= READ {
                // the row pales as a whole, towards the box, which is as white as the word: the word stays as it is
                let paint = if tied { (Tint::Paper, seen) } else { (Tint::Soft, there * 0.55) };
                s.under.words.push(Words {
                    at: on([middle, top + high / 2.0 + 3.4 * own]),
                    high: 9.5 * own * z,
                    bold: tied,
                    paint,
                    text: Cow::Borrowed(&rows.layers[layer]),
                });
            }
        }
    }
    // a box that is not at its automatic size says so in its lower left corner
    for b in p.boxes.iter().filter(|b| b.told > 0.3) {
        let (r, u) = (&b.says, b.size);
        s.under.blocks.push(Block {
            at: rect(r),
            round: 2.5 * u * z,
            fill: (Tint::Paper, b.told),
            line: (Tint::Ink, b.told),
            thick: 0.7 * u * z,
        });
        let at = on([r.x + r.w / 2.0, r.y + r.h / 2.0 + 2.9 * u]);
        s.under.words.push(Words { at, high: 8.0 * u * z, bold: true, paint: (Tint::Ink, b.told), text: percent(b.own * 100.0) });
    }

    for &layer in f.depth.iter().rev() {
        for (n, e) in p.paths.iter().enumerate() {
            let tie = &kept.order.ties[e.tie];
            let there = f.drawn.layers[layer].dim;
            if tie.layer != layer || there <= 0.0 {
                continue;
            }
            let lit = leads.as_ref().is_some_and(|l| l.1[e.tie]);
            let band = &f.links.bands[n];
            let pieces = f.links.ways[n].iter().enumerate().map(|(i, s)| Piece {
                from: on(s.from),
                to: on(s.to),
                arc: s.arc.map(|(m, r, a, b)| (on(m), r * z, a, b)),
                at: band.at[i] * z,
                long: (band.at[i + 1] - band.at[i]) * z,
                most: band.most[i] * z,
                start: band.joint[i] * z,
                end: band.joint[i + 1] * z,
            });
            s.links.push(Link {
                tie: e.tie,
                layer,
                there: there * if leads.is_some() && !lit { QUIET } else { 1.0 },
                lit,
                pieces: pieces.collect(),
                number: &kept.numbers[e.tie],
                texts: band
                    .texts
                    .iter()
                    .map(|t| crate::carve::Text { at: t.at * z, high: t.high * z, half: t.half * z, back: t.back })
                    .collect(),
                gaps: band.gaps.iter().map(|g| g.map(|e| crate::carve::End { at: e.at * z, lean: e.lean })).collect(),
            });
        }
    }

    // each ring says its present size; the largest is stretched between two bars, the smallest pressed between them
    for (r, t) in p.labels.iter().zip(sizes::labels(&f.sizes)) {
        if r.h <= 0.0 {
            continue;
        }
        let (u, m) = (r.h / 11.0, [r.x + r.w / 2.0, r.y + r.h / 2.0]);
        s.over.blocks.push(Block {
            at: rect(r),
            round: 3.0 * u * z,
            fill: (Tint::Paper, 1.0),
            line: (Tint::Ink, 1.0),
            thick: 0.8 * u * z,
        });
        s.over.words.push(Words {
            at: on([m[0], m[1] + 3.1 * u]),
            high: 8.8 * u * z,
            bold: true,
            paint: (Tint::Ink, 1.0),
            text: percent(t.percent),
        });
        // the bar, where the arrow begins and ends, and which way its two barbs go back
        for (how, bar, from, to) in [(t.most, 23.5, 14.0, 22.0), (t.least, 14.0, 23.5, 15.5)] {
            if how <= 0.3 {
                continue;
            }
            for v in [-1.0, 1.0] {
                let back = to - 2.5 * f64::signum(to - from);
                for [a, b] in
                    [[[bar, -3.0], [bar, 3.0]], [[from, 0.0], [to, 0.0]], [[back, -2.2], [to, 0.0]], [[to, 0.0], [back, 2.2]]]
                {
                    let q = |c: [f64; 2]| on([m[0] + v * c[0] * u, m[1] + c[1] * u]);
                    s.over.strokes.push(Stroke { from: q(a), to: q(b), thick: 1.1 * u * z, paint: (Tint::Ink, how) });
                }
            }
        }
    }
    s
}

fn percent(v: f64) -> Cow<'static, str> {
    Cow::Owned(format!("{}%", v.round()))
}
