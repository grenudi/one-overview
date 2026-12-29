//! Every link straight, wherever it can be: two places of a link on the same side, one ring apart, become one where that is possible.

use crate::order::Plan;

const EPS: f64 = 1e-6;
/// After so many steps for each place something pushes without end. The page stops after 4000 (or 20000) in all, which a web twice as large
/// as the real one needs: there it stopped halfway, and links lay on boxes and on each other.
const STEPS: usize = 1000;

pub struct Bounds {
    pub lo: f64,
    pub hi: f64,
}

pub struct Way {
    /// Boxes stand still.
    pub boxes: bool,
    /// What is straight already is joined first.
    pub first: bool,
    /// A box gives way by this part of its own length.
    pub give: Option<f64>,
    /// The links with the shortest step sideways are joined first; else in the order of the ties.
    pub shortest: bool,
}

struct Groups<'a> {
    apart: &'a [f64],
    row: Vec<(usize, usize)>,
    of: Vec<usize>,
    off: Vec<f64>,
    has: Vec<Vec<usize>>,
    lo: Vec<f64>,
    hi: Vec<f64>,
    was: Vec<(bool, usize, f64)>,
    far: Vec<f64>,
    seen: Vec<u32>,
    round: u32,
    list: Vec<usize>,
}

impl Groups<'_> {
    fn after(&self, m: usize) -> Option<(usize, f64)> {
        (m + 1 < self.row[m].1).then(|| (m + 1, self.apart[m]))
    }
    fn before(&self, m: usize) -> Option<(usize, f64)> {
        (m > self.row[m].0).then(|| (m - 1, self.apart[m - 1]))
    }
    fn push(&mut self, mut list: Vec<usize>) -> bool {
        let mut n = 0;
        while n < list.len() {
            if n > STEPS * self.of.len() {
                return false;
            }
            let g = list[n];
            for k in 0..self.has[g].len() {
                let m = self.has[g][k];
                if let Some((t, d)) = self.after(m) {
                    let (h, v) = (self.of[t], self.lo[g] + self.off[m] + d - self.off[t]);
                    if v > self.lo[h] + EPS {
                        self.was.push((false, h, self.lo[h]));
                        self.lo[h] = v;
                        if v > self.hi[h] + 1e-5 {
                            return false;
                        }
                        list.push(h);
                    }
                }
                if let Some((t, d)) = self.before(m) {
                    let (h, v) = (self.of[t], self.hi[g] + self.off[m] - d - self.off[t]);
                    if v < self.hi[h] - EPS {
                        self.was.push((true, h, self.hi[h]));
                        self.hi[h] = v;
                        if self.lo[h] > v + 1e-5 {
                            return false;
                        }
                        list.push(h);
                    }
                }
            }
            n += 1;
        }
        true
    }
    /// Does the chain of neighbours from group a to group b need more than so much?
    fn needs(&mut self, a: usize, b: usize, most: f64) -> bool {
        self.round += 1;
        let mut list = std::mem::take(&mut self.list);
        list.clear();
        list.push(a);
        self.far[a] = 0.0;
        self.seen[a] = self.round;
        let mut n = 0;
        let mut found = false;
        'all: while n < list.len() {
            // At places of 1e9 and more the rounding is larger than EPS: groups that lie around each other then push without end.
            if n > 100_000 {
                found = true;
                break;
            }
            let g = list[n];
            for &m in &self.has[g] {
                if let Some((t, d)) = self.after(m) {
                    let (h, v) = (self.of[t], self.far[g] + self.off[m] + d - self.off[t]);
                    if self.seen[h] == self.round && v <= self.far[h] + EPS || self.lo[h] > self.hi[b] + most + 1e3 {
                        continue;
                    }
                    if h == b && v > most + 1e-5 {
                        found = true;
                        break 'all;
                    }
                    if h == a {
                        continue;
                    }
                    self.far[h] = v;
                    self.seen[h] = self.round;
                    list.push(h);
                }
            }
            n += 1;
        }
        self.list = list;
        found
    }
    /// Place q at place p plus by: two groups into one, or nothing changed.
    fn join(&mut self, p: usize, q: usize, by: f64) -> bool {
        let (a, b) = (self.of[p], self.of[q]);
        if a == b {
            return (self.off[q] - self.off[p] - by).abs() < 1e-3;
        }
        let s = self.off[p] + by - self.off[q];
        let (l, h) = (self.lo[a].max(self.lo[b] - s), self.hi[a].min(self.hi[b] - s));
        if l > h + 1e-5 || self.needs(a, b, s) || self.needs(b, a, -s) {
            return false;
        }
        self.was.clear();
        self.was.extend([(false, a, self.lo[a]), (true, a, self.hi[a])]);
        let mine = self.has[a].len();
        let other = std::mem::take(&mut self.has[b]);
        for &m in &other {
            self.of[m] = a;
            self.off[m] += s;
        }
        self.has[a].extend(&other);
        (self.lo[a], self.hi[a]) = (l, l.max(h));
        if self.push(vec![a]) {
            return true;
        }
        while let Some((high, n, x)) = self.was.pop() {
            if high { self.hi[n] = x } else { self.lo[n] = x }
        }
        self.has[a].truncate(mine);
        for &m in &other {
            self.of[m] = b;
            self.off[m] -= s;
        }
        self.has[b] = other;
        false
    }
}

/// `length[i]`: how long a box is along its row. It changes the places `c`.
#[expect(clippy::too_many_arguments, reason = "rows of the same nodes, borrowed apart; one of them is changed")]
pub fn join_up(
    plan: &Plan,
    apart: &[f64],
    c: &mut [f64],
    dy: &[f64],
    length: &[f64],
    fixed: impl Fn(usize) -> bool,
    rim: impl Fn(usize, usize) -> Bounds,
    how: &Way,
) {
    let n = c.len();
    let want = c.to_vec();
    let mut g = Groups {
        apart,
        row: plan.items.iter().map(|i| i.row).collect(),
        of: (0..n).collect(),
        off: vec![0.0; n],
        has: (0..n).map(|i| vec![i]).collect(),
        lo: vec![0.0; n],
        hi: vec![0.0; n],
        was: vec![],
        far: vec![0.0; n],
        seen: vec![0; n],
        round: 0,
        list: vec![],
    };
    for (r, row) in plan.rows.iter().enumerate() {
        for (h, &(from, to)) in row.iter().enumerate() {
            let b = rim(r, h);
            for i in from..to {
                (g.lo[i], g.hi[i]) = (b.lo.min(want[i]), b.hi.max(want[i]));
            }
        }
    }
    let still: Vec<bool> = (0..n).map(&fixed).collect();
    for i in 0..n {
        if still[i] {
            (g.lo[i], g.hi[i]) = (want[i], want[i]);
        } else if let (Some(give), true) = (how.give, length[i] > 0.0) {
            (g.lo[i], g.hi[i]) = (g.lo[i].max(want[i] - give * length[i]), g.hi[i].min(want[i] + give * length[i]));
        }
    }
    g.push((0..n).collect());
    let seat = |p: &crate::order::Pass| match (p.item, p.stub) {
        (Some(i), _) => (i, 0.0),
        (None, Some(s)) => (plan.box_item[plan.stubs[s].of], dy[s]),
        _ => unreachable!("a place is in a row or at a box"),
    };
    let mut pairs: Vec<(usize, usize, f64)> = plan
        .ways
        .iter()
        .flat_map(|w| w.windows(2))
        .filter(|w| w[0].half == w[1].half)
        .map(|w| {
            let ((p, x), (q, y)) = (seat(&w[0]), seat(&w[1]));
            (p, q, x - y)
        })
        .collect();
    if how.shortest {
        let far = |&(p, q, by): &(usize, usize, f64)| (want[q] - want[p] - by).abs();
        pairs.sort_by(|a, b| far(a).total_cmp(&far(b)));
    }
    if how.first {
        for &(p, q, by) in &pairs {
            if (want[q] - want[p] - by).abs() < 1e-3 {
                g.join(p, q, by);
            }
        }
    }
    let left: Vec<_> = pairs.into_iter().filter(|&(p, q, by)| !g.join(p, q, by)).collect();
    // the groups as near as can be to where their places were drawn to, and the two sides of a bend near to each other
    let live: Vec<usize> = (0..n).filter(|&k| !g.has[k].is_empty()).collect();
    let mean: Vec<f64> =
        live.iter().map(|&k| g.has[k].iter().fold(0.0, |s, &m| s + (want[m] - g.off[m])) / g.has[k].len() as f64).collect();
    let mut pull: Vec<Vec<(usize, f64)>> = vec![vec![]; n];
    let mut x = vec![0.0; n];
    for (&k, &m) in live.iter().zip(&mean) {
        x[k] = m;
    }
    for (p, q, by) in left {
        let (a, b, s) = (g.of[p], g.of[q], g.off[p] + by - g.off[q]);
        if a != b {
            pull[a].push((b, -s));
            pull[b].push((a, s));
        }
    }
    let (mut left_, mut right) = (vec![0.0; n], vec![0.0; n]);
    let mut on = vec![true; n];
    for _ in 0..4 {
        for (&k, &m) in live.iter().zip(&mean) {
            let (mut v, mut w) = (m, 1.0);
            for &(h, s) in &pull[k] {
                v += 2.0 * (x[h] + s);
                w += 2.0;
            }
            let y = g.hi[k].min(g.lo[k].max(v / w));
            (left_[k], right[k]) = (y, y);
        }
        for up in [true, false] {
            let at = if up { &mut left_ } else { &mut right };
            let sign = if up { 1.0 } else { -1.0 };
            let mut list = live.clone();
            list.sort_by(|&a, &b| (sign * at[a]).total_cmp(&(sign * at[b])));
            on.fill(true);
            let mut k = 0;
            while k < list.len() && k < STEPS * n {
                let a = list[k];
                on[a] = false;
                for &m in &g.has[a] {
                    if let Some((t, d)) = if up { g.after(m) } else { g.before(m) } {
                        let (h, v) = (g.of[t], at[a] + g.off[m] + sign * d - g.off[t]);
                        if sign * (v - at[h]) > EPS {
                            at[h] = v;
                            if !on[h] {
                                on[h] = true;
                                list.push(h);
                            }
                        }
                    }
                }
                k += 1;
            }
        }
        for &k in &live {
            x[k] = (left_[k] + right[k]) / 2.0;
        }
    }
    for i in 0..n {
        if !still[i] {
            c[i] = x[g.of[i]] + g.off[i];
        }
    }
}
