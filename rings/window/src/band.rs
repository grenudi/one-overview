//! A link's band cut along its way into the pieces the shader draws: straight or one arc, with at most one digit each.

use bytemuck::{Pod, Zeroable};
use rings::scene::{Link, Piece as Way};
use std::sync::LazyLock;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Piece {
    start: [f32; 4],
    end: [f32; 4],
    round: [f32; 4],
    width: [f32; 4],
    cut_a: [f32; 4],
    cut_b: [f32; 4],
    digit: [f32; 4],
}

/// The digits 0 to 9 and "-", ten high, the middle at 0,0.
pub static DIGITS: LazyLock<Vec<Vec<Vec<[f32; 2]>>>> = LazyLock::new(|| {
    include_str!("glyphs.txt")
        .lines()
        .take(11)
        .map(|l| {
            let mut n = l.split(' ').map(|v| v.parse::<f32>().expect("a number"));
            let mut next = || n.next().expect("one more number");
            (0..next() as usize).map(|_| (0..next() as usize).map(|_| [next(), next()]).collect()).collect()
        })
        .collect()
});
const BETWEEN: f64 = 1.15;
fn wide(digit: u8) -> f64 {
    if digit == b'-' { 3.2 } else { 6.2 }
}

const BLANK: usize = 15;
const FAR: f64 = 1e6;
/// How fast a band opens or closes along its way.
const RATE: f64 = rings::carve::RATE;

/// A part of a link's length with one digit in it, or none.
struct Cell {
    from: f64,
    end: f64,
    glyph: usize,
    digit: [f64; 4],
    /// How pale: at the start of the cell, and by how much more each pixel.
    pale: [f64; 2],
}
impl Cell {
    fn blank(from: f64, end: f64, pale: [f64; 2]) -> Cell {
        Cell { from, end, glyph: BLANK, digit: [0.0; 4], pale }
    }
}

/// Place and direction so far along a piece; it goes on past both ends.
fn point(s: &Way, v: f64) -> ([f64; 2], [f64; 2]) {
    match s.arc {
        None => {
            let d = [(s.to[0] - s.from[0]) / s.long, (s.to[1] - s.from[1]) / s.long];
            ([s.from[0] + d[0] * v, s.from[1] + d[1] * v], d)
        }
        Some((m, r, a, f)) => {
            let w = f.signum();
            let (sin, cos) = (a + w * v / r).sin_cos();
            ([m[0] + r * cos, m[1] + r * sin], [-w * sin, w * cos])
        }
    }
}
fn width(s: &Way, v: f64) -> f64 {
    s.most.min(s.start + RATE * v).min(s.end + RATE * (s.long - v)).max(0.0)
}

#[derive(Default)]
pub struct Pieces {
    pub out: Vec<Piece>,
    cells: Vec<Cell>,
    ways: Vec<Way>,
}

impl Pieces {
    pub fn link(&mut self, link: &Link) {
        self.ways.clear();
        self.ways.extend(link.pieces.iter().filter(|p| p.long > 1e-9));
        let Some(last) = self.ways.last() else { return };
        let long = last.at + last.long;
        self.cells(link);
        // what is seen: from gap to gap, each end cut along the edge of the link that passes over
        let (mut from, mut cell, mut seg) = ((0.0, 0.0), 0, 0);
        for [a, b] in &link.gaps {
            if a.at > from.0 {
                self.run(link, from, (a.at, a.lean), &mut cell, &mut seg);
            }
            if b.at > from.0 {
                from = (b.at, b.lean);
            }
        }
        if from.0 < long {
            self.run(link, from, (long, 0.0), &mut cell, &mut seg);
        }
    }

    /// The texts, digit by digit, and what lies between them, halved where both sides are equally pale.
    fn cells(&mut self, link: &Link) {
        self.cells.clear();
        let mut from = -FAR;
        let mut last: Option<(f64, f64)> = None; // where the text before ends to be full, and its fall
        let mut seg = 0;
        for t in &link.texts {
            let (u, fall) = (t.high / 10.0, t.high * 0.6);
            let begin = t.at - t.half - t.high * 0.45;
            if let Some((end, was)) = last {
                let mid = (end * fall + begin * was) / (was + fall);
                self.cells.push(Cell::blank(from, mid, [(from - end) / was, 1.0 / was]));
                from = mid;
            }
            let mut at = t.at - t.half - BETWEEN * u / 2.0;
            self.cells.push(Cell::blank(from, at, [(begin - from) / fall, -1.0 / fall]));
            let digits = link.number.as_bytes();
            for i in 0..digits.len() {
                let g = digits[if t.back { digits.len() - 1 - i } else { i }];
                let cell = (wide(g) + BETWEEN) * u;
                let middle = at + cell / 2.0;
                while seg + 1 < self.ways.len() && self.ways[seg + 1].at <= middle {
                    seg += 1;
                }
                let (p, d) = point(&self.ways[seg], middle - self.ways[seg].at);
                let v = if t.back { -u } else { u };
                let glyph = if g == b'-' { 10 } else { usize::from(g - b'0') };
                self.cells.push(Cell {
                    from: at,
                    end: at + cell,
                    glyph,
                    digit: [p[0], p[1], d[0] * v, d[1] * v],
                    pale: [0.0; 2],
                });
                at += cell;
            }
            from = at;
            last = Some((t.at + t.half + t.high * 0.45, fall));
        }
        self.cells.push(Cell::blank(from, f64::INFINITY, last.map_or([4.0, 0.0], |(end, was)| [(from - end) / was, 1.0 / was])));
    }

    fn run(&mut self, link: &Link, a: (f64, f64), b: (f64, f64), cell: &mut usize, seg: &mut usize) {
        let ways = &self.ways;
        // the line of a cut: through the way's middle at `at`, leaning; its normal looks into the band
        let cut = |(at, lean): (f64, f64), i: &mut usize, side: f64| {
            while *i + 1 < ways.len() && ways[*i + 1].at <= at {
                *i += 1;
            }
            while *i > 0 && ways[*i].at > at {
                *i -= 1;
            }
            let s = &ways[*i];
            let (p, d) = point(s, at - s.at);
            let l = (1.0 + lean * lean).sqrt() * side;
            // along the cut: the band's left side less the lean's part of the direction
            let n = [(d[0] + d[1] * lean) / l, (d[1] - d[0] * lean) / l];
            ([n[0], n[1], -(n[0] * p[0] + n[1] * p[1])], 0.5 * width(s, at - s.at) * lean.abs() + 1.5)
        };
        let (cut_a, reach_a) = cut(a, seg, 1.0);
        let mut other = *seg;
        let (cut_b, reach_b) = cut(b, &mut other, -1.0);
        let (mut at, end) = (a.0 - reach_a, b.0 + reach_b);
        while *seg > 0 && ways[*seg].at > at {
            *seg -= 1;
        }
        while *cell > 0 && self.cells[*cell].from > at {
            *cell -= 1;
        }
        let few = |v: [f64; 4]| v.map(|v| v as f32);
        let mut begin: Option<([f64; 2], [f64; 2])> = None; // where the last piece ended; the same numbers again, so that no pixel falls between two pieces or to both
        while at < end {
            while *seg + 1 < ways.len() && ways[*seg + 1].at <= at {
                *seg += 1;
                if begin.take().is_some() {
                    let (p, d) = point(&ways[*seg], at - ways[*seg].at);
                    if let Some(last) = self.out.last_mut() {
                        last.end = few([p[0], p[1], d[0], d[1]]);
                    }
                    begin = Some((p, d));
                }
            }
            while self.cells[*cell].end <= at {
                *cell += 1;
            }
            let (s, c) = (&ways[*seg], &self.cells[*cell]);
            let mut to = end.min(c.end);
            if *seg + 1 < ways.len() {
                to = to.min(ways[*seg + 1].at);
            }
            // where the width has its corners
            let top = s.most.min((s.start + s.end + RATE * s.long) / 2.0);
            for b in [(top - s.start) / RATE, s.long - (top - s.end) / RATE] {
                if s.at + b > at + 0.01 {
                    to = to.min(s.at + b);
                }
            }
            let (v, w) = (at - s.at, to - s.at);
            let (p, d) = begin.unwrap_or_else(|| point(s, v));
            let (q, e) = if s.arc.is_none() { ([p[0] + d[0] * (w - v), p[1] + d[1] * (w - v)], d) } else { point(s, w) };
            begin = Some((q, e));
            let one = |c: [f64; 3], near: bool, last: f64| {
                if near { few([c[0], c[1], c[2], last]) } else { few([0.0, 0.0, FAR, last]) }
            };
            let round = s.arc.map_or([0.0; 3], |(m, r, _, f)| [m[0], m[1], r * f.signum()]);
            self.out.push(Piece {
                start: few([p[0], p[1], d[0], d[1]]),
                end: few([q[0], q[1], e[0], e[1]]),
                round: few([round[0], round[1], round[2], to - at]),
                width: few([width(s, v), width(s, w), pale(c, at), pale(c, to)]),
                cut_a: one(cut_a, at < a.0 + reach_a, link.there),
                cut_b: one(cut_b, to > b.0 - reach_b, (link.layer * 16 + c.glyph) as f64),
                digit: few(c.digit),
            });
            at = to;
        }
    }
}

fn pale(c: &Cell, at: f64) -> f64 {
    c.pale[0] + c.pale[1] * (at - c.from)
}
