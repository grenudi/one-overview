//! The bends of `calm` once more, made so that they never jump while the corners move evenly. Whatever limits a bend there from one moment
//! to the next - a link that begins to cut, a step sideways that begins or ends - comes in here by degrees. And a step sideways of a hair
//! does not hold back the bends beside it: they reach over it, and the step slides out of their way.

use crate::calm::{Pen, Seg, room, sign};
use crate::place::{Picture, Rect};
use std::f64::consts::FRAC_PI_2;

/// A step sideways of so many lanes stands where it stands; a smaller one gives way.
const STANDS: f64 = 0.8;

#[derive(Clone, Copy, PartialEq)]
enum Pair {
    Alone,
    /// The piece after the corner is the short one of an S; the piece before it.
    First,
    Second,
}

struct Corner {
    way: usize,
    p: [f64; 2],
    u: [f64; 2],
    v: [f64; 2],
    s: [f64; 2],
    turn: f64,
    near: f64,
    pair: Pair,
    /// How long the short piece of its S is; how much of an S it is, 0 to 1; and how much of that piece is its own.
    d: f64,
    ess: f64,
    own: f64,
    t: f64,
    a: f64,
    b: f64,
    before: Option<usize>,
    after: Option<usize>,
    done: bool,
    outside: Vec<(usize, f64, f64)>,
}
impl Corner {
    fn alone(&self) -> bool {
        self.pair == Pair::Alone
    }
    /// The reach may be no more than this, as far as the limit counts, 0 to 1.
    fn limit(&mut self, most: f64, counts: f64) {
        if most < self.t && counts > 0.0 {
            self.t -= (self.t - most) * counts.min(1.0);
        }
    }
    fn end(&self, l: f64) -> f64 {
        l.min(self.own)
    }
    /// The short piece of its S is a level one.
    fn level(&self) -> bool {
        (if self.pair == Pair::First { self.v } else { self.u })[0] != 0.0
    }
    /// How firmly its S stands, 0 to 1.
    fn firm(&self) -> f64 {
        if self.alone() { 1.0 } else { (self.d / (STANDS * self.near)).min(1.0) }
    }
}

fn degree(v: f64, from: f64, to: f64) -> f64 {
    ((v - from) / (to - from)).clamp(0.0, 1.0)
}

type Leg = Vec<([f64; 2], f64)>;

pub fn bends(p: &Picture, most: f64) -> Vec<Vec<Seg>> {
    let (mut c, ways) = reaches(p, most);
    ways.into_iter()
        .zip(&p.paths)
        .map(|((range, legs), e)| draw(&mut c[range], &legs, e.points[0], e.points[e.points.len() - 1]))
        .collect()
}

type Way = (std::ops::Range<usize>, Vec<Leg>);

fn reaches(p: &Picture, most: f64) -> (Vec<Corner>, Vec<Way>) {
    // what is only partly there holds the others' bends back only so much
    let there: Vec<f64> = p.paths.iter().map(|e| e.there).collect();
    let mut c: Vec<Corner> = vec![];
    let mut ways: Vec<(std::ops::Range<usize>, Vec<Leg>)> = vec![];
    for (way, e) in p.paths.iter().enumerate() {
        let (pts, first) = (&e.points, c.len());
        let mut legs = vec![vec![]];
        for i in 1..pts.len() {
            legs.last_mut().unwrap().push((pts[i], e.wide[i]));
            let Some(n) = pts.get(i + 1) else { break };
            let (a, b) = (pts[i - 1], pts[i]);
            let (u, v) = ([a[0] - b[0], a[1] - b[1]], [n[0] - b[0], n[1] - b[1]]);
            let flat = |q: [f64; 2]| q[0].abs() > q[1].abs();
            if flat(u) == flat(v) {
                continue;
            }
            let unit = |q: [f64; 2]| if flat(q) { [sign(q[0]), 0.0] } else { [0.0, sign(q[1])] };
            let (u, v, near) = (unit(u), unit(v), e.wide[i].min(e.wide[i + 1]));
            c.push(Corner {
                way,
                p: b,
                u,
                v,
                s: [u[0] + v[0], u[1] + v[1]],
                turn: u[1] * v[0] - u[0] * v[1],
                near,
                pair: Pair::Alone,
                d: 0.0,
                ess: 0.0,
                own: f64::INFINITY,
                t: most * near,
                a: 0.0,
                b: 0.0,
                before: None,
                after: None,
                done: false,
                outside: vec![],
            });
            legs.push(vec![]);
        }
        let l = c.len();
        let far = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).abs() + (b[1] - a[1]).abs();
        // where a leg goes is told by its ends: in a glide a hair of it can go back
        for k in first..l {
            let (p, from, to) =
                (c[k].p, if k > first { c[k - 1].p } else { pts[0] }, if k + 1 < l { c[k + 1].p } else { pts[pts.len() - 1] });
            let n = &mut c[k];
            for i in 0..2 {
                if n.u[i] != 0.0 && from[i] != p[i] {
                    n.u[i] = sign(from[i] - p[i]);
                }
                if n.v[i] != 0.0 && to[i] != p[i] {
                    n.v[i] = sign(to[i] - p[i]);
                }
            }
            n.s = [n.u[0] + n.v[0], n.u[1] + n.v[1]];
            n.turn = n.u[1] * n.v[0] - n.u[0] * n.v[1];
        }
        for k in first..l {
            c[k].a = far(if k > first { c[k - 1].p } else { pts[0] }, c[k].p);
            c[k].b = far(c[k].p, if k + 1 < l { c[k + 1].p } else { pts[pts.len() - 1] });
            c[k].before = (k > first).then(|| k - 1);
            c[k].after = (k + 1 < l).then_some(k + 1);
        }
        let mut close: Vec<usize> = (first..l.saturating_sub(1).max(first)).filter(|&k| c[k].turn != c[k + 1].turn).collect();
        close.sort_by(|&i, &j| c[i].b.total_cmp(&c[j].b));
        for k in close {
            if c[k].alone() && c[k + 1].alone() && c[k].b <= c[k].t + c[k + 1].t {
                let (d, both) = (c[k].b, c[k].t + c[k + 1].t);
                // where the next corner stands nearer than this one, and is about to touch, the S will be with that one: there this is hardly one
                let rival = |a: usize, b: usize| {
                    if c[a].alone() && c[b].alone() && c[a].turn != c[b].turn && c[a].b < d {
                        degree((c[a].t + c[b].t) / c[a].b.max(1e-12), 0.8, 1.0)
                    } else {
                        0.0
                    }
                };
                let free =
                    1.0 - (if k > first { rival(k - 1, k) } else { 0.0 }).max(if k + 2 < l { rival(k + 1, k + 2) } else { 0.0 });
                // two bends that only just touch are hardly an S yet
                let ess = degree(both / d.max(1e-12), 1.0, 1.25) * free;
                let reach = [k, k + 1].map(|n| (n, d * c[n].t / both + (c[n].t - d * c[n].t / both) * free));
                let own = [c[k].t, c[k + 1].t].map(|t| d * (t / both + (0.5 - t / both) * ess));
                (c[k].pair, c[k + 1].pair) = (Pair::First, Pair::Second);
                for ((n, t), own) in reach.into_iter().zip(own) {
                    // a hair of a step is a short one
                    (c[n].d, c[n].ess, c[n].own, c[n].t) = (d, ess, own, t.min(4.0 * d));
                }
            }
        }
        // of corners in turn the nearest two are an S; where the gap beside it is nearly the same it is about to be another two. Whichever it is,
        // there all of them go no further than half of their gaps, and so do those that fall out or come in
        let mut ties: Vec<(usize, f64, f64)> = vec![];
        for k in first..l.saturating_sub(1).max(first) {
            if c[k].turn == c[k + 1].turn || c[k].pair == Pair::First {
                continue;
            }
            let gap = c[k].b;
            let nearer = [(c[k].pair == Pair::Second).then(|| c[k].d), (c[k + 1].pair == Pair::First).then(|| c[k + 1].d)]
                .into_iter()
                .flatten()
                .filter(|&d| d <= gap)
                .fold(f64::INFINITY, f64::min);
            if nearer.is_infinite() {
                continue;
            }
            let tie =
                degree(most * (c[k].near + c[k + 1].near) / gap.max(1e-12), 1.0, 1.5) * degree(gap / nearer.max(1e-12), 1.5, 1.0);
            if tie <= 0.0 {
                continue;
            }
            for (n, pair, other) in [(k, Pair::Second, k.wrapping_sub(1)), (k + 1, Pair::First, k + 2)] {
                ties.push((n, gap / 2.0, tie));
                if c[n].pair == pair {
                    ties.push((other, (c[n].d - gap / 2.0).max(c[n].d / 2.0), tie));
                }
            }
        }
        for (n, far, tie) in ties {
            c[n].limit(far, tie);
            if !c[n].alone() {
                c[n].ess = c[n].ess.min(1.0 - tie);
            }
        }
        // as far as the legs go, over small steps
        let reach: Vec<f64> = (first..l).map(|k| c[k].t.min(open(&c, k, false, false)).min(open(&c, k, true, false))).collect();
        (first..l).for_each(|k| c[k].t = reach[k - first]);
        ways.push((first..l, legs));
    }
    // things that stand still
    let things: Vec<Rect> = p.boxes.iter().map(|b| b.at).chain(p.labels.iter().copied()).collect();
    for n in &mut c {
        for r in &things {
            let x0 = if n.s[0] > 0.0 { r.x - n.p[0] } else { n.p[0] - r.x - r.w };
            let y0 = if n.s[1] > 0.0 { r.y - n.p[1] } else { n.p[1] - r.y - r.h };
            if x0 + r.w <= 0.0 || y0 + r.h <= 0.0 || x0 >= n.t || y0 >= n.t {
                continue;
            }
            let counts = if n.alone() {
                1.0
            } else {
                1.0 - degree(if n.level() { x0 } else { y0 }, n.d + n.near * 0.7, n.d + n.near * 1.2)
            };
            let (dx, dy) = (x0.max(0.0), y0.max(0.0));
            n.limit(room(dx, dy, (n.near * 0.7).min(dx).min(dy)), counts * degree((x0 + r.w).min(y0 + r.h), 0.0, n.near));
        }
    }
    // an S that another line cuts must stay steep enough there
    // whole legs: where only the distance changes nothing ends; and over a small step they go on, the more the smaller it is
    let mut pieces: Vec<(usize, bool, [f64; 4], f64)> = vec![];
    for (w, e) in p.paths.iter().enumerate() {
        let (mut last, first) = (None, pieces.len());
        let mut lanes: Vec<f64> = vec![];
        for (s, wide) in e.points.windows(2).zip(&e.wide[1..]) {
            let flat = (s[0][0] - s[1][0]).abs() > (s[0][1] - s[1][1]).abs();
            let r = [s[0][0].min(s[1][0]), s[0][0].max(s[1][0]), s[0][1].min(s[1][1]), s[0][1].max(s[1][1])];
            if last == Some(flat) {
                let q = &mut pieces.last_mut().unwrap().2;
                *q = [q[0].min(r[0]), q[1].max(r[1]), q[2].min(r[2]), q[3].max(r[3])];
                *lanes.last_mut().unwrap() = lanes[lanes.len() - 1].min(*wide);
            } else {
                pieces.push((w, flat, r, 1.0));
                lanes.push(*wide);
            }
            last = Some(flat);
        }
        for i in 2..lanes.len() {
            let (a, b, step) = (pieces[first + i - 2].2, pieces[first + i].2, pieces[first + i - 1].2);
            let flat = pieces[first + i].1;
            let high = if flat { step[3] - step[2] } else { step[1] - step[0] };
            let goes = 1.0 - high / lanes[i].min(lanes[i - 2]).max(1e-12);
            if goes > 0.0 {
                let all = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])];
                pieces.push((w, flat, all, goes));
            }
        }
    }
    for k in 0..c.len() {
        if c[k].pair != Pair::First {
            continue;
        }
        let (n, o) = (&c[k], &c[k + 1]);
        let most = 1.35 * n.d;
        if n.t <= most && o.t <= most {
            continue;
        }
        let level = n.level();
        let (x0, x1, y0, y1) = (n.p[0].min(o.p[0]), n.p[0].max(o.p[0]), n.p[1].min(o.p[1]), n.p[1].max(o.p[1]));
        let (way, near) = (n.way, n.near);
        // how deep the others go through the short piece
        let deep = |s: &[f64; 4]| {
            if level {
                (s[0] - x0).min(x1 - s[0]).min(y0 - s[2]).min(s[3] - y0)
            } else {
                (s[2] - y0).min(y1 - s[2]).min(x0 - s[0]).min(s[1] - x0)
            }
        };
        let counts = pieces
            .iter()
            .filter(|&&(w, flat, ..)| w != way && flat != level)
            .map(|(w, _, s, goes)| degree(deep(s), 0.0, near * 0.5) * there[*w] * goes)
            .fold(0.0, f64::max);
        c[k].limit(most, counts);
        c[k + 1].limit(most, counts);
    }
    // which corner stands inside which other's bend
    let wide = c.iter().map(|n| n.t).fold(0.0, f64::max);
    let mut by_x: Vec<usize> = (0..c.len()).collect();
    by_x.sort_by(|&a, &b| c[a].p[0].total_cmp(&c[b].p[0]));
    // every pair is asked with the reaches as they are now, so that no order decides
    let was: Vec<f64> = c.iter().map(|n| n.t).collect();
    let mut limits: Vec<(usize, f64, f64)> = vec![];
    // how much each corner counts for others: as much as its layer is there, and a hair of a step hardly
    let weight: Vec<f64> = c.iter().map(|n| there[n.way] * n.firm()).collect();
    // its legs, over small steps
    let legs_of: Vec<[f64; 2]> = (0..c.len())
        .map(|k| {
            let own =
                |on: bool| if c[k].pair == if on { Pair::First } else { Pair::Second } { c[k].d } else { open(&c, k, on, false) };
            if c[k].u[0] != 0.0 { [own(false), own(true)] } else { [own(true), own(false)] }
        })
        .collect();
    for (i, &ia) in by_x.iter().enumerate() {
        for &ib in &by_x[i + 1..] {
            if c[ib].p[0] - c[ia].p[0] >= was[ia] + wide {
                break;
            }
            if c[ia].way == c[ib].way || (c[ia].p[1] - c[ib].p[1]).abs() >= was[ia] + was[ib] {
                continue;
            }
            let (a, b) = (&c[ia], &c[ib]);
            let d = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
            let (x, y) = (d[0].abs(), d[1].abs());
            let near = (a.near + b.near) / 2.0;
            // two that are nearer to each other than their lanes change places or go straight just now
            let apart = degree(x.min(y), near * 0.4, near * 0.9);
            let ([flat_a, steep_a], [flat_b, steep_b]) = (legs_of[ia], legs_of[ib]);
            if a.s[0] == -b.s[0] && a.s[1] == -b.s[1] {
                let both = was[ia] + was[ib];
                if d[0] * a.s[0] > 0.0 && d[1] * a.s[1] > 0.0 && both > x.max(y) {
                    let over = degree(flat_a.min(flat_b) - x, 0.0, near).min(degree(steep_a.min(steep_b) - y, 0.0, near));
                    // where the one ends before the other begins neither holds the other
                    let most = |t: f64| x.min(y).max(x.max(y) * t / both * degree(both, x.max(y) * 1.5, x.max(y)));
                    limits.push((ia, a.end(most(was[ia])), apart * over * weight[ib]));
                    limits.push((ib, b.end(most(was[ib])), apart * over * weight[ia]));
                }
                continue;
            }
            if a.s == b.s && d[0] * a.s[0] * d[1] * a.s[1] < 0.0 {
                let ((n, flat), (o, steep)) =
                    if d[0] * a.s[0] > 0.0 { ((ia, flat_a), (ib, steep_b)) } else { ((ib, flat_b), (ia, steep_a)) };
                // the nearer both are to being an S, and the further into each other's bends they are
                let one = a.ess.max(b.ess)
                    * degree(flat - x, 0.0, near).min(degree(steep - y, 0.0, near))
                    * degree(was[ia].max(was[ib]) - x.max(y), 0.0, near);
                limits.push((n, c[n].end(x), apart * one * weight[o]));
                limits.push((o, c[o].end(y), apart * one * weight[n]));
                let most = (1.3 - 0.3 * a.ess.min(b.ess)) * (x + y);
                if was[ia].min(was[ib]) > most {
                    let counts = apart * (1.0 - one) * degree(was[ia].min(was[ib]) - most, 0.0, near);
                    limits.push((ia, most, counts * weight[ib]));
                    limits.push((ib, most, counts * weight[ia]));
                }
                continue;
            }
            for (n, q) in [(ia, ib), (ib, ia)] {
                let (cn, cq) = (&c[n], &c[q]);
                let (dx, dy) = ((cq.p[0] - cn.p[0]) * cn.s[0], (cq.p[1] - cn.p[1]) * cn.s[1]);
                if dx <= 0.0 || dy <= 0.0 || dx >= was[n] || dy >= was[n] {
                    continue;
                }
                let least = cn.near.min(cq.near);
                let counts = if cn.alone() {
                    1.0
                } else {
                    1.0 - degree(if cn.level() { dx } else { dy }, cn.d + least, cn.d + least * 1.5)
                };
                let r = room(dx, dy, near.min(dx).min(dy));
                let counts = counts * apart * weight[q];
                if cq.s == cn.s { c[q].outside.push((n, r, counts)) } else { limits.push((n, r, counts)) }
            }
        }
    }
    // the limit that takes most, each from where the reach was
    for (n, most, counts) in limits {
        c[n].t = c[n].t.min(was[n] - (was[n] - most).max(0.0) * counts.min(1.0));
    }
    // from the tightest to the widest, each once
    let settle = |c: &[Corner], n: usize| {
        let k = &c[n];
        k.t.min(if k.pair == Pair::Second { f64::INFINITY } else { open(c, n, false, true) })
            .min(if k.pair == Pair::First { f64::INFINITY } else { open(c, n, true, true) })
            .max(0.0)
    };
    let mut t: Vec<f64> = (0..c.len()).map(|n| settle(&c, n)).collect();
    let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<(u64, usize)>> =
        t.iter().enumerate().map(|(k, v)| std::cmp::Reverse((v.to_bits(), k))).collect(); // reaches are never negative, so their bits keep their order
    while let Some(std::cmp::Reverse((bits, n))) = heap.pop() {
        if c[n].done || t[n].to_bits() != bits {
            continue;
        }
        (c[n].t, c[n].done) = (t[n], true);
        // all that see this one along their way, over small steps
        for on in [false, true] {
            let mut at = n;
            while let Some(o) = if on { c[at].after } else { c[at].before } {
                if !c[o].done {
                    t[o] = settle(&c, o);
                    heap.push(std::cmp::Reverse((t[o].to_bits(), o)));
                }
                if c[o].firm() >= 1.0 {
                    break;
                }
                at = o;
            }
        }
        let r = c[n].t.min(c[n].own);
        for (o, room, counts) in std::mem::take(&mut c[n].outside) {
            if c[o].done {
                continue;
            }
            let l = r + room;
            // two that are both an S lie in each other as wholes
            let l = l + (c[n].t - l).max(0.0) * c[n].ess.min(c[o].ess);
            if l < c[o].t {
                c[o].limit(l, counts);
                t[o] = settle(&c, o);
                heap.push(std::cmp::Reverse((t[o].to_bits(), o)));
            }
        }
    }
    (c, ways)
}

/// How far corner n may reach along its way, on or back: to the next corner - half of the way there, or what that one leaves (`share`) - and
/// over a small step sideways beyond it, the smaller the step the more.
fn open(c: &[Corner], n: usize, on: bool, share: bool) -> f64 {
    // the short piece of its own S is no bound
    if c[n].pair == if on { Pair::First } else { Pair::Second } {
        return f64::INFINITY;
    }
    let (mut at, mut long, mut left, mut sum) = (n, 0.0, 1.0, 0.0);
    loop {
        long += if on { c[at].b } else { c[at].a };
        let Some(o) = (if on { c[at].after } else { c[at].before }) else { return sum + left * long };
        let here = if !share {
            long
        } else if c[o].done {
            long - c[o].t
        } else {
            long / 2.0
        };
        // a small step is its own business: only one that stands firm holds others back
        let firm =
            if c[o].pair == (if on { Pair::First } else { Pair::Second }) && c[n].firm() >= 1.0 { c[o].firm() } else { 1.0 };
        sum += left * firm * here;
        left *= 1.0 - firm;
        if left <= 0.0 {
            return sum;
        }
        at = if on { o + 1 } else { o - 1 };
    }
}

/// Small steps between two bends slide to where there is room, and shrink where there is none.
/// An S that is hardly one yet is carried in both forms: as a step that slides with the others, and as two bends that stand.
fn slide(c: &mut [Corner], end: [f64; 2]) {
    let least = c.iter().filter(|n| n.pair == Pair::First).map(|n| n.ess).fold(1.0, f64::min);
    if least >= 1.0 {
        return slid(c, end, 0.0);
    }
    let was: Vec<_> = c.iter().map(|n| (n.p, n.t)).collect();
    slid(c, end, 1.0);
    let stood: Vec<_> = c.iter().map(|n| (n.p, n.t)).collect();
    c.iter_mut().zip(was).for_each(|(n, w)| (n.p, n.t) = w);
    slid(c, end, 0.0);
    for (n, (p, t)) in c.iter_mut().zip(stood) {
        n.p = [0, 1].map(|i| p[i] + (n.p[i] - p[i]) * least);
        n.t = t + (n.t - t) * least;
    }
}
fn slid(c: &mut [Corner], end: [f64; 2], least: f64) {
    let step = |n: &Corner| n.pair == Pair::First && n.ess >= least;
    let mut k = 0;
    while k < c.len() {
        if !step(&c[k]) || c[k].firm() >= 1.0 && (k + 2 >= c.len() || !step(&c[k + 2]) || c[k + 2].firm() >= 1.0) {
            k += 1;
            continue;
        }
        // from here to the last S of this leg, all the same way
        let axis = (c[k].u[1] != 0.0) as usize;
        let dir = -c[k].u[axis];
        let mut last = k;
        while last + 2 < c.len() && step(&c[last + 2]) {
            last += 2;
        }
        let from = c[k].p[axis] * dir - c[k].a + if k > 0 { c[k - 1].t } else { 0.0 };
        let to = c.get(last + 2).map_or(end[axis] * dir, |n| n.p[axis] * dir - n.t);
        let steps: Vec<usize> = (k..=last).step_by(2).collect();
        let need: f64 = steps.iter().map(|&i| c[i].t + c[i + 1].t).sum();
        let fit = if need > 0.0 { ((to - from).max(0.0) / need).min(1.0) } else { 1.0 };
        steps.iter().for_each(|&i| (c[i].t, c[i + 1].t) = (c[i].t * fit, c[i + 1].t * fit));
        // where each would be if those before it took no room: these places must grow, and the larger step moves the least for it
        let mut taken = vec![0.0];
        steps.windows(2).for_each(|w| taken.push(taken[taken.len() - 1] + c[w[0] + 1].t + c[w[1]].t));
        let mut pools: Vec<(f64, f64, usize)> = vec![];
        for (&i, over) in steps.iter().zip(&taken) {
            pools.push((c[i].p[axis] * dir - over, c[i].d * c[i].d + 1e-12, 1));
            while let [.., a, b] = pools[..]
                && a.0 > b.0
            {
                pools.truncate(pools.len() - 2);
                pools.push(((a.0 * a.1 + b.0 * b.1) / (a.1 + b.1), a.1 + b.1, a.2 + b.2));
            }
        }
        let low = from + c[k].t;
        let high = (to - c[last + 1].t - taken[taken.len() - 1]).max(low);
        let at = pools.iter().flat_map(|p| std::iter::repeat_n(p.0.clamp(low, high), p.2));
        for ((v, over), &i) in at.zip(&taken).zip(&steps) {
            c[i].p[axis] = (v + over) * dir;
            c[i + 1].p[axis] = (v + over) * dir;
        }
        k = last + 2;
    }
}

fn draw(c: &mut [Corner], legs: &[Leg], start: [f64; 2], end: [f64; 2]) -> Vec<Seg> {
    slide(c, end);
    let mut pen = Pen { at: start, segs: Vec::with_capacity(c.len() * 2 + 4) };
    let on = |n: &Corner, d: [f64; 2]| [n.p[0] + d[0] * n.t, n.p[1] + d[1] * n.t];
    for (k, n) in c.iter().enumerate() {
        if n.pair == Pair::Second {
            continue;
        }
        let h = [-n.u[0], -n.u[1]];
        pen.along(&legs[k], on(n, n.u));
        if n.alone() {
            pen.arc(h, n.turn * FRAC_PI_2, n.t, n.near);
            pen.at = on(n, n.v);
            continue;
        }
        let o = &c[k + 1];
        if n.d >= n.t + o.t {
            pen.arc(h, n.turn * FRAC_PI_2, n.t, n.near);
            pen.at = on(n, n.v);
            pen.along(&legs[k + 1], on(o, o.u));
            pen.arc(n.v, -n.turn * FRAC_PI_2, o.t, o.near);
        } else {
            let f = 2.0 * (n.d / (n.t + o.t)).atan();
            let g = h[1].atan2(h[0]) + n.turn * f;
            pen.arc(h, n.turn * f, n.t / f.sin(), n.near);
            pen.arc([g.cos(), g.sin()], -n.turn * f, o.t / f.sin(), o.near);
        }
        pen.at = on(o, o.v);
    }
    pen.along(&legs[legs.len() - 1], end);
    pen.segs
}
