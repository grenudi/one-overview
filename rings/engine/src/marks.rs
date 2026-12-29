//! The numbers of a link in a glide. Each number of the one end picture goes on evenly to one of the other; one too many shrinks away, one too
//! few grows. On its way a number gives way to what crosses the link: it stands aside, and where there is no room it gets smaller.

use crate::carve::{Band, HIGH, LEAST_HIGH, Text, Way};

/// Where a number wishes to be: how far along its link, 0 to 1, and how high in relation to the height its band allows there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub at: f64,
    pub high: f64,
    /// How near it is to a picture at rest, 1 there.
    pub still: f64,
}

/// The wishes that lead to what stands on a band at rest.
pub fn of(band: &Band) -> Vec<Mark> {
    band.texts.iter().map(|t| Mark { at: t.at / band.long(), high: t.high / (HIGH * band.wide(t.at)), still: 1.0 }).collect()
}

/// The wishes on the way from the one end to the other. Partners keep their order and are chosen so that all go as little as can be.
pub fn between(from: &[Mark], to: &[Mark], part: f64) -> Vec<Mark> {
    if part >= 1.0 || from.is_empty() {
        return to.to_vec();
    }
    if to.is_empty() {
        return from.to_vec();
    }
    let turned = from.len() > to.len();
    let (few, many) = if turned { (to, from) } else { (from, to) };
    // way[i][j]: the least way of the first i of the few among the first j of the many
    let mut way = vec![vec![0.0; many.len() + 1]; few.len() + 1];
    for i in 1..=few.len() {
        way[i][i - 1] = f64::INFINITY;
        for j in i..=many.len() {
            way[i][j] = way[i][j - 1].min(way[i - 1][j - 1] + (few[i - 1].at - many[j - 1].at).abs());
        }
    }
    // at rest a number may stand where the way comes to stand upright; it is let go, and taken up again, by degrees
    let still = |a: Mark, b: Mark| (a.still * (1.0 - part / 0.15)).max(b.still * (1.0 - (1.0 - part) / 0.15)).max(0.0);
    let mut out = Vec::with_capacity(many.len());
    let mut i = few.len();
    for j in (1..=many.len()).rev() {
        let m = many[j - 1];
        if i > 0 && way[i][j] < way[i][j - 1] {
            i -= 1;
            let (a, b) = if turned { (m, few[i]) } else { (few[i], m) };
            out.push(Mark { at: a.at + (b.at - a.at) * part, high: a.high + (b.high - a.high) * part, still: still(a, b) });
        } else {
            // the ones that go are gone at half time, the others come after it
            let there = if turned { 1.0 - 2.0 * part } else { 2.0 * part - 1.0 };
            if there > 0.0 {
                out.push(Mark { high: m.high * there, still: if turned { still(m, few[0]) } else { still(few[0], m) }, ..m });
            }
        }
    }
    out.reverse();
    out
}

/// The stretch and the place on it for a number of this full length that wishes to be at `at`, and how much of it is there. Between two stretches
/// it goes from the one's edge to the other's, and is nothing half way. A stretch too short for it counts by degrees, so that one that opens
/// or shuts takes the number over while it is nothing.
fn seat(open: &[[f64; 2]], at: f64, full: f64) -> Option<(usize, f64, f64)> {
    if full <= 0.0 {
        return None;
    }
    let counts = |n: usize| (2.0 * (open[n][1] - open[n][0]) / full - 1.0).clamp(0.0, 1.0);
    let n = open.partition_point(|o| o[1] < at);
    let on = open.get(n).is_some_and(|o| o[0] <= at);
    // how much each stretch would have of it: were each there or not, as likely as it counts
    let mut has: Vec<(usize, f64)> = vec![];
    let here = if on { counts(n) } else { 0.0 };
    has.push((n, here));
    // the nearest on the one side and on the other, each with how likely it is; at last that there is none
    let nearest = |all: &mut dyn Iterator<Item = usize>| {
        let (mut left, mut found) = (1.0, vec![]);
        for i in all {
            let c = counts(i);
            if c > 0.0 {
                found.push((Some(i), left * c));
                left *= 1.0 - c;
            }
            if left <= 0.0 {
                return found;
            }
        }
        found.push((None, left));
        found
    };
    if here < 1.0 {
        let before = nearest(&mut (0..n).rev());
        let after = nearest(&mut (n + on as usize..open.len()));
        for &(b, p) in &before {
            for &(a, q) in &after {
                let (to, there) = match (b, a) {
                    (Some(b), Some(a)) => {
                        let (back, on) = (at - open[b][1], open[a][0] - at);
                        (if back < on { b } else { a }, (on - back).abs() / (on + back).max(1e-12))
                    }
                    (Some(n), None) | (None, Some(n)) => (n, 1.0),
                    (None, None) => continue,
                };
                let part = (1.0 - here) * p * q * there;
                match has.iter_mut().find(|h| h.0 == to) {
                    Some(h) => h.1 += part,
                    None => has.push((to, part)),
                }
            }
        }
    }
    let &(to, most) = has.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let there = 2.0 * most - has.iter().map(|h| h.1).sum::<f64>();
    (there > 0.0).then(|| (to, at.clamp(open[to][0], open[to][1]), there))
}

/// The numbers among the shut stretches, each with how much of what shuts it is there. What comes or goes takes the numbers in its way to
/// other places while it is hardly there: just then they are nothing, by degrees before and after.
pub fn put(band: &Band, way: Way, shut: &[([f64; 2], f64)], ends: [f64; 2], wishes: &[Mark], long: f64, k: f64) -> Vec<Text> {
    const HARDLY: f64 = 0.15;
    let with = |of: &dyn Fn(f64) -> bool| {
        let shut: Vec<[f64; 2]> = shut.iter().filter(|s| of(s.1)).map(|s| s.0).collect();
        put_between(band, way, &shut, ends, wishes, long)
    };
    let mut all = with(&|t| t >= HARDLY);
    let mut comes: Vec<f64> = shut.iter().map(|s| s.1).filter(|&t| t < 2.0 * HARDLY).collect();
    comes.sort_by(f64::total_cmp);
    comes.dedup();
    let mut left = vec![1.0; all.len()];
    for c in comes {
        let other = with(&|t| (t >= HARDLY) != (t == c));
        let near = 1.0 - (c - HARDLY).abs() / HARDLY;
        for ((a, b), left) in all.iter().zip(&other).zip(&mut left) {
            let moves = match (a, b) {
                (Some(a), Some(b)) => (a.at - b.at).abs().max((a.high - b.high).abs()) * k,
                _ => 1.0,
            };
            *left *= 1.0 - moves.min(1.0) * near;
        }
    }
    all.iter_mut().zip(left).for_each(|(t, left)| *t = t.map(|t| Text { high: t.high * left, half: t.half * left, ..t }));
    all.into_iter().flatten().filter(|t| t.high * k >= LEAST_HIGH).collect()
}

/// The numbers as near to their wishes as there is room between the shut stretches (by growing start), within the two ends.
fn put_between(
    band: &Band,
    way: Way,
    shut: &[[f64; 2]],
    [first, last]: [f64; 2],
    wishes: &[Mark],
    long: f64,
) -> Vec<Option<Text>> {
    let mut open: Vec<[f64; 2]> = vec![];
    let mut from = first;
    for &[a, b] in shut.iter().chain([&[last, f64::INFINITY]]) {
        if a.min(last) > from {
            open.push([from, a.min(last)]);
        }
        from = from.max(b);
    }
    // by stretch: the middle and half the length of each number, and how near it is to rest
    let mut put: Vec<Vec<([f64; 3], usize)>> = vec![vec![]; open.len()];
    for (i, m) in wishes.iter().enumerate() {
        let at = m.at * band.long();
        let full = m.high * HIGH * band.wide(at) * long;
        if let Some((n, c, there)) = seat(&open, at, full) {
            put[n].push(([c, m.high * HIGH * band.wide(c) * long / 2.0 * there, m.still], i));
        }
    }
    let mut out = vec![None; wishes.len()];
    for (&[l, h], put) in open.iter().zip(&mut put) {
        let need: f64 = put.iter().map(|p| 2.0 * p.0[1]).sum();
        let less = ((h - l) / need).min(1.0);
        let mut at = l;
        for (p, _) in put.iter_mut() {
            p[1] *= less;
            p[0] = p[0].max(at + p[1]);
            at = p[0] + p[1];
        }
        at = h;
        for (p, _) in put.iter_mut().rev() {
            p[0] = p[0].min(at - p[1]);
            at = p[0] - p[1];
        }
        for &([c, half, still], n) in put.iter() {
            let d = way.point(c).1;
            // it turns round where the way comes to stand upright, and is nothing there for a moment
            let edge = if d[1] > 0.0 { 0.02 } else { -0.02 };
            let mut high = (2.0 * half / long).min(HIGH * band.narrowest((c - half).max(0.0), (c + half).min(band.long())));
            high *= 1.0 - (1.0 - ((d[0] - edge).abs() / 0.02).min(1.0)) * (1.0 - still);
            out[n] = Some(Text { at: c, high, half: high * long / 2.0, back: d[0] < -0.02 || d[0].abs() <= 0.02 && d[1] > 0.0 });
        }
    }
    out
}
