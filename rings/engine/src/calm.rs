//! From right-angled ways to gently bent ones, by arithmetic alone: every corner gets one number, its reach.

use crate::place::{Picture, Rect};

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub from: [f64; 2],
    pub to: [f64; 2],
    /// Centre, radius, first angle and turn of an arc.
    pub arc: Option<([f64; 2], f64, f64, f64)>,
    pub near: f64,
}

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
    d: f64,
    t: f64,
    a: f64,
    b: f64,
    before: Option<usize>,
    after: Option<usize>,
    done: bool,
    outside: Vec<(usize, f64)>,
}
impl Corner {
    fn flat_leg(&self) -> f64 {
        if self.u[0] != 0.0 { self.a } else { self.b }
    }
    fn steep_leg(&self) -> f64 {
        if self.u[0] != 0.0 { self.b } else { self.a }
    }
    fn end(&mut self, l: f64) {
        self.t = self.t.min(l).min(if self.pair == Pair::Alone { f64::INFINITY } else { self.d / 2.0 });
    }
    /// The short piece of its S is a level one.
    fn level(&self) -> bool {
        (if self.pair == Pair::First { self.v } else { self.u })[0] != 0.0
    }
}

pub(crate) fn room(dx: f64, dy: f64, m: f64) -> f64 {
    let s = dx + dy - m;
    dx.max(dy).max(s + (s * s - (dx * dx + dy * dy - m * m)).max(0.0).sqrt())
}
pub(crate) fn sign(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v.signum() }
}

pub fn calm(p: &Picture, most: f64) -> Vec<Vec<Seg>> {
    if p.straight {
        return crate::bends::bends(p, most);
    }
    let mut c: Vec<Corner> = vec![];
    // by way its corners, and its legs: the points between two corners, each with how wide it is there
    type Legs = Vec<Vec<([f64; 2], f64)>>;
    let mut ways: Vec<(std::ops::Range<usize>, Legs)> = vec![];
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
        for k in first..l {
            c[k].a = far(if k > first { c[k - 1].p } else { pts[0] }, c[k].p);
            c[k].b = far(c[k].p, if k + 1 < l { c[k + 1].p } else { pts[pts.len() - 1] });
            c[k].before = (k > first).then(|| k - 1);
            c[k].after = (k + 1 < l).then_some(k + 1);
        }
        let mut close: Vec<usize> = (first..l.saturating_sub(1).max(first)).filter(|&k| c[k].turn != c[k + 1].turn).collect();
        close.sort_by(|&i, &j| c[i].b.total_cmp(&c[j].b));
        for k in close {
            if c[k].pair != Pair::Alone || c[k + 1].pair != Pair::Alone || c[k].b > c[k].t + c[k + 1].t {
                continue;
            }
            let d = c[k].b;
            (c[k].pair, c[k + 1].pair, c[k].d, c[k + 1].d) = (Pair::First, Pair::Second, d, d);
        }
        for n in &mut c[first..] {
            if n.pair != Pair::Second {
                n.t = n.t.min(n.a);
            }
            if n.pair != Pair::First {
                n.t = n.t.min(n.b);
            }
        }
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
            if n.pair != Pair::Alone && (if n.level() { x0 } else { y0 }) >= n.d + n.near * 0.7 {
                continue;
            }
            let (dx, dy) = (x0.max(0.0), y0.max(0.0));
            n.t = n.t.min(room(dx, dy, (n.near * 0.7).min(dx).min(dy)));
        }
    }
    // an S that another line cuts must stay steep enough there
    let pieces: Vec<(usize, [f64; 4])> = p
        .paths
        .iter()
        .enumerate()
        .flat_map(|(w, e)| {
            e.points
                .windows(2)
                .map(move |s| (w, [s[0][0].min(s[1][0]), s[0][0].max(s[1][0]), s[0][1].min(s[1][1]), s[0][1].max(s[1][1])]))
        })
        .collect();
    for k in 0..c.len() {
        if c[k].pair != Pair::First {
            continue;
        }
        let (n, o) = (&c[k], &c[k + 1]);
        let most = 1.35 * n.d;
        if n.t <= most && o.t <= most {
            continue;
        }
        let (x0, x1, y0, y1) = (n.p[0].min(o.p[0]), n.p[0].max(o.p[0]), n.p[1].min(o.p[1]), n.p[1].max(o.p[1]));
        let way = n.way;
        if pieces.iter().any(|&(w, s)| w != way && s[0] <= x1 && s[1] >= x0 && s[2] <= y1 && s[3] >= y0) {
            c[k].t = c[k].t.min(most);
            c[k + 1].t = c[k + 1].t.min(most);
        }
    }
    // which corner stands inside which other's bend
    let wide = c.iter().map(|n| n.t).fold(0.0, f64::max);
    let mut by_x: Vec<usize> = (0..c.len()).collect();
    by_x.sort_by(|&a, &b| c[a].p[0].total_cmp(&c[b].p[0]));
    for (i, &ia) in by_x.iter().enumerate() {
        for &ib in &by_x[i + 1..] {
            if c[ib].p[0] - c[ia].p[0] >= wide {
                break;
            }
            if c[ia].way == c[ib].way || (c[ia].p[1] - c[ib].p[1]).abs() >= wide {
                continue;
            }
            let (a, b) = (&c[ia], &c[ib]);
            let d = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
            let (x, y) = (d[0].abs(), d[1].abs());
            if a.s[0] == -b.s[0] && a.s[1] == -b.s[1] {
                if d[0] * a.s[0] > 0.0
                    && d[1] * a.s[1] > 0.0
                    && a.t + b.t > x.min(y)
                    && a.flat_leg().min(b.flat_leg()) > x
                    && a.steep_leg().min(b.steep_leg()) > y
                {
                    c[ia].end(x.min(y));
                    c[ib].end(x.min(y));
                }
                continue;
            }
            let crossed = a.s == b.s && d[0] * a.s[0] * d[1] * a.s[1] < 0.0;
            let some = a.pair != Pair::Alone || b.pair != Pair::Alone;
            if some && crossed {
                let (n, o) = if d[0] * a.s[0] > 0.0 { (ia, ib) } else { (ib, ia) };
                if c[n].flat_leg() > x && c[o].steep_leg() > y {
                    c[n].end(x);
                    c[o].end(y);
                    continue;
                }
            }
            if crossed {
                let most = if a.pair != Pair::Alone && b.pair != Pair::Alone { 1.0 } else { 1.3 } * (x + y);
                if a.t.min(b.t) > most {
                    c[ia].t = most;
                    c[ib].t = most;
                }
                continue;
            }
            for (n, q) in [(ia, ib), (ib, ia)] {
                let (cn, cq) = (&c[n], &c[q]);
                let (dx, dy) = ((cq.p[0] - cn.p[0]) * cn.s[0], (cq.p[1] - cn.p[1]) * cn.s[1]);
                if dx <= 0.0
                    || dy <= 0.0
                    || dx >= cn.t
                    || dy >= cn.t
                    || cn.pair != Pair::Alone && (if cn.level() { dx } else { dy }) >= cn.d + cn.near.min(cq.near)
                {
                    continue;
                }
                let r = room(dx, dy, ((cn.near + cq.near) / 2.0).min(dx).min(dy));
                if cq.s == cn.s { c[q].outside.push((n, r)) } else { c[n].t = cn.t.min(r) }
            }
        }
    }
    // from the tightest to the widest, each once
    let settle = |c: &[Corner], n: usize| {
        let half = |l: f64, o: Option<usize>| o.map_or(l, |o| if c[o].done { l - c[o].t } else { l / 2.0 });
        let k = &c[n];
        k.t.min(if k.pair == Pair::Second { f64::INFINITY } else { half(k.a, k.before) })
            .min(if k.pair == Pair::First { f64::INFINITY } else { half(k.b, k.after) })
            .max(0.0)
    };
    // equal reaches are settled from the left, as the page does
    let mut t: Vec<f64> = by_x.iter().map(|&n| settle(&c, n)).collect();
    let mut place = vec![0; c.len()];
    by_x.iter().enumerate().for_each(|(k, &n)| place[n] = k);
    let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<(u64, usize)>> =
        t.iter().enumerate().map(|(k, v)| std::cmp::Reverse((v.to_bits(), k))).collect(); // reaches are never negative, so their bits keep their order
    while let Some(std::cmp::Reverse((bits, k))) = heap.pop() {
        let n = by_x[k];
        if c[n].done || t[k].to_bits() != bits {
            continue;
        }
        (c[n].t, c[n].done) = (t[k], true);
        for o in [c[n].before, c[n].after].into_iter().flatten().filter(|&o| !c[o].done).collect::<Vec<_>>() {
            t[place[o]] = settle(&c, o);
            heap.push(std::cmp::Reverse((t[place[o]].to_bits(), place[o])));
        }
        let paired = c[n].pair != Pair::Alone;
        let r = if paired { c[n].t.min(c[n].d / 2.0) } else { c[n].t };
        for (o, room) in std::mem::take(&mut c[n].outside) {
            if c[o].done {
                continue;
            }
            let mut l = r + room;
            if paired && c[o].pair != Pair::Alone {
                l = l.max(c[n].t);
            }
            if l < c[o].t {
                c[o].t = l;
                t[place[o]] = settle(&c, o);
                heap.push(std::cmp::Reverse((t[place[o]].to_bits(), place[o])));
            }
        }
    }
    ways.into_iter()
        .zip(&p.paths)
        .map(|((range, legs), e)| draw(&c[range], &legs, e.points[0], e.points[e.points.len() - 1]))
        .collect()
}

pub(crate) struct Pen {
    pub(crate) at: [f64; 2],
    pub(crate) segs: Vec<Seg>,
}
impl Pen {
    fn line(&mut self, to: [f64; 2], near: f64) {
        if (to[0] - self.at[0]).hypot(to[1] - self.at[1]) > 1e-6 {
            self.segs.push(Seg { from: self.at, to, arc: None, near });
        }
        self.at = to;
    }
    /// Straight on, over the places where the distance changes.
    pub(crate) fn along(&mut self, leg: &[([f64; 2], f64)], to: [f64; 2]) {
        let u = [0, 1].map(|i| if (to[i] - self.at[i]).abs() > 1e-9 { sign(to[i] - self.at[i]) } else { 0.0 });
        for &(s, near) in leg {
            let far = |q: [f64; 2]| (q[0] - self.at[0]) * u[0] + (q[1] - self.at[1]) * u[1];
            let here = far(s);
            if here <= 1e-9 {
                continue;
            }
            if here >= far(to) {
                return self.line(to, near);
            }
            self.line([0, 1].map(|i| if u[i] != 0.0 { s[i] } else { self.at[i] }), near);
        }
        self.line(to, leg.last().map_or(0.0, |l| l.1));
    }
    pub(crate) fn arc(&mut self, h: [f64; 2], f: f64, r: f64, near: f64) {
        if f.abs() * r < 1e-6 {
            return;
        }
        let a0 = h[1].atan2(h[0]) - f.signum() * std::f64::consts::FRAC_PI_2;
        let m = [self.at[0] - r * a0.cos(), self.at[1] - r * a0.sin()];
        let to = [m[0] + r * (a0 + f).cos(), m[1] + r * (a0 + f).sin()];
        self.segs.push(Seg { from: self.at, to, arc: Some((m, r, a0, f)), near });
        self.at = to;
    }
}

fn draw(c: &[Corner], legs: &[Vec<([f64; 2], f64)>], start: [f64; 2], end: [f64; 2]) -> Vec<Seg> {
    use std::f64::consts::FRAC_PI_2;
    let mut pen = Pen { at: start, segs: Vec::with_capacity(c.len() * 2 + 4) };
    let on = |n: &Corner, d: [f64; 2]| [n.p[0] + d[0] * n.t, n.p[1] + d[1] * n.t];
    for (k, n) in c.iter().enumerate() {
        if n.pair == Pair::Second {
            continue;
        }
        let h = [-n.u[0], -n.u[1]];
        pen.along(&legs[k], on(n, n.u));
        if n.pair == Pair::Alone {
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
