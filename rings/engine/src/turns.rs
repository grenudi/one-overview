//! Between two rings lie closed lines, one inside the other. Each link comes from the outer ring at `a` on side `ha`, turns onto one of
//! these lines, follows it over some corners and leaves it at `b` on side `hb`. Line 0 is the outermost.

use crate::order::ALONG;

#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub a: f64,
    pub ha: usize,
    pub b: f64,
    pub hb: usize,
    pub corners: usize,
    /// 1 along the ring's direction, -1 against it.
    pub way: i32,
    pub w: f64,
    pub of: usize,
    pub part: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub run: Run,
    pub line: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Turns {
    /// For each run given, its pieces one after the other.
    pub legs: Vec<Vec<Leg>>,
    /// Which lines pass a side, from the inside out, and how wide each is there.
    pub passing: [Vec<usize>; 4],
    pub widths: [Vec<f64>; 4],
    pub twice: usize,
    pub columns: [Vec<f64>; 4],
    pub knots: Vec<(usize, usize)>,
    /// How often a whole room was laid.
    pub laid: usize,
}

const INF: f64 = f64::INFINITY;

fn span(p: &Run, half: usize) -> Option<(f64, f64)> {
    if p.corners == 0 {
        return (p.ha == half).then(|| (p.a.min(p.b), p.a.max(p.b)));
    }
    let with = p.way as f64 * ALONG[half] > 0.0;
    if half == p.ha {
        return Some(if with { (p.a, INF) } else { (-INF, p.a) });
    }
    if half == p.hb {
        return Some(if with { (-INF, p.b) } else { (p.b, INF) });
    }
    (p.corners == 2 && (p.ha as i32 + p.way).rem_euclid(4) as usize == half).then_some((-INF, INF))
}
fn covers(p: &Run, half: usize, x: f64) -> bool {
    span(p, half).is_some_and(|s| x > s.0 && x < s.1)
}
fn beside(p: &Run, q: &Run) -> bool {
    let both = (p.w + q.w) / 2.0;
    (0..4).any(|h| matches!((span(p, h), span(q, h)), (Some(s), Some(t)) if s.1.min(t.1) > s.0.max(t.0) - both))
}
/// p leaves inwards where q comes in: they would lie on each other if p turned further out.
fn meets(p: &Run, q: &Run) -> bool {
    p.hb == q.ha && (p.b - q.a).abs() < (p.w + q.w) / 2.0 * 0.993
}
/// What is wrong when p turns further out than q: the cuts, and 1000 where they lie on each other.
fn wrong(p: &Run, q: &Run) -> i64 {
    if p.of == q.of {
        return if p.part < q.part { 0 } else { 1_000_000 };
    }
    covers(p, q.ha, q.a) as i64 + covers(q, p.hb, p.b) as i64 + if meets(p, q) { 1000 } else { 0 }
}

struct Laid {
    at: Vec<usize>,
    harmed: Vec<usize>,
    harms: i64,
    cuts: i64,
    pairs: Vec<(usize, usize)>,
}

fn lay(list: &[Run]) -> Laid {
    let n = list.len();
    let w: Vec<i64> = (0..n * n).map(|k| if k / n == k % n { 0 } else { wrong(&list[k / n], &list[k % n]) }).collect();
    let mut harm: Vec<i64> = (0..n).map(|i| (0..n).map(|j| (w[i * n + j] - w[j * n + i]).max(0)).sum()).collect();
    let mut l = Laid { at: vec![0; n], harmed: vec![], harms: 0, cuts: 0, pairs: vec![] };
    let mut done: Vec<usize> = Vec::with_capacity(n);
    let mut is = vec![false; n];
    while done.len() < n {
        let i = (0..n).filter(|&k| !is[k]).min_by_key(|&k| harm[k]).unwrap();
        let mut t = 0;
        for &j in &done {
            if l.at[j] + 1 > t && (w[i * n + j] > w[j * n + i] || beside(&list[i], &list[j])) {
                t = l.at[j] + 1;
            }
            let x = w[j * n + i];
            l.cuts += x % 1000;
            if x >= 1000 {
                l.harms += 1;
                for k in [i, j] {
                    if !l.harmed.contains(&k) {
                        l.harmed.push(k);
                    }
                }
                l.pairs.push((list[j].of, list[i].of));
            }
        }
        l.at[i] = t;
        is[i] = true;
        done.push(i);
        for (k, h) in harm.iter_mut().enumerate() {
            *h -= (w[k * n + i] - w[i * n + k]).max(0);
        }
    }
    l
}

fn finish(list: &[Run], at: &[usize], runs: usize) -> Turns {
    let mut t = Turns { legs: vec![vec![]; runs], ..Turns::default() };
    for (o, &line) in list.iter().zip(at) {
        t.legs[o.of].push(Leg { run: *o, line });
    }
    for l in &mut t.legs {
        l.sort_by(|p, q| p.run.part.total_cmp(&q.run.part));
    }
    let lines = at.iter().max().map_or(0, |m| m + 1);
    for h in 0..4 {
        let mut wide = vec![-1.0f64; lines];
        for (o, &line) in list.iter().zip(at) {
            if span(o, h).is_some() {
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

/// As the page does it: the order of the lines from asking every pair, and where links change places exactly, trying.
pub fn by_asking(runs: &[Run], taken: &[Vec<f64>; 4], line: f64, rim: [[f64; 2]; 2]) -> Turns {
    let most = runs.iter().fold(line, |m, r| m.max(r.w));
    let mut list = runs.to_vec();
    let mut now = lay(&list);
    let (mut twice, mut laid) = (0, 1);
    let knots = now.pairs.clone();
    let mut used = taken.clone();
    let mut tired = vec![0i64; runs.len()];
    let mut columns: [Vec<f64>; 4] = Default::default();
    while now.harms > 0 && twice < 80 {
        let mut best: Option<(i64, Vec<Run>, Laid, f64, usize, usize)> = None;
        for &i in now.harmed.iter().take(8) {
            let o = list[i];
            for &half in &[o.ha, o.hb][..if o.corners > 0 { 2 } else { 1 }] {
                let middle = if o.corners == 0 {
                    (o.a + o.b) / 2.0
                } else if half == o.ha {
                    o.a
                } else {
                    o.b
                };
                let out = most * (twice + 1) as f64;
                let far = [rim[half % 2][0] - out, rim[half % 2][1] + out];
                let mut free: Vec<f64> = used[half]
                    .iter()
                    .flat_map(|x| [x - most, x + most])
                    .chain(far)
                    .filter(|x| used[half].iter().all(|y| (x - y).abs() >= most - 1e-6))
                    .collect();
                free.sort_by(|p, q| (p - middle).abs().total_cmp(&(q - middle).abs()));
                free.truncate(8);
                free.push(far[1]);
                let next = (o.part
                    + list.iter().filter(|r| r.of == o.of && r.part > o.part).map(|r| r.part).fold(o.part + 1.0, f64::min))
                    / 2.0;
                for x in free {
                    let (mut one, mut two) = (Run { b: x, ..o }, Run { a: x, part: next, ..o });
                    let still = if half == o.ha { &mut one } else { &mut two };
                    (still.ha, still.hb, still.corners, still.way) = (half, half, 0, 0);
                    let mut tried = list.clone();
                    tried[i] = one;
                    tried.insert(i + 1, two);
                    let l = lay(&tried);
                    laid += 1;
                    let c = 500 * l.harms + l.cuts + 200 * tired[o.of];
                    if best.as_ref().is_none_or(|b| c < b.0) {
                        best = Some((c, tried, l, x, half, o.of));
                    }
                }
            }
        }
        let Some((_, tried, l, x, half, of)) = best else { break };
        (list, now) = (tried, l);
        used[half].push(x);
        columns[half].push(x);
        twice += 1;
        tired[of] += 1;
    }
    Turns { twice, columns, knots, laid, ..finish(&list, &now.at, runs.len()) }
}
