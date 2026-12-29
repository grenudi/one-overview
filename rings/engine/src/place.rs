//! The places, from an order and sizes: `placeOnce`, `ringPlace` and `ringFit` of the page.

use crate::clock::part;
use crate::join::{Bounds, Way, join_up};
use crate::lanes::{self, Held, Lane};
use crate::mix;
use crate::order::{Kind, Order, Pass, Plan, Pull, ROUND};
use crate::slant::{Strip, height, smooth};
use crate::turns::{Leg, Run, Turns, by_asking};

pub const PIXELS: f64 = 2.7;
/// Links behind may come nearer to each other, but never nearer than this part of what is asked in front.
pub const LEAST_BEHIND: f64 = 1.25 / 2.7;
const ALONG_WAY: f64 = 1.45;
const GIVE: f64 = 0.2;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub size: f64,
    /// 1 there, 0 off, between them it comes or goes.
    pub there: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    Asking,
    Direct,
    /// No turns; on a slant two neighbours keep at least this part of their distance.
    Slant(f64),
    /// Slants in the rooms where they need at most so many times the height of the turns, turns in the others.
    Mixed(f64, f64),
}

/// All that a reader or a glide can change.
#[derive(Clone, Debug)]
pub struct Look {
    pub line: f64,
    pub gap: f64,
    pub bend: f64,
    /// By band.
    pub sizes: Vec<f64>,
    /// By band, wide and high at size 1; empty for none.
    pub labels: Vec<(f64, f64)>,
    pub layers: Vec<Layer>,
    /// By box.
    pub weights: Vec<f64>,
    pub owns: Vec<f64>,
    pub most: f64,
    pub method: Method,
    /// How often a picture is laid again to be rid of links that turn twice; the page: 7.
    pub tries: usize,
    /// Boxes give way as far as their order allows so that links pass them straight, the shortest sideways step first. The page: false,
    /// there a box gives way by a fifth of its own length, and links that pass boxes standing one over the other go to and fro between them.
    pub straight: bool,
}

/// Where everything stands in its row, by the key of an item (not a number where the layer was off), and what the rooms between the rings
/// remember.
#[derive(Clone, Debug, Default)]
pub struct Places {
    pub at: Vec<f64>,
    pub rooms: Vec<Held>,
    /// The layers it was laid with.
    pub layers: Vec<bool>,
    /// While layers come or go: the places as laid with each set of layers.
    pub sets: Vec<Places>,
}
impl Places {
    /// Those laid with these layers, or with nearly these.
    fn under(&self, layers: &[bool]) -> &Places {
        let other = |p: &Places| p.layers.iter().zip(layers).filter(|(a, b)| a != b).count();
        self.sets.iter().min_by_key(|p| other(p)).unwrap_or(self)
    }
}
impl std::ops::Index<usize> for Places {
    type Output = f64;
    fn index(&self, key: usize) -> &f64 {
        &self.at[key]
    }
}

#[derive(Clone, Copy)]
pub enum Start<'a> {
    Fresh,
    /// Settling on from places laid with nearly the same distances.
    Near(&'a [f64]),
    /// The places as they had settled, with the room there is around each ring.
    Settled(&'a [f64], &'a [[[f64; 2]; 2]]),
    /// On the way from one picture to the next.
    Between(&'a Places, &'a Places, f64),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Debug)]
pub struct BoxAt {
    pub at: Rect,
    pub ring: usize,
    pub inset: f64,
    pub size: f64,
    /// Where each layer's node stands: its top and its height.
    pub nodes: Vec<(f64, f64)>,
    /// Its own part of its ring's size, how clearly it says so (0 to 1), and where.
    pub own: f64,
    pub told: f64,
    pub says: Rect,
}

#[derive(Clone, Debug)]
pub struct Path {
    pub tie: usize,
    /// How much of its layer is there, 0 to 1.
    pub there: f64,
    pub points: Vec<[f64; 2]>,
    /// `near[n]`: the distance the piece that ends at point n keeps.
    pub near: Vec<f64>,
    /// The distance the bent link has there; it is more where short level pieces beside each other become slants.
    pub wide: Vec<f64>,
    /// How much of the piece is there, 0 to 1: it can be missing in one of the pictures that are mixed.
    pub part: Vec<f64>,
}
impl Path {
    /// Without points on one place, and those between two pieces that go straight on with the same distances.
    pub fn tidy(&mut self, tiny: f64) {
        let same = |a: f64, b: f64| (a - b).abs() <= tiny;
        let (from, near, wide) =
            (std::mem::take(&mut self.points), std::mem::take(&mut self.near), std::mem::take(&mut self.wide));
        let part = std::mem::take(&mut self.part);
        let (points, count) = (&mut self.points, from.len());
        for (n, ((p, d), e)) in from.into_iter().zip(near).zip(wide).enumerate() {
            if let Some(b) = points.last_mut()
                && same(b[0], p[0])
                && same(b[1], p[1])
            {
                if n == count - 1 {
                    *b = p;
                }
                continue;
            }
            if let [.., a, b] = points[..] {
                let on = (same(a[0], b[0]) && same(b[0], p[0])) || (same(a[1], b[1]) && same(b[1], p[1]));
                if on && (self.near[self.near.len() - 1] - d).abs() < 1e-6 && (self.wide[self.wide.len() - 1] - e).abs() < 1e-6 {
                    *points.last_mut().unwrap() = p;
                    // one that went back to where it came from
                    if same(a[0], p[0]) && same(a[1], p[1]) {
                        points.pop();
                        self.near.pop();
                        self.wide.pop();
                        self.part.pop();
                    }
                    continue;
                }
            }
            points.push(p);
            self.near.push(d);
            self.wide.push(e);
            self.part.push(part[n]);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Picture {
    pub rect: Rect,
    pub line: f64,
    pub tiny: f64,
    pub boxes: Vec<BoxAt>,
    pub paths: Vec<Path>,
    pub labels: Vec<Rect>,
    pub bands: Vec<Rect>,
    pub closest: f64,
    pub again: usize,
    /// Laid with links as straight as can be; its bends are those of `bends`.
    pub straight: bool,
    pub places: Places,
    pub settled: Vec<f64>,
    pub room: Vec<[[f64; 2]; 2]>,
    pub knots: Vec<usize>,
    /// How much more distance was given after each item.
    pub extra: Vec<u32>,
    /// How often a room between two rings was laid, for the measuring.
    pub laid: usize,
    pub rooms: Vec<Room>,
}

/// The room between two rings: the links that change their place in it, and how high it is on each side.
#[derive(Clone, Debug)]
pub struct Room {
    pub runs: Vec<Run>,
    /// The tie of each run.
    pub of: Vec<usize>,
    pub high: [f64; 4],
    pub strip: Strip,
    pub slanted: bool,
}
const SLANT: usize = 24;

#[derive(Clone, Copy, Debug, Default)]
struct Sides {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
}
impl Sides {
    fn out(&self, d: [f64; 4]) -> Sides {
        Sides { x0: self.x0 - d[3], x1: self.x1 + d[1], y0: self.y0 - d[0], y1: self.y1 + d[2] }
    }
    fn rim(&self, half: usize, v: f64) -> [f64; 2] {
        [[v, self.y0], [self.x1, v], [v, self.y1], [self.x0, v]][half]
    }
    fn rect(&self, more: f64) -> Rect {
        Rect { x: self.x0 - more, y: self.y0 - more, w: self.x1 - self.x0 + 2.0 * more, h: self.y1 - self.y0 + 2.0 * more }
    }
}

/// Values as near as can be to the wanted ones, each at least so far from the one before it, all between two bounds.
fn spread(want: &[(f64, f64)], apart: &[f64], low: f64, high: f64, out: &mut [f64]) {
    let mut blocks: Vec<(f64, f64, usize)> = Vec::with_capacity(want.len());
    let mut shift = 0.0;
    for (i, &(v, w)) in want.iter().enumerate() {
        if i > 0 {
            shift += apart[i - 1];
        }
        blocks.push((w * (v - shift), w, 1));
        while let [.., a, b] = blocks[..] {
            if a.0 / a.1 < b.0 / b.1 {
                break;
            }
            blocks.pop();
            *blocks.last_mut().unwrap() = (a.0 + b.0, a.1 + b.1, a.2 + b.2);
        }
    }
    let top = low.max(high - shift);
    let (mut n, mut at) = (0, 0.0);
    for b in blocks {
        for _ in 0..b.2 {
            if n > 0 {
                at += apart[n - 1];
            }
            out[n] = (b.0 / b.1).max(low).min(top) + at;
            n += 1;
        }
    }
}

fn most_of(i: impl Iterator<Item = f64>) -> f64 {
    i.fold(0.0, f64::max)
}

struct Channel {
    turns: Turns,
    inside: Sides,
    line: f64,
    pad: f64,
    off: [f64; 4],
    /// Where every leg has a depth of its own; its `line` says which it is.
    laid: Option<lanes::Laid>,
}
impl Channel {
    fn line_at(&self, half: usize, n: usize) -> f64 {
        let d = if let Some(l) = &self.laid {
            self.off[half] - l.deep[n][half]
        } else {
            let m = self.turns.passing[half].iter().position(|&l| l == n).unwrap_or(0);
            let w = &self.turns.widths[half];
            self.pad - self.line / 2.0 + w[..m].iter().fold(0.0, |s, v| s + v) + w[m] / 2.0
        };
        [self.inside.y0 - d, self.inside.x1 + d, self.inside.y1 + d, self.inside.x0 - d][half]
    }
    fn point(&self, half: usize, n: usize, v: f64) -> [f64; 2] {
        if half % 2 == 1 { [self.line_at(half, n), v] } else { [v, self.line_at(half, n)] }
    }
    /// The least distances of the upright pieces before and after a leg, where another ends beside them.
    fn beside(&self, n: usize) -> [f64; 2] {
        self.laid.as_ref().map_or([f64::INFINITY; 2], |l| [l.comes[n], l.goes[n]])
    }
    fn slim(&self, n: usize) -> [f64; 2] {
        self.laid.as_ref().map_or([f64::INFINITY; 2], |l| l.slim[n])
    }
    /// The distances a leg keeps: of its corners, and of its bent links.
    fn keeps(&self, n: usize, d: f64) -> (f64, f64) {
        self.laid.as_ref().map_or((d, d), |l| (l.near[n].min(d), l.wide[n].min(d)))
    }
}

pub fn place_once(order: &Order, plan: &Plan, look: &Look, floor: f64, start: Start, extra: &[u32]) -> Picture {
    place(order, plan, look, floor, start, extra, None)
}

/// A picture to be mixed with others of the same links: every link keeps all its points and has a level piece in each room, if one of no length.
#[derive(Clone, Copy)]
struct Mixed<'a> {
    /// The one with all the links, but for that one itself.
    with: Option<&'a Picture>,
}

fn place(order: &Order, plan: &Plan, look: &Look, floor: f64, start: Start, extra: &[u32], mixed: Option<Mixed>) -> Picture {
    part("other");
    let (rings, n) = (order.rings.len(), plan.items.len());
    let base = look.line.max(3.0);
    let scale: Vec<f64> = order.bands_at.iter().map(|&b| look.sizes[b]).collect();
    let size_of = |l: usize| look.layers[l].size * look.layers[l].there;
    let there = |l: usize| look.layers[l].there;
    let floor_of = |l: usize| floor * LEAST_BEHIND.max(look.layers[l].size) * there(l);
    let line_of = |r: usize| (base * scale[r]).max(floor);
    let ring_of = &plan.ring_of;
    let held = |v: f64, b: usize| v.min(f64::max(1.0, look.most / scale[ring_of[b]]));
    let boxes = order.widths.len();
    let z: Vec<f64> = (0..boxes).map(|b| scale[ring_of[b]] * held(look.weights[b], b)).collect();
    let own: Vec<f64> = (0..boxes).map(|b| held(look.owns[b], b)).collect();
    let layer_of = |t: usize| order.ties[t].layer;
    let pin = |b: usize, l: usize| (base.max(10.2) * z[b] * size_of(l)).max(floor_of(l));
    let gained = |t: usize| most_of([order.ties[t].outer, order.ties[t].inner].iter().map(|&b| z[b] - scale[ring_of[b]]));
    let gain: Vec<f64> = (0..order.ties.len()).map(gained).collect();
    let wide_at = |t: usize, r: usize| {
        let l = layer_of(t);
        (base * scale[r] * size_of(l)).max(floor_of(l)).max(ALONG_WAY * base * gain[t] * size_of(l))
    };
    let columns = |b: usize, l: usize| (base * scale[ring_of[b]].min(z[b]) * size_of(l)).max(floor_of(l));
    let stub_wide = |s: usize| {
        let s = &plan.stubs[s];
        wide_at(s.tie, ring_of[s.of]).max(columns(s.of, layer_of(s.tie)))
    };
    let smallest = |v: f64, w: f64| v.min(w);
    let tiny = base
        * (0..boxes)
            .filter(|&b| look.weights[b] != 1.0)
            .map(|b| look.weights[b] * scale[ring_of[b]])
            .fold(scale.iter().copied().fold(f64::INFINITY, smallest), smallest)
        * 0.007
        * look.layers.iter().map(|l| l.size).fold(1.0, smallest);

    // the nodes in the boxes, one under the other
    let mut dy = vec![0.0; plan.stubs.len()];
    let mut high = vec![0.0; boxes];
    let mut nodes = vec![Vec::with_capacity(order.layers); boxes];
    let mut says = vec![(0.0, Rect::default()); boxes];
    for b in 0..boxes {
        let zb = z[b];
        let mut y = 20.0 * zb;
        for (l, s) in plan.nodes[b].iter().enumerate() {
            let (zl, line) = (zb * size_of(l), pin(b, l));
            let most = s[0].len().max(s[1].len()) as f64;
            let h = (15.0 * zl).max((most - 1.0) * line + (9.0 * zl).max(line - 1.5 * zl));
            for list in s {
                for (k, &p) in list.iter().enumerate() {
                    dy[p] = y + h / 2.0 + (k as f64 - (list.len() as f64 - 1.0) / 2.0) * line;
                }
            }
            nodes[b].push((y, h));
            y += h + 2.0 * zb * f64::min(1.0, size_of(l) * 2.0);
        }
        let told = f64::min(1.0, own[b].ln().abs() / 1.15f64.ln());
        says[b] = (
            told,
            Rect { x: 3.0 * zb, y, w: (6.0 + 5.4 * format!("{:.0}%", own[b] * 100.0).len() as f64) * zb, h: 10.0 * zb * told },
        );
        high[b] = y + 10.0 * zb * told + 2.0 * zb;
        for &s in &plan.ends[b] {
            if plan.stubs[s].meets == 1 {
                dy[s] -= high[b] / 2.0;
            }
        }
    }
    let width = |b: usize| order.widths[b] * z[b];
    let beside: Vec<[f64; 2]> = (0..boxes)
        .map(|b| {
            [-1, 1].map(|side| {
                let mine = || {
                    plan.ends[b].iter().copied().filter(move |&s| {
                        plan.stubs[s].side == side && (!look.straight || there(layer_of(plan.stubs[s].tie)) > 0.0)
                    })
                };
                let t = most_of(mine().map(|s| there(layer_of(plan.stubs[s].tie))));
                let up = most_of(
                    mine()
                        .filter(|&s| plan.stubs[s].meets != 1)
                        .map(|s| (look.bend * z[b] * size_of(layer_of(plan.stubs[s].tie))).max(stub_wide(s) * 0.9)),
                );
                t * if mine().any(|s| plan.stubs[s].meets != 1) {
                    2.5 * z[b] + up
                } else if mine().next().is_some() {
                    4.0 * z[b]
                } else {
                    0.0
                }
            })
        })
        .collect();
    let label = |b: usize, r: usize| (look.labels[b].0 * scale[r], look.labels[b].1 * scale[r]);

    // each row's distances
    let wide_of: Vec<f64> = plan
        .items
        .iter()
        .map(|i| match i.kind {
            Kind::Lane(t) => wide_at(t, i.ring),
            Kind::Stub(s) => stub_wide(s),
            _ => 0.0,
        })
        .collect();
    let size: Vec<f64> = plan
        .items
        .iter()
        .map(|i| match i.kind {
            Kind::Box(b) => {
                if i.half % 2 == 1 {
                    high[b]
                } else {
                    width(b)
                }
            }
            Kind::Label(b) => label(b, i.ring).0,
            _ => 0.0,
        })
        .collect();
    let thing = |i: usize| match plan.items[i].kind {
        Kind::Lane(t) => Some(t),
        Kind::Stub(s) => Some(plan.stubs[s].tie),
        _ => None,
    };
    let least = |a: usize, b: usize| {
        let (i, j) = (&plan.items[a], &plan.items[b]);
        let r = i.ring;
        let goes = [a, b].iter().filter_map(|&i| thing(i)).map(|t| there(layer_of(t))).fold(1.0, f64::min);
        size[a] / 2.0
            + size[b] / 2.0
            + goes
                * match (i.kind, j.kind) {
                    (Kind::Label(_), Kind::Label(_) | Kind::Box(_)) | (Kind::Box(_), Kind::Label(_)) => {
                        line_of(r).max(5.0 * scale[r])
                    }
                    (Kind::Label(_), _) => line_of(r).max(wide_of[b]).max(5.0 * scale[r]),
                    (_, Kind::Label(_)) => line_of(r).max(wide_of[a]).max(5.0 * scale[r]),
                    (Kind::Box(_), Kind::Box(_)) => look.gap * scale[r],
                    (Kind::Box(k), o) | (o, Kind::Box(k)) => {
                        let (link, side) = if matches!(i.kind, Kind::Box(_)) { (b, 1) } else { (a, 0) };
                        let mine = matches!(o, Kind::Stub(s) if plan.stubs[s].of == k);
                        (line_of(r) / 2.0 + wide_of[link] / 2.0).max(5.0 * z[k].max(scale[r])).max(if mine {
                            beside[k][side]
                        } else {
                            0.0
                        })
                    }
                    _ => (wide_of[a] + wide_of[b]) / 2.0,
                }
    };
    let apart: Vec<f64> = (0..n)
        .map(|i| {
            if i + 1 < plan.items[i].row.1 {
                extra.get(i).copied().unwrap_or(0) as f64 * line_of(plan.items[i].ring) + least(i, i + 1)
            } else {
                0.0
            }
        })
        .collect();
    let here = |i: usize| !look.straight || thing(i).is_none_or(|t| there(layer_of(t)) > 0.0);
    let mut wide = vec![[0.0f64; 2]; rings];
    let mut c = vec![0.0; n];
    for r in 0..rings {
        if r > 0 {
            wide[r] = wide[r - 1];
        }
        for (h, &(from, to)) in plan.rows[r].iter().enumerate().filter(|(_, r)| r.1 > r.0) {
            let long = apart[from..to - 1].iter().fold(size[from] / 2.0 + size[to - 1] / 2.0, |s, v| s + v);
            wide[r][h % 2] = wide[r][h % 2].max(long * 1.04 + 4.0 * scale[r]);
            let mut x = 0.0;
            for i in from..to {
                c[i] = x;
                x += apart[i];
            }
            let half = c[to - 1] / 2.0;
            c[from..to].iter_mut().for_each(|v| *v -= half);
        }
    }
    let stands = |c: &[f64], p: &Pass| match (p.item, p.stub) {
        (Some(i), _) => c[i],
        (None, Some(s)) => (if p.ring > 0 { c[plan.box_item[plan.stubs[s].of]] } else { 0.0 }) + dy[s],
        _ => 0.0,
    };

    part("sizes and distances");
    match start {
        Start::Fresh | Start::Near(_) => {
            let mut times = 20;
            if let Start::Near(from) = start {
                c.copy_from_slice(from);
                times = 4;
            }
            let mut want = vec![(0.0, 0.0); n];
            let mut p: Vec<f64> = vec![];
            let mut settle = |c: &mut [f64], r: usize, h: usize| {
                let (from, to) = plan.rows[r][h];
                if from == to {
                    return;
                }
                for i in from..to {
                    want[i] = match plan.items[i].kind {
                        Kind::Label(_) => (0.0, 1e-3),
                        Kind::Box(_) if r == 0 => (0.0, 1e6),
                        kind => {
                            p.clear();
                            p.extend(plan.pulls[i].iter().map(|&(pull, end)| {
                                let v = match pull {
                                    Pull::To(q) => stands(c, &q),
                                    Pull::Corner(sign, r, axis) => sign * wide[r][axis] / 2.0,
                                };
                                match end {
                                    Some(s) => v - plan.stubs[s].item.map_or(dy[s], |k| c[k] - c[i]),
                                    None => v,
                                }
                            }));
                            p.sort_unstable_by(f64::total_cmp);
                            let l = p.len();
                            (
                                if l > 0 { (p[(l - 1) >> 1] + p[l >> 1]) / 2.0 } else { c[i] },
                                if matches!(kind, Kind::Box(_)) { 1.0 + l as f64 } else { 1.0 },
                            )
                        }
                    };
                }
                let w = wide[r][h % 2] / 2.0;
                spread(&want[from..to], &apart[from..to], -w + size[from] / 2.0, w - size[to - 1] / 2.0, &mut c[from..to]);
            };
            for _ in 0..times {
                for r in (0..rings).chain((0..rings).rev()) {
                    for h in 0..4 {
                        settle(&mut c, r, h);
                    }
                }
            }
        }
        Start::Settled(s, _) => c.copy_from_slice(s),
        Start::Between(from, to, part) => {
            // what comes or goes with its layer stands beside its neighbour
            let filled = |places: &Places, on: &[usize]| -> Vec<f64> {
                let v: Vec<f64> = on.iter().map(|&i| places.at[plan.items[i].key]).collect();
                (0..v.len())
                    .map(|n| {
                        (0..v.len())
                            .flat_map(|d| [n.checked_sub(d), Some(n + d)])
                            .flatten()
                            .filter_map(|k| v.get(k))
                            .copied()
                            .find(|x| !x.is_nan())
                            .unwrap_or(0.0)
                    })
                    .collect()
            };
            for &(a, b) in plan.rows.iter().flatten().filter(|r| r.1 > r.0) {
                let on: Vec<usize> = (a..b).filter(|&i| here(i)).collect();
                let mixes = |on: &[usize]| -> Vec<f64> {
                    filled(from, on).iter().zip(&filled(to, on)).map(|(f, g)| f + (g - f) * part).collect()
                };
                if on.is_empty() {
                    let all: Vec<usize> = (a..b).collect();
                    c[a..b].copy_from_slice(&mixes(&all));
                    continue;
                }
                let d: Vec<f64> = on.windows(2).map(|w| if w[1] == w[0] + 1 { apart[w[0]] } else { least(w[0], w[1]) }).collect();
                let mut l = mixes(&on);
                let mut h = l.clone();
                let middle = on.iter().position(|&i| plan.items[i].ring == 0 && matches!(plan.items[i].kind, Kind::Box(_)));
                let m = middle.unwrap_or(0);
                // on the page the middle box never moves; where links go straight it gives way to them
                if middle.is_some() && !look.straight {
                    (l[m], h[m]) = (0.0, 0.0);
                }
                for j in m + 1..l.len() {
                    l[j] = l[j].max(l[j - 1] + d[j - 1]);
                }
                for j in (0..if middle.is_some() { m } else { l.len() - 1 }).rev() {
                    h[j] = h[j].min(h[j + 1] - d[j]);
                }
                for (j, &i) in on.iter().enumerate() {
                    c[i] = match middle {
                        Some(m) if j >= m => l[j],
                        Some(_) => h[j],
                        None => (l[j] + h[j]) / 2.0,
                    };
                }
                // what is not there takes no room: it lies between the edges of its neighbours
                let edge = |i: usize| {
                    (size[i] + wide_of[i]) / 2.0
                        + match plan.items[i].kind {
                            Kind::Box(b) => z[b],
                            _ => 0.0,
                        }
                };
                for i in (a..b).filter(|&i| !here(i)) {
                    let next = on.partition_point(|&k| k < i);
                    c[i] = match (next.checked_sub(1).map(|p| on[p]), on.get(next)) {
                        (Some(p), Some(&q)) => c[p] + (c[q] - c[p]) * edge(p) / (edge(p) + edge(q)),
                        (Some(p), None) => c[p] + edge(p),
                        (None, Some(&q)) => c[q] - edge(q),
                        (None, None) => unreachable!("some of the row is there"),
                    };
                }
            }
        }
    }
    part("settling, or mixing");
    let settled = c.clone();
    if !matches!(start, Start::Between(..)) {
        let room = match start {
            Start::Settled(_, r) => Some(r),
            _ => None,
        };
        let long: Vec<f64> = (0..n).map(|i| if matches!(plan.items[i].kind, Kind::Box(_)) { size[i] } else { 0.0 }).collect();
        let page = [
            Way { boxes: false, first: false, give: Some(GIVE), shortest: false },
            Way { boxes: true, first: true, give: None, shortest: false },
        ];
        let straight = [Way { boxes: false, first: false, give: None, shortest: true }];
        for way in if look.straight { &straight[..] } else { &page } {
            join_up(
                plan,
                &apart,
                &mut c,
                &dy,
                &long,
                |i| matches!(plan.items[i].kind, Kind::Box(_)) && (plan.items[i].ring == 0 || way.boxes),
                |r, h| {
                    let (w, free) = (wide[r][h % 2] / 2.0, room.map_or([0.0; 2], |m| m[r][h % 2]));
                    Bounds { lo: (-w).min(free[0]), hi: w.max(free[1]) }
                },
                way,
            );
        }
    }

    part("joining");
    // from the middle outwards: the lines between two rings around all that lies inside, then the next ring around them
    let reach = |k: usize, axis: usize| {
        plan.rows[k].iter().enumerate().filter(|(h, _)| h % 2 == axis).fold([0.0f64, 0.0f64], |[l, h], (_, &(a, b))| {
            let (first, last) = ((a..b).find(|&i| here(i)), (a..b).rev().find(|&i| here(i)));
            [first.map_or(l, |i| l.min(c[i] - size[i] / 2.0)), last.map_or(h, |i| h.max(c[i] + size[i] / 2.0))]
        })
    };
    let mid = (0..boxes).find(|&b| ring_of[b] == 0).expect("something stands in the middle");
    let [ml, mh] = reach(0, 0);
    let mut centre = vec![[0.0; 2]; boxes];
    centre[mid][0] = c[plan.box_item[mid]];
    let mut outer = vec![Sides {
        x0: ml.min(-width(mid) / 2.0 - beside[mid][0]),
        x1: mh.max(width(mid) / 2.0 + beside[mid][1]),
        y0: -high[mid] / 2.0,
        y1: high[mid] / 2.0,
    }];
    let mut inner = vec![Sides::default()];
    let channel_of = |t: usize, low: usize| wide_at(t, low).min(wide_at(t, low + 1));
    let mut channels: Vec<Channel> = Vec::with_capacity(rings);
    let mut rooms = Vec::with_capacity(rings);
    let mut slants: Vec<Vec<Vec<[f64; 2]>>> = plan.ways.iter().map(|w| vec![vec![]; w.len()]).collect();
    let mut legs: Vec<Vec<Vec<Leg>>> = plan.ways.iter().map(|w| vec![vec![]; w.len()]).collect();
    let (mut again, mut laid, mut knots, mut labels) = (0, 0, vec![], vec![Rect::default(); look.labels.len()]);
    let mut held = Vec::with_capacity(rings);
    let between = match start {
        Start::Between(from, to, part) => Some((from, to, part)),
        _ => None,
    };
    for low in 0..rings - 1 {
        let up = low + 1;
        let line = line_of(low).min(line_of(up));
        let zr = (scale[low] * scale[up]).sqrt();
        let broadest = most_of([low, up].iter().flat_map(|&r| wide_of[plan.rows[r][0].0..plan.rows[r][3].1].iter().copied()));
        let pad = ((6.0 + look.gap * 0.35) * zr).max(line_of(low)).max(line_of(up)).max((line + broadest) / 2.0);
        let mut taken: [Vec<f64>; 4] = Default::default();
        let mut moving: Vec<(usize, usize, Run)> = vec![];
        let sideways = |t: usize, run: &Run| {
            run.corners > 0
                || (run.a - run.b).abs() > tiny
                || between.is_some_and(|(a, b, _)| look.straight && (a.rooms[low].knows(t) || b.rooms[low].knows(t)))
        };
        for (w, &t) in plan.ties.iter().enumerate() {
            let e = &order.ties[t];
            if ring_of[e.inner] > low || ring_of[e.outer] <= low {
                continue;
            }
            let k = ring_of[e.outer] - low - 1;
            let (p, q) = (&plan.ways[w][k], &plan.ways[w][k + 1]);
            let d = q.half as i32 - (p.half as i32 + ROUND * e.turns[low - ring_of[e.inner]]);
            let run = Run {
                a: stands(&c, p),
                ha: p.half,
                b: stands(&c, q),
                hb: q.half,
                corners: d.unsigned_abs() as usize,
                way: d.signum(),
                w: channel_of(t, low),
                of: moving.len(),
                part: 0.0,
            };
            taken[run.ha].push(run.a);
            taken[run.hb].push(run.b);
            if mixed.is_some() || sideways(t, &run) {
                moving.push((w, k, run));
            }
        }
        let (x, y, o) = (reach(up, 0), reach(up, 1), outer[low]);
        let mut rim = [[o.x0.min(x[0]), o.x1.max(x[1])], [o.y0.min(y[0]), o.y1.max(y[1])]];
        let stays = |m: &(usize, usize, Run)| look.straight || there(layer_of(plan.ties[m.0])) == 1.0;
        let turn = |which: bool| {
            let (at, runs): (Vec<usize>, Vec<Run>) = moving
                .iter()
                .enumerate()
                .filter(|(_, m)| stays(m) == which)
                .enumerate()
                .map(|(of, (i, m))| (i, Run { of, ..m.2 }))
                .unzip();
            if look.straight {
                return (
                    at,
                    Turns { legs: runs.iter().map(|&run| vec![Leg { run, line: 0 }]).collect(), laid: 1, ..Turns::default() },
                );
            }
            (
                at,
                match look.method {
                    Method::Asking | Method::Mixed(..) => by_asking(&runs, &taken, line, rim),
                    Method::Direct => crate::direct::directly(&runs, &taken, line, rim),
                    Method::Slant(_) => Turns { legs: vec![vec![]; runs.len()], ..Turns::default() },
                },
            )
        };
        part("rooms");
        let (at, mut got) = turn(true);
        part("turns");
        let mut own_legs: Vec<(usize, Vec<Leg>)> = at.iter().copied().zip(std::mem::take(&mut got.legs)).collect();
        if at.len() < moving.len() {
            const OWN: usize = 1000;
            let (at, g) = turn(false);
            laid += g.laid;
            own_legs.extend(
                at.into_iter().zip(g.legs.into_iter().map(|l| l.into_iter().map(|l| Leg { line: l.line + OWN, ..l }).collect())),
            );
            for h in 0..4 {
                got.passing[h].extend(g.passing[h].iter().map(|n| n + OWN));
                got.widths[h].extend(&g.widths[h]);
            }
            got.knots.clear();
        }
        let here = most_of(moving.iter().map(|m| there(layer_of(plan.ties[m.0]))));
        let mut strip = Strip { inside: [rim[0][0], rim[0][1], rim[1][0], rim[1][1]], arc: pad * 3.0, high: [0.0; 4] };
        let mut slanted = false;
        if let Method::Slant(keep) | Method::Mixed(keep, _) = look.method {
            let runs: Vec<Run> = moving.iter().map(|m| m.2).collect();
            strip.high = [0, 1, 2, 3].map(|h| {
                let on: Vec<Run> = runs
                    .iter()
                    .filter(|r| {
                        r.ha == h
                            || r.hb == h
                            || r.corners > 1 && (r.ha as i32 + r.way).rem_euclid(4) as usize == h
                            || r.corners > 2
                    })
                    .copied()
                    .collect();
                height(&on, &strip, keep)
            });
            let turned: f64 = (0..4)
                .filter(|&h| !got.passing[h].is_empty())
                .map(|h| (pad - line) * here + got.widths[h].iter().sum::<f64>())
                .sum();
            slanted = match look.method {
                Method::Mixed(_, times) => strip.high.iter().sum::<f64>() <= times * turned,
                _ => true,
            };
            if slanted {
                got = Turns { legs: vec![], laid: got.laid, ..Turns::default() };
                own_legs.clear();
            }
        }
        again += got.twice;
        laid += got.laid;
        for &(i, j) in &got.knots {
            let pass = |m: usize, d: usize| &plan.ways[moving[m].0][moving[m].1 + d];
            for (a, b) in [(pass(i, 1), pass(j, 1)), (pass(j, 0), pass(i, 0))] {
                let Some(m) = a.item else { continue };
                let row = plan.items[m].row;
                let on = match b.item {
                    Some(k) if plan.items[k].row == row => k > m,
                    _ => stands(&c, b) > stands(&c, a),
                };
                if on && m + 1 < row.1 {
                    knots.push(m);
                    break;
                }
                if !on && m > row.0 {
                    knots.push(m - 1);
                    break;
                }
            }
        }
        for h in 0..4 {
            for &v in &got.columns[h] {
                rim[h % 2] = [rim[h % 2][0].min(v), rim[h % 2][1].max(v)];
            }
        }
        let of_row = |h: usize| {
            plan.items[plan.rows[up][h].0..plan.rows[up][h].1].iter().enumerate().map(move |(k, i)| (plan.rows[up][h].0 + k, i))
        };
        let thick = [0, 1, 2, 3].map(|h| {
            most_of(of_row(h).filter_map(|(_, i)| match i.kind {
                Kind::Box(b) => Some(if h % 2 == 1 { width(b) + 2.0 * beside[b][0].max(beside[b][1]) } else { high[b] }),
                Kind::Label(b) => Some(if h % 2 == 1 { label(b, up).0 } else { label(b, up).1 } + 4.0 * scale[up]),
                _ => None,
            }))
        });
        let none = thick.map(|t| if t > 0.0 { pad } else { 4.0 * zr });
        let soft = look.straight.then(|| {
            let mut lanes = vec![];
            for (i, legs) in &mut own_legs {
                let tie = plan.ties[moving[*i].0];
                for leg in legs {
                    let known = between.map_or([true; 2], |(from, to, _)| [from, to].map(|p| p.layers[layer_of(tie)]));
                    let still = mixed.is_some() && !sideways(tie, &leg.run);
                    let with = mixed.and_then(|m| m.with).filter(|_| still).map(|p| &p.rooms[low]);
                    let back = with.and_then(|r| r.of.iter().position(|&t| t == tie).map(|n| r.runs[n].b < r.runs[n].a));
                    lanes.push(Lane { leg: *leg, tie, there: there(layer_of(tie)) > 0.0 && !still, known, back });
                    leg.line = lanes.len() - 1;
                }
            }
            lanes::lay(
                &lanes,
                none,
                pad - line / 2.0,
                between.map(|(from, to, part)| lanes::Between { from: &from.rooms[low], to: &to.rooms[low], part }),
            )
        });
        let off = [0, 1, 2, 3].map(|h| {
            if slanted {
                return strip.high[h] + if thick[h] > 0.0 || strip.high[h] > 0.0 { pad } else { 4.0 * zr };
            }
            if let Some(l) = &soft {
                return l.high[h];
            }
            let none = none[h];
            if got.passing[h].is_empty() {
                none
            } else {
                none + (2.0 * pad - line - none) * here + got.widths[h].iter().fold(0.0, |s, v| s + v)
            }
        });
        held.push(soft.as_ref().map_or_else(Held::default, |l| l.held.clone()));
        for (i, l) in own_legs {
            legs[moving[i].0][moving[i].1] = l;
        }
        let inside = Sides { x0: rim[0][0], x1: rim[0][1], y0: rim[1][0], y1: rim[1][1] };
        let e = inside.out(off);
        let o = e.out(thick);
        for h in 0..4 {
            for (n, i) in of_row(h) {
                match i.kind {
                    Kind::Box(b) => {
                        centre[b] = [
                            [c[n], e.y0 - thick[0] / 2.0],
                            [e.x1 + thick[1] / 2.0, c[n]],
                            [c[n], e.y1 + thick[2] / 2.0],
                            [e.x0 - thick[3] / 2.0, c[n]],
                        ][h];
                    }
                    Kind::Label(b) => {
                        let (w, hi) = label(b, up);
                        labels[b] = Rect { x: o.x1 - w - 4.0 * scale[up], y: o.y1 - hi - 2.0 * scale[up], w, h: hi };
                    }
                    _ => {}
                }
            }
        }
        // half of the ground on either side of the slants, so that none begins at a box
        let half = pad / 2.0;
        strip.inside = [rim[0][0] - half, rim[0][1] + half, rim[1][0] - half, rim[1][1] + half];
        rooms.push(Room {
            runs: moving.iter().map(|m| m.2).collect(),
            of: moving.iter().map(|m| plan.ties[m.0]).collect(),
            high: off,
            strip,
            slanted,
        });
        if slanted {
            for &(w, k, r) in &moving {
                let [a, b] = strip.ends(&r);
                // Round a corner the points must lie close, else their straight joins cut each other.
                let n = SLANT * if r.corners > 0 { 10 } else { 1 };
                slants[w][k] =
                    (0..=n).map(|m| m as f64 / n as f64).map(|t| strip.point(a + (b - a) * smooth(t), 1.0 - t)).collect();
            }
        }
        channels.push(Channel { turns: got, inside, line, pad, off, laid: soft });
        inner.push(e);
        outer.push(o);
    }

    let inset = |b: usize| 7.0 * z[b];
    let mut closest = f64::INFINITY;
    let paths: Vec<Path> = plan
        .ties
        .iter()
        .zip(&plan.ways)
        .zip(legs.iter().zip(&slants))
        .map(|((&t, way), (legs, slants))| {
            let (first, last) = (way[0], way[way.len() - 1]);
            let (so, si) = (first.stub.unwrap(), last.stub.unwrap());
            let l = layer_of(t);
            let mut go: Vec<([f64; 2], f64, f64)> = Vec::with_capacity(way.len() * 6);
            let both = |p: [f64; 2], d: f64| (p, d, d);
            let of = |s: usize| plan.stubs[s].of;
            let high_at =
                |s: usize| if plan.stubs[s].meets == 1 { centre[of(s)][1] } else { centre[of(s)][1] - high[of(s)] / 2.0 } + dy[s];
            let edge = |s: usize| centre[of(s)][0] + plan.stubs[s].side as f64 * (width(of(s)) / 2.0 - inset(of(s)));
            let at = |p: &Pass, s: usize| p.item.map_or(high_at(s), |i| c[i]);
            let upright = |p: &Pass| p.item.map_or_else(|| pin(of(p.stub.unwrap()), l), |i| wide_of[i]);
            go.push(both([edge(so), high_at(so)], pin(of(so), l)));
            if let Some(i) = first.item {
                go.push(both([c[i], high_at(so)], pin(of(so), l)));
            }
            go.push(both(inner[first.ring].rim(first.half, at(&first, so)), upright(&first)));
            for k in 0..way.len() - 1 {
                let next = &way[k + 1];
                let low = next.ring;
                let d = channel_of(t, low);
                let ch = &channels[low];
                go.extend(slants[k].iter().map(|&p| both(p, d)));
                for (n, leg) in legs[k].iter().enumerate() {
                    let p = &leg.run;
                    let (near, wide) = ch.keeps(leg.line, d);
                    let before = if n > 0 { d } else { d.min(upright(&way[k])) };
                    go.push((
                        ch.point(p.ha, leg.line, p.a),
                        before.min(ch.beside(leg.line)[0]),
                        before.min(ch.slim(leg.line)[0]),
                    ));
                    let mut h = p.ha;
                    for _ in 0..p.corners {
                        let g = (h as i32 + p.way + 4) as usize % 4;
                        let (x, y) = if h % 2 == 1 { (h, g) } else { (g, h) };
                        go.push(([ch.line_at(x, leg.line), ch.line_at(y, leg.line)], near, wide));
                        h = g;
                    }
                    go.push((ch.point(p.hb, leg.line, p.b), near, wide));
                }
                let end = k + 2 == way.len();
                let v = if end { at(next, si) } else { c[next.item.unwrap()] };
                let d = d.min(upright(next)).min(if legs[k].is_empty() { upright(&way[k]) } else { d });
                let rim = outer[low].rim(next.half, v);
                go.push((
                    rim,
                    legs[k].last().map_or(d, |l| d.min(ch.beside(l.line)[1])),
                    legs[k].last().map_or(d, |l| d.min(ch.slim(l.line)[1])),
                ));
                if !end {
                    go.push(both(inner[low].rim(next.half, v), wide_at(t, low)));
                }
            }
            if let Some(i) = last.item {
                go.push(both([c[i], high_at(si)], upright(&last)));
            }
            go.push(both([edge(si), high_at(si)], pin(of(si), l)));
            let part = go.iter().map(|g| if g.1 > 0.0 { there(l) } else { 0.0 }).collect();
            let mut path = Path {
                tie: t,
                there: there(l),
                points: go.iter().map(|g| g.0).collect(),
                near: go.iter().map(|g| g.1).collect(),
                wide: go.iter().map(|g| g.2).collect(),
                part,
            };
            if mixed.is_none() {
                path.tidy(tiny);
                closest = closest.min(
                    path.wide.iter().copied().fold(f64::INFINITY, f64::min) / (LEAST_BEHIND.max(look.layers[l].size) * there(l)),
                );
            }
            path
        })
        .collect();
    let bands: Vec<Rect> =
        (0..rings).filter(|&k| order.bands_at.get(k + 1) != Some(&order.bands_at[k])).map(|k| outer[k].rect(5.0)).collect();
    let layers = look.layers.iter().map(|l| l.there > 0.0).collect();
    let mut places = Places { at: vec![f64::NAN; plan.keys], rooms: held, layers, sets: vec![] };
    for (i, v) in plan.items.iter().zip(&c) {
        places.at[i.key] = *v;
    }
    let room = (0..rings)
        .map(|k| {
            if k > 0 {
                let o = outer[k - 1];
                [[o.x0, o.x1], [o.y0, o.y1]]
            } else if rings > 1 {
                [reach(1, 0), reach(1, 1)]
            } else {
                [[0.0; 2]; 2]
            }
        })
        .collect();
    let boxes = (0..boxes)
        .map(|b| {
            let at = Rect { x: centre[b][0] - width(b) / 2.0, y: centre[b][1] - high[b] / 2.0, w: width(b), h: high[b] };
            BoxAt {
                at,
                ring: ring_of[b],
                inset: inset(b),
                size: z[b],
                nodes: nodes[b].iter().map(|&(y, h)| (at.y + y, h)).collect(),
                own: own[b],
                told: says[b].0,
                says: Rect { x: at.x + says[b].1.x, y: at.y + says[b].1.y, ..says[b].1 },
            }
        })
        .collect();
    part("paths");
    Picture {
        rect: outer[rings - 1].rect(9.0),
        line: base,
        tiny,
        boxes,
        paths,
        labels,
        bands,
        closest,
        again,
        places,
        settled,
        room,
        knots,
        extra: extra.to_vec(),
        laid,
        rooms,
        straight: look.straight,
    }
}

pub fn ring_place(order: &Order, plan: &Plan, look: &Look, floor: f64, start: Start, known: Option<&[u32]>) -> Picture {
    let n = plan.items.len();
    let mut extra = known.map_or_else(|| vec![0; n], <[u32]>::to_vec);
    let mut best: Option<Picture> = None;
    let mut laid = 0;
    for _ in 0..look.tries.max(1) {
        let p = place_once(order, plan, look, floor, start, &extra);
        laid += p.laid;
        let (done, mut knots) = (p.again == 0 || p.knots.is_empty(), p.knots.clone());
        if best.as_ref().is_none_or(|b| p.again < b.again) {
            best = Some(p);
        }
        if done {
            break;
        }
        knots.sort_unstable();
        knots.dedup();
        knots.iter().for_each(|&k| extra[k] += 1);
    }
    let mut best = best.unwrap();
    if best.again > 0 && look.tries > 1 && known.is_some_and(|k| k.iter().any(|&v| v > 0)) {
        best = ring_place(order, plan, look, floor, start, None);
    }
    best.laid += laid;
    best
}

pub struct Fit {
    pub picture: Picture,
    pub k: f64,
    pub floor: f64,
}

/// A frame between two end pictures, laid once, or once for each set of layers while some come or go. The least distance goes evenly from
/// the one end's to the other's: reckoned anew from the scale of the frame before, as the page does, it can grow from frame to frame until
/// the picture is a dot.
pub fn ring_between(
    order: &Order,
    plan: &Plan,
    look: &Look,
    from: (&Places, f64),
    to: (&Places, f64),
    part: f64,
    scale_of: impl Fn(&Picture) -> f64,
) -> Fit {
    let floor = from.1 + (to.1 - from.1) * part;
    let sets = mix::sets(&look.layers);
    let several = look.straight && sets.len() > 1;
    let lay = |look: &Look, set: &[bool], mixed: Option<Mixed>| {
        place(order, plan, look, floor, Start::Between(from.0.under(set), to.0.under(set), part), &[], mixed)
    };
    let mut picture = if several {
        let with = |set: &[bool]| Look {
            layers: look.layers.iter().zip(set).map(|(l, &on)| Layer { there: on as u8 as f64, ..*l }).collect(),
            ..look.clone()
        };
        // the one with the most layers first: it knows of each link which way it goes
        let mut parts: Vec<(Picture, f64)> = vec![];
        for (set, much) in sets.into_iter().rev() {
            let p = lay(&with(&set), &set, Some(Mixed { with: parts.first().map(|p| &p.0) }));
            parts.push((p, much));
        }
        parts.reverse();
        mix::mix(parts)
    } else {
        lay(look, &look.layers.iter().map(|l| l.there > 0.0).collect::<Vec<_>>(), None)
    };
    if look.straight {
        mix::thin(&mut picture);
    }
    let k = scale_of(&picture);
    Fit { picture, k, floor }
}

/// As large as fits, and no two lines nearer than some pixels on the screen. `scale_of` says how large a picture is drawn.
#[expect(clippy::too_many_arguments, reason = "each is a thing of its own, and every caller names them all")]
pub fn ring_fit(
    order: &Order,
    plan: &Plan,
    look: &Look,
    start: Start,
    known: Option<&[u32]>,
    scale_of: impl Fn(&Picture) -> f64,
    floor: f64,
    rounds: usize,
) -> Fit {
    let mut floor = floor;
    let mut got: Option<(Picture, f64)> = None;
    let mut grew = 0.0;
    for n in 0..rounds {
        let start = match (&got, start) {
            (Some((g, _)), Start::Fresh) if look.straight => Start::Near(&g.settled),
            _ => start,
        };
        let p = ring_place(
            order,
            plan,
            look,
            floor,
            start,
            if known.is_some() { got.as_ref().map(|g| &g.0.extra[..]).or(known) } else { None },
        );
        let k = scale_of(&p);
        let enough = p.closest * k >= PIXELS * 0.985;
        got = Some((p, k));
        if enough {
            break;
        }
        if n + 1 < rounds || rounds < 6 {
            let (next, before) = (PIXELS / k, grew);
            grew = next - floor;
            floor = next;
            // each round adds about the same share of what the one before added, so where they end can be reckoned
            let share = grew / before;
            if look.straight && before > 0.0 && (0.0..0.5).contains(&share) {
                floor += grew * share / (1.0 - share);
            }
        }
    }
    let (mut p, mut k) = got.expect("at least one round");
    if !matches!(start, Start::Between(..)) {
        // where boxes give way freely the page's first two bring next to nothing; one pass alone leaves some pictures 3 to 5 % smaller
        for &more in if look.straight { &[0.05, 0.2][..] } else { &[0.0, 0.0, 0.1] } {
            let g = more * p.rect.w;
            let room: Vec<_> = p.room.iter().map(|&[x, y]| [[x[0] - g, x[1] + g], y]).collect();
            let q = ring_place(order, plan, look, floor, Start::Settled(&p.settled, &room), Some(&p.extra));
            let l = scale_of(&q);
            // a picture clearly larger is worth a link that turns twice
            let larger = look.straight && l > k * 1.02;
            if l < k * 0.999
                || q.again > p.again && !larger
                || more == 0.0 && (q.rect.w > p.rect.w * 1.002 || q.rect.h > p.rect.h * 1.002)
            {
                continue;
            }
            (p, k) = (q, l);
        }
    }
    Fit { picture: p, k, floor }
}
