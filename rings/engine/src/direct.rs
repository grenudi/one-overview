//! The turns between two rings from the order of the links, with hardly any trying.
//!
//! Links that go along the ring's direction: the furthest on turns furthest out; those against it: the furthest back. That cuts only where the
//! kept order itself does. What disturbs it are links that leave inwards where another comes in: the one that comes in must turn further out.
//! So the order begins as the sorted one, every link is then moved to where it costs least (a cut 1, a link on another 1000) until none gains,
//! and only where two still lie on each other one of them turns twice, by the nearest free column beside the place where they meet.

use crate::order::ALONG;
use crate::turns::{Leg, Run, Turns};

const INF: f64 = f64::INFINITY;
const NONE: (f64, f64) = (INF, -INF);
const FAR: f64 = 1e7;

/// The part of each side a run covers with its level piece.
type Spans = [(f64, f64); 4];
fn spans(p: &Run) -> Spans {
    let mut s = [NONE; 4];
    if p.corners == 0 {
        s[p.ha] = (p.a.min(p.b), p.a.max(p.b));
        return s;
    }
    if p.corners == 2 {
        s[(p.ha as i32 + p.way).rem_euclid(4) as usize] = (-INF, INF);
    }
    s[p.ha] = if p.way as f64 * ALONG[p.ha] > 0.0 { (p.a, INF) } else { (-INF, p.a) };
    s[p.hb] = if p.way as f64 * ALONG[p.hb] > 0.0 { (-INF, p.b) } else { (p.b, INF) };
    s
}

struct Laid {
    at: Vec<usize>,
    /// Which two still lie on each other: the first leaves where the second comes in.
    stuck: Vec<(usize, usize)>,
    cuts: i64,
}

/// The order that cuts least as long as nothing else is asked.
fn sorted(list: &[Run]) -> Vec<usize> {
    let from: Vec<f64> = list.iter().map(|r| r.ha as f64 * FAR + ALONG[r.ha] * r.a).collect();
    let with: Vec<bool> = list.iter().map(|r| if r.corners > 0 { r.way > 0 } else { (r.b - r.a) * ALONG[r.ha] > 0.0 }).collect();
    // the ring is a circle: it is opened at the corner the fewest pass
    let mut over = [0; 4];
    for r in list {
        let mut h = r.ha;
        for _ in 0..r.corners {
            let g = (h as i32 + r.way).rem_euclid(4) as usize;
            over[if r.way > 0 { g } else { h }] += 1;
            h = g;
        }
    }
    let open = (0..4).min_by_key(|&h| over[h]).unwrap_or(0) as f64 * FAR - FAR / 2.0;
    let far = |i: usize| (from[i] - open).rem_euclid(4.0 * FAR);
    let mut rank: Vec<usize> = (0..list.len()).collect();
    rank.sort_by(|&i, &j| {
        with[j].cmp(&with[i]).then(if with[i] { far(j).total_cmp(&far(i)) } else { far(i).total_cmp(&far(j)) })
    });
    rank
}

fn lay(list: &[Run]) -> Laid {
    let n = list.len();
    let s: Vec<Spans> = list.iter().map(spans).collect();
    // what it costs when i turns further out than j
    let mut w = vec![0i64; n * n];
    for (i, p) in list.iter().enumerate() {
        for (j, q) in list.iter().enumerate() {
            w[i * n + j] = if p.of == q.of {
                if p.part <= q.part { 0 } else { 1_000_000 }
            } else {
                let over = |s: (f64, f64), x: f64| (x > s.0 && x < s.1) as i64;
                over(s[i][q.ha], q.a)
                    + over(s[j][p.hb], p.b)
                    + if p.hb == q.ha && (p.b - q.a).abs() < (p.w + q.w) / 2.0 * 0.993 { 1000 } else { 0 }
            };
        }
    }
    let mut seq = sorted(list);
    // each to the place where it costs least; what does not gain stays
    for _ in 0..12 {
        let mut better = false;
        for i in 0..n {
            let at = seq.iter().position(|&k| k == i).unwrap();
            let gain = |k: usize| w[i * n + k] - w[k * n + i]; // when i goes from before k to behind it, this much is won
            let (mut best, mut most, mut sum) = (at, 0, 0);
            for (m, &k) in seq.iter().enumerate().skip(at + 1) {
                sum += gain(k);
                if sum > most {
                    (best, most) = (m, sum);
                }
            }
            sum = 0;
            for m in (0..at).rev() {
                sum -= gain(seq[m]);
                if sum > most {
                    (best, most) = (m, sum);
                }
            }
            if best != at {
                seq.remove(at);
                seq.insert(best, i);
                better = true;
            }
        }
        if !better {
            break;
        }
    }
    let mut l = Laid { at: vec![0; n], stuck: vec![], cuts: 0 };
    for (m, &i) in seq.iter().enumerate() {
        for &j in &seq[..m] {
            let (x, back) = (w[j * n + i], w[i * n + j]);
            l.cuts += x % 1000;
            if x >= 1000 {
                l.stuck.push((j, i));
            }
            if l.at[j] >= l.at[i] {
                let both = (list[i].w + list[j].w) / 2.0;
                if back > x
                    || (0..4)
                        .any(|h| s[i][h] != NONE && s[j][h] != NONE && s[i][h].1.min(s[j][h].1) > s[i][h].0.max(s[j][h].0) - both)
                {
                    l.at[i] = l.at[j] + 1;
                }
            }
        }
    }
    l
}

pub fn directly(runs: &[Run], taken: &[Vec<f64>; 4], line: f64, rim: [[f64; 2]; 2]) -> Turns {
    let most = runs.iter().fold(line, |m, r| m.max(r.w));
    let mut list = runs.to_vec();
    let mut now = lay(&list);
    let mut t = Turns { laid: 1, ..Turns::default() };
    t.knots = now.stuck.iter().map(|&(i, j)| (list[i].of, list[j].of)).collect();
    let mut used = taken.clone();
    let mut tired = vec![0i64; runs.len()];
    while !now.stuck.is_empty() && t.twice < 80 {
        let mut best: Option<(i64, Vec<Run>, Laid, f64, usize, usize)> = None;
        let (i, j) = now.stuck[0];
        // i leaves where j comes in: i leaves elsewhere, or j comes in elsewhere; the nearest free column on each side
        for (k, leaves) in [(i, true), (j, false)] {
            let o = list[k];
            let (half, v) = if leaves { (o.hb, o.b) } else { (o.ha, o.a) };
            let out = most * (t.twice + 1) as f64;
            let free = |x: &f64| used[half].iter().all(|y| (x - y).abs() >= most - 1e-6);
            let ends = [rim[half % 2][0] - out, rim[half % 2][1] + out];
            for low in [true, false] {
                let near = used[half]
                    .iter()
                    .map(|x| if low { x - most } else { x + most })
                    .filter(|&x| if low { x < v } else { x > v })
                    .filter(free)
                    .min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()));
                let x = near.unwrap_or(ends[!low as usize]);
                let next = (o.part
                    + list.iter().filter(|r| r.of == o.of && r.part > o.part).map(|r| r.part).fold(o.part + 1.0, f64::min))
                    / 2.0;
                let (mut one, mut two) = (Run { b: x, ..o }, Run { a: x, part: next, ..o });
                let still = if leaves { &mut two } else { &mut one };
                (still.ha, still.hb, still.corners, still.way) = (half, half, 0, 0);
                if leaves {
                    one.hb = half
                } else {
                    two.ha = half
                }
                let mut tried = list.clone();
                tried[k] = one;
                tried.insert(k + 1, two);
                let l = lay(&tried);
                t.laid += 1;
                let c = 500 * l.stuck.len() as i64 + l.cuts + 200 * tired[o.of];
                if best.as_ref().is_none_or(|b| c < b.0) {
                    best = Some((c, tried, l, x, half, o.of));
                }
            }
        }
        let Some((_, tried, l, x, half, of)) = best else { break };
        (list, now) = (tried, l);
        used[half].push(x);
        t.columns[half].push(x);
        tired[of] += 1;
        t.twice += 1;
    }
    t.legs = vec![vec![]; runs.len()];
    for (o, &line) in list.iter().zip(&now.at) {
        t.legs[o.of].push(Leg { run: *o, line });
    }
    t.legs.iter_mut().for_each(|l| l.sort_by(|p, q| p.run.part.total_cmp(&q.run.part)));
    let lines = now.at.iter().max().map_or(0, |m| m + 1);
    for h in 0..4 {
        let mut wide = vec![-1.0f64; lines];
        for (o, &line) in list.iter().zip(&now.at) {
            if spans(o)[h] != NONE {
                wide[line] = wide[line].max(o.w);
            }
        }
        for line in (0..lines).rev().filter(|&l| wide[l] >= 0.0) {
            t.passing[h].push(line);
            t.widths[h].push(wide[line]);
        }
    }
    t
}
