//! What a link shows along its way: how wide its band is, where its number stands in it, and where it ends under another: `carve` of the page.

use crate::calm::Seg;
use crate::marks::{self, Mark};
use crate::order::{Order, Plan};
use crate::place::Picture;

/// How high the digits are in their band.
pub const HIGH: f64 = 0.68;
/// How fast a band opens or closes along its way.
pub const RATE: f64 = 0.16;
/// Fewer pixels than this and a digit is no digit.
pub const LEAST_HIGH: f64 = 1.6;
/// A bend with a radius under so many widths carries no number.
pub const TIGHT: f64 = 1.9;
/// In a glide one may be on a bend down to this; so far a number gives way little by little.
pub const TIGHTEST: f64 = 1.5;

/// How long a number is when its digits are 1 high.
pub fn long(text: &str) -> f64 {
    text.chars().fold(-1.15, |s, c| s + if c == '-' { 3.2 } else { 6.2 } + 1.15) / 10.0
}

/// Each tie's number: band of its inner box, band of its outer one, and which it is among those of its layer. It hangs on the order alone.
pub fn numbers(order: &Order, all: &Plan) -> Vec<String> {
    let mut told = vec![String::new(); order.ties.len()];
    let mut seen = std::collections::HashMap::new();
    for (ring, sides) in order.rings.iter().enumerate() {
        for slot in sides.iter().flatten() {
            let crate::order::Slot::Box(b) = *slot else { continue };
            for (layer, node) in all.nodes[b].iter().enumerate() {
                for s in node.iter().flatten().map(|&s| &all.stubs[s]).filter(|s| !s.inward) {
                    let pair = (order.bands_at[ring], order.bands_at[all.ring_of[order.ties[s.tie].outer]]);
                    let n = seen.entry((pair, layer)).or_insert(0);
                    *n += 1;
                    told[s.tie] = format!("{}-{}-{n}", pair.0, pair.1);
                }
            }
        }
    }
    told
}

/// A bent way with the length at which each piece begins.
#[derive(Clone, Copy)]
pub struct Way<'a> {
    pub segs: &'a [Seg],
    at: &'a [f64],
}
impl Way<'_> {
    pub fn long(&self) -> f64 {
        self.at[self.at.len() - 1]
    }
    fn seg(&self, a: f64) -> usize {
        self.at[1..self.segs.len()].partition_point(|&s| s <= a)
    }
    /// The point at a length along the way, and the direction there.
    pub fn point(&self, a: f64) -> ([f64; 2], [f64; 2]) {
        let i = self.seg(a);
        along(&self.segs[i], a - self.at[i], self.at[i + 1] - self.at[i])
    }
}

fn along(s: &Seg, v: f64, long: f64) -> ([f64; 2], [f64; 2]) {
    match s.arc {
        None => {
            let d = [(s.to[0] - s.from[0]) / long, (s.to[1] - s.from[1]) / long];
            ([s.from[0] + d[0] * v, s.from[1] + d[1] * v], d)
        }
        Some((m, r, a0, f)) => {
            let w = f.signum();
            let (sin, cos) = (a0 + w * v / r).sin_cos();
            ([m[0] + r * cos, m[1] + r * sin], [-w * sin, w * cos])
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Text {
    /// Its middle along the way, how high its digits are, and half its length.
    pub at: f64,
    pub high: f64,
    pub half: f64,
    /// It is read against the way.
    pub back: bool,
}

/// Where a band ends beside one that passes over it, and how its end leans to lie along that one's edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub at: f64,
    pub lean: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Band {
    /// Where each piece begins, and at last the whole length.
    pub at: Vec<f64>,
    /// How wide the band may be on each piece, and how wide it is at each joint.
    pub most: Vec<f64>,
    pub joint: Vec<f64>,
    pub texts: Vec<Text>,
    pub gaps: Vec<[End; 2]>,
}
impl Band {
    fn new(segs: &[Seg], allows: impl Fn(f64) -> f64) -> Band {
        let mut at = Vec::with_capacity(segs.len() + 1);
        at.push(0.0);
        for s in segs {
            let l = s.arc.map_or_else(|| (s.to[0] - s.from[0]).hypot(s.to[1] - s.from[1]), |a| a.3.abs() * a.1);
            at.push(at[at.len() - 1] + l);
        }
        let most: Vec<f64> = segs.iter().map(|s| allows(s.near)).collect();
        let mut joint: Vec<f64> = (0..at.len())
            .map(|i| most.get(i).copied().unwrap_or(f64::INFINITY).min(if i > 0 { most[i - 1] } else { f64::INFINITY }))
            .collect();
        for i in 1..joint.len() {
            joint[i] = joint[i].min(joint[i - 1] + RATE * (at[i] - at[i - 1]));
        }
        for i in (0..joint.len() - 1).rev() {
            joint[i] = joint[i].min(joint[i + 1] + RATE * (at[i + 1] - at[i]));
        }
        Band { at, most, joint, ..Band::default() }
    }
    pub fn way<'a>(&'a self, segs: &'a [Seg]) -> Way<'a> {
        Way { segs, at: &self.at }
    }
    pub fn long(&self) -> f64 {
        self.at[self.at.len() - 1]
    }
    pub fn wide(&self, a: f64) -> f64 {
        let i = self.at[1..self.most.len()].partition_point(|&s| s <= a);
        self.most[i].min(self.joint[i] + RATE * (a - self.at[i])).min(self.joint[i + 1] + RATE * (self.at[i + 1] - a))
    }
    /// The narrowest place of a stretch: at its ends or at a joint, since between two joints a band is never narrower than at both.
    pub(crate) fn narrowest(&self, a: f64, b: f64) -> f64 {
        let from = self.at.partition_point(|&s| s <= a);
        self.at[from..]
            .iter()
            .zip(&self.joint[from..])
            .take_while(|j| *j.0 < b)
            .map(|j| *j.1)
            .fold(self.wide(a).min(self.wide(b)), f64::min)
    }
}

/// How wide a band is where links keep this distance, on a screen k times as large.
pub fn allowed(k: f64) -> impl Fn(f64) -> f64 {
    move |near| (near * 0.42).min(1.0 / k).max((near * 0.86).min(near - 1.2 / k))
}

/// A straight piece of a way, for finding the cuts; a bend is asked as a few.
struct Piece {
    way: usize,
    seg: usize,
    a: [f64; 2],
    b: [f64; 2],
    at: f64,
    long: f64,
    x: [f64; 2],
    y: [f64; 2],
}

/// Where a link ends that passes under another, seen from the cut at c: where its middle comes to the other's edge and a little ground.
fn end(low: Way, over: (&Seg, f64), c: f64, dir: f64, off: f64, k: f64) -> End {
    let (seg, wide) = over;
    let need = wide / 2.0 + off;
    let (m, d) = match seg.arc {
        Some((m, ..)) => (m, [0.0; 2]),
        None => along(seg, 0.0, (seg.to[0] - seg.from[0]).hypot(seg.to[1] - seg.from[1])),
    };
    let away = |q: [f64; 2]| match seg.arc {
        Some((m, r, ..)) => ((q[0] - m[0]).hypot(q[1] - m[1]) - r).abs(),
        None => ((q[0] - m[0]) * d[1] - (q[1] - m[1]) * d[0]).abs(),
    };
    let mut a = c;
    for _ in 0..12 {
        let left = need - away(low.point(a).0);
        if left < 0.05 / k {
            break;
        }
        a += dir * left;
        if a < 0.0 || a > low.long() {
            break;
        }
    }
    a = a.max(0.0).min(low.long());
    let (q, u) = low.point(a);
    let v = if seg.arc.is_some() { [-(q[1] - m[1]), q[0] - m[0]] } else { d };
    let (across, with) = (u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
    End { at: a, lean: if across.abs() < 1e-9 { 0.0 } else { (with / across).clamp(-1.6, 1.6) } }
}

/// Two pieces that cut, and how far along each the cut lies, 0 to 1.
type Cut = (usize, usize, f64, f64);

/// All cuts of the ways.
fn cuts(ways: &[Vec<Seg>], bands: &[Band]) -> (Vec<Piece>, Vec<Cut>) {
    let mut s: Vec<Piece> = Vec::with_capacity(ways.iter().map(|w| w.len() * 3).sum());
    for (way, w) in ways.iter().enumerate() {
        for (seg, piece) in w.iter().enumerate() {
            let (from, long) = (bands[way].at[seg], bands[way].at[seg + 1] - bands[way].at[seg]);
            let n = piece.arc.map_or(1.0, |a| (a.3.abs() / 0.4).ceil().max(1.0));
            let mut a = along(piece, 0.0, long).0;
            for j in 1..=n as usize {
                let b = along(piece, long * j as f64 / n, long).0;
                s.push(Piece {
                    way,
                    seg,
                    a,
                    b,
                    at: from + long * (j - 1) as f64 / n,
                    long: long / n,
                    x: [a[0].min(b[0]), a[0].max(b[0])],
                    y: [a[1].min(b[1]), a[1].max(b[1])],
                });
                a = b;
            }
        }
    }
    s.sort_by(|a, b| a.x[0].total_cmp(&b.x[0]));
    let mut found = vec![];
    for (n, p) in s.iter().enumerate() {
        for (m, q) in s.iter().enumerate().skip(n + 1) {
            if q.x[0] > p.x[1] + 1e-6 {
                break;
            }
            if q.way == p.way || q.y[0] > p.y[1] + 1e-6 || q.y[1] < p.y[0] - 1e-6 {
                continue;
            }
            let (u, v) = ([p.b[0] - p.a[0], p.b[1] - p.a[1]], [q.b[0] - q.a[0], q.b[1] - q.a[1]]);
            let d = u[0] * v[1] - u[1] * v[0];
            if d.abs() < 1e-9 {
                continue;
            }
            let w = [q.a[0] - p.a[0], q.a[1] - p.a[1]];
            let (e, f) = ((w[0] * v[1] - w[1] * v[0]) / d, (w[0] * u[1] - w[1] * u[0]) / d);
            // Bends are made to end exactly where another link crosses, so cuts at a joint are common; such a one counts with both its pieces,
            // else the last bit of a sum decides, and the numbers beside it tremble.
            const ON: std::ops::RangeInclusive<f64> = -1e-6..=1.0 + 1e-6;
            if ON.contains(&e) && ON.contains(&f) {
                found.push((n, m, e, f));
            }
        }
    }
    (s, found)
}

/// For each path its band with texts and gaps. `rank[i]`: the higher passes over the lower; in one rank the wider band passes over, so that
/// the band in focus stays whole. `texts[i]`: the number of path i.
pub fn carve(order: &Order, p: &Picture, ways: &[Vec<Seg>], k: f64, rank: &[i32], texts: &[&str]) -> Vec<Band> {
    carve_as(order, p, ways, k, rank, texts, None)
}

/// The same with the numbers near to where they are wished, so that they go on evenly in a glide.
pub fn carve_as(
    order: &Order,
    p: &Picture,
    ways: &[Vec<Seg>],
    k: f64,
    rank: &[i32],
    texts: &[&str],
    wishes: Option<&[Vec<Mark>]>,
) -> Vec<Band> {
    let mut bands: Vec<Band> = ways.iter().map(|w| Band::new(w, allowed(k))).collect();
    // where no number may stand: beside a cut, over a gap, on a bend too tight for it
    let mut shut: Vec<Vec<([f64; 2], f64)>> = vec![vec![]; ways.len()];
    let (pieces, found) = cuts(ways, &bands);
    for (n, m, e, f) in found {
        let (s, t) = (&pieces[n], &pieces[m]);
        let len = |p: &Piece| (p.b[0] - p.a[0]).hypot(p.b[1] - p.a[1]);
        let d = (s.b[0] - s.a[0]) * (t.b[1] - t.a[1]) - (s.b[1] - s.a[1]) * (t.b[0] - t.a[0]);
        // links that change places in their bends cut each other flatter than any on the page
        let sin = (d.abs() / len(s) / len(t)).max(if p.straight { 0.1 } else { 0.35 });
        let (a, b) = (s.at + s.long * e, t.at + t.long * f);
        let (wa, wb) = (bands[s.way].wide(a), bands[t.way].wide(b));
        let under = match rank[s.way].cmp(&rank[t.way]) {
            std::cmp::Ordering::Equal if (wa - wb).abs() > 0.2 / k => wa < wb,
            std::cmp::Ordering::Equal => s.way < t.way,
            o => o.is_lt(),
        };
        let (low, over, c) = if under { (s.way, (&ways[t.way][t.seg], wb), a) } else { (t.way, (&ways[s.way][s.seg], wa), b) };
        // what only begins to be there keeps the others off only so much
        let there = |way: usize| p.paths[way].there;
        let gap = [-1.0, 1.0]
            .map(|dir| end(bands[low].way(&ways[low]), over, c, dir, 1.3 / k * there(if under { t.way } else { s.way }), k));
        // a cut at the joint of two pieces is found with each of them; it is one gap
        let near = |a: f64, b: f64| (a - b).abs() < 0.02 / k;
        match bands[low].gaps.iter_mut().find(|g| near(g[0].at, gap[0].at) && near(g[1].at, gap[1].at)) {
            Some(g) => {
                for (old, new) in g.iter_mut().zip(gap) {
                    if new.lean.abs() < old.lean.abs() {
                        old.lean = new.lean;
                    }
                }
            }
            None => bands[low].gaps.push(gap),
        }
        shut[low].push((gap.map(|e| e.at), there(s.way + t.way - low)));
        let (ra, rb) = ((wb / 2.0 + 2.0 / k * there(t.way)) / sin, (wa / 2.0 + 2.0 / k * there(s.way)) / sin);
        shut[s.way].push(([a - ra, a + ra], there(t.way)));
        shut[t.way].push(([b - rb, b + rb], there(s.way)));
    }
    for (i, band) in bands.iter_mut().enumerate() {
        band.gaps.sort_by(|a, b| a[0].at.total_cmp(&b[0].at));
        let tie = &order.ties[p.paths[i].tie];
        let (outer, inner) = (&p.boxes[tie.outer], &p.boxes[tie.inner]);
        let (a0, a1) = (outer.inset, band.long() - inner.inset);
        for (n, s) in ways[i].iter().enumerate() {
            let (from, to) = (band.at[n], band.at[n + 1]);
            let tight = s.arc.map_or(0.0, |a| TIGHT - a.1 / band.wide(from + (to - from) / 2.0));
            if tight > 0.0 {
                // in a glide a bend shuts by degrees, from its middle
                let less = if wishes.is_some() { (to - from) / 2.0 * (1.0 - tight / (TIGHT - TIGHTEST)).max(0.0) } else { 0.0 };
                shut[i].push(([from + less, to - less], 1.0));
            }
        }
        shut[i].sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        let mut from = a0 + 2.0 * outer.size;
        let last = a1 - 2.0 * inner.size;
        let long = long(texts[i]);
        if let Some(wishes) = wishes {
            band.texts = marks::put(band, band.way(&ways[i]), &shut[i], [from, last], &wishes[i], long, k);
            continue;
        }
        let mut put = vec![];
        for &([a, b], _) in shut[i].iter().chain([&([last, f64::INFINITY], 1.0)]) {
            if a > from {
                fill(
                    band,
                    band.way(&ways[i]),
                    [from, a.min(last)],
                    [a0 + 6.0 * outer.size, a1 - 6.0 * inner.size],
                    long,
                    k,
                    &mut put,
                );
            }
            from = from.max(b);
            if from >= last {
                break;
            }
        }
        put.sort_by(|a, b| a.at.total_cmp(&b.at));
        band.texts = put;
    }
    if p.straight {
        give_way(&mut bands, p, ways, &pieces, k, texts);
    }
    bands
}

/// How far a point is from a piece of a way.
fn away(q: [f64; 2], s: &Seg) -> f64 {
    let to = |e: [f64; 2]| (q[0] - e[0]).hypot(q[1] - e[1]);
    match s.arc {
        Some((m, r, from, turn)) => {
            let on = ((q[1] - m[1]).atan2(q[0] - m[0]) - from) * turn.signum();
            if on.rem_euclid(std::f64::consts::TAU) <= turn.abs() { (to(m) - r).abs() } else { to(s.from).min(to(s.to)) }
        }
        None => {
            let (u, v) = ([s.to[0] - s.from[0], s.to[1] - s.from[1]], [q[0] - s.from[0], q[1] - s.from[1]]);
            let on = ((u[0] * v[0] + u[1] * v[1]) / (u[0] * u[0] + u[1] * u[1]).max(1e-12)).clamp(0.0, 1.0);
            (v[0] - u[0] * on).hypot(v[1] - u[1] * on)
        }
    }
}

/// Two steep steps beside each other can come nearer than their bands are wide. A number that stands there gets lower, as far as the other's
/// middle would come over its ground, and by as much as that one is there.
fn give_way(bands: &mut [Band], p: &Picture, ways: &[Vec<Seg>], pieces: &[Piece], k: f64, texts: &[&str]) {
    struct Spot {
        way: usize,
        n: usize,
        c: [f64; 2],
        /// As far from its middle as another's middle could matter.
        far: f64,
        high: f64,
    }
    let mut spots: Vec<Spot> = vec![];
    for (way, band) in bands.iter().enumerate() {
        spots.extend(band.texts.iter().enumerate().map(|(n, t)| Spot {
            way,
            n,
            c: band.way(&ways[way]).point(t.at).0,
            far: t.half + t.high,
            high: t.high,
        }));
    }
    spots.sort_by(|a, b| a.c[0].total_cmp(&b.c[0]));
    let most = spots.iter().map(|s| s.far).fold(0.0, f64::max);
    for o in pieces {
        let seg = &ways[o.way][o.seg];
        // a bend goes a little beyond its chords
        let sag = seg.arc.map_or(0.0, |a| a.1 * 0.02);
        let there = p.paths[o.way].there;
        let first = spots.partition_point(|s| s.c[0] < o.x[0] - sag - most);
        for s in spots[first..].iter_mut().take_while(|s| s.c[0] <= o.x[1] + sag + most) {
            if s.way == o.way || s.c[1] < o.y[0] - sag - s.far || s.c[1] > o.y[1] + sag + s.far || away(s.c, seg) >= s.far {
                continue;
            }
            let (band, t) = (&bands[s.way], &bands[s.way].texts[s.n]);
            let way = band.way(&ways[s.way]);
            let least =
                (0..=10).map(|j| away(way.point(t.at + t.half * (j as f64 / 5.0 - 1.0)).0, seg)).fold(f64::INFINITY, f64::min);
            // a little less than there is, since it is asked at some points only
            s.high = s.high.min(t.high - (t.high - 1.9 * least).max(0.0) * there);
        }
    }
    for s in &spots {
        let t = &mut bands[s.way].texts[s.n];
        (t.high, t.half) = (s.high, s.high * long(texts[s.way]) / 2.0);
    }
    bands.iter_mut().for_each(|b| b.texts.retain(|t| t.high * k >= LEAST_HIGH));
}

/// The numbers in one free stretch: one at each end where the link ends there, the rest at even steps, each as long as the band is wide there.
fn fill(band: &Band, way: Way, [a, b]: [f64; 2], ends: [f64; 2], long: f64, k: f64, out: &mut Vec<Text>) {
    let need = |v: f64| HIGH * band.wide(v) * long;
    let step = |v: f64| 3.0 * need(v);
    let (mut l, mut h) = (a, b);
    if h - l < need((l + h) / 2.0) {
        return;
    }
    // around c, as high as the band allows over its whole length
    let mut put = |c: f64| {
        let mut high = HIGH * band.wide(c);
        for _ in 0..2 {
            let w = high * long / 2.0;
            high = high.min(HIGH * band.wide(a.max(c - w)).min(band.wide(b.min(c + w))));
        }
        // two more things the page does not ask: that the band is nowhere narrower between, and that no number stands there already
        high = high.min(HIGH * band.narrowest(a.max(c - high * long / 2.0), b.min(c + high * long / 2.0)));
        let half = high * long / 2.0;
        if high * k < LEAST_HIGH
            || c - half < a - 1e-6
            || c + half > b + 1e-6
            || out.iter().any(|t| (t.at - c).abs() < t.half + half)
        {
            return false;
        }
        let d = way.point(c).1;
        out.push(Text { at: c, high, half, back: d[0] < -0.02 || d[0].abs() <= 0.02 && d[1] > 0.0 });
        true
    };
    let (first, last) = (l < ends[0], h > ends[1]);
    if first && h - l > step(l) * 1.4 && put(l + need(l) / 2.0) {
        l += need(l) * 1.8;
    }
    if last && h - l > step(h) * 1.4 && put(h - need(h) / 2.0) {
        h -= need(h) * 1.8;
    }
    const M: usize = 16;
    let part = (h - l) / M as f64;
    let mut sum = [0.0; M + 1];
    for j in 0..M {
        sum[j + 1] = sum[j] + part / step(l + (h - l) * (j as f64 + 0.5) / M as f64);
    }
    let n = (sum[M] + 0.5).floor().max(1.0);
    let mut m = 0;
    for j in 0..n as usize {
        let goal = sum[M] * (j as f64 + 0.5) / n;
        while m < M - 1 && sum[m + 1] < goal {
            m += 1;
        }
        put(l + part * (m as f64 + (goal - sum[m]) / (sum[m + 1] - sum[m])));
    }
}
