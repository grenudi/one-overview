//! Method b: no turns. Between two rings every link goes along the same smooth step from its place on the outer ring to that on the inner one.
//! There is nothing to order: links that keep their order never touch, those that change places cut once. The price is the height of the room.

use crate::order::ALONG;
use crate::turns::Run;

/// The room as one strip around: the four sides of the inner rectangle, joined by quarter rounds of the length `arc`.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    /// x0, x1, y0, y1 of what lies inside.
    pub inside: [f64; 4],
    pub arc: f64,
    /// How far out each side goes: above, right, below, left.
    pub high: [f64; 4],
}

impl Strip {
    fn long(&self, half: usize) -> f64 {
        if half.is_multiple_of(2) { self.inside[1] - self.inside[0] } else { self.inside[3] - self.inside[2] }
    }
    fn start(&self, half: usize) -> f64 {
        (0..half).map(|h| self.long(h) + self.arc).sum()
    }
    /// The place v on a side as a length around the strip.
    fn around(&self, half: usize, v: f64) -> f64 {
        let from = [self.inside[0], self.inside[2], self.inside[1], self.inside[3]][half];
        self.start(half) + (v - from) * ALONG[half]
    }
    pub fn whole(&self) -> f64 {
        self.start(3) + self.long(3) + self.arc
    }
    /// Both ends of a run, unrolled the way it goes.
    pub fn ends(&self, r: &Run) -> [f64; 2] {
        let a = self.around(r.ha, r.a);
        let b = self.around(r.hb, r.b);
        let rounds = (r.ha as i32 + r.way * r.corners as i32).div_euclid(4) as f64;
        [a, b + rounds * self.whole()]
    }
    /// The point at a length around, a part `out` of the height above what lies inside; and the sides it is on.
    pub fn point(&self, u: f64, out: f64) -> [f64; 2] {
        let mut u = u.rem_euclid(self.whole());
        let [x0, x1, y0, y1] = self.inside;
        for h in 0..4 {
            let d = self.high[h] * out;
            if u <= self.long(h) {
                return [[x0 + u, y0 - d], [x1 + d, y0 + u], [x1 - u, y1 + d], [x0 - d, y1 - u]][h];
            }
            u -= self.long(h);
            if u <= self.arc {
                let (e, w) = (self.high[(h + 1) % 4] * out, u / self.arc * std::f64::consts::FRAC_PI_2);
                let (c, s) = (w.cos(), w.sin());
                return [[x1 + e * s, y0 - d * c], [x1 + d * c, y1 + e * s], [x0 - e * s, y1 + d * c], [x0 - d * c, y0 - e * s]]
                    [h];
            }
            u -= self.arc;
        }
        [x0, y0]
    }
}

const STEPS: usize = 12;
pub fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// How high the room must be so that two neighbours keep the part `keep` of their distance on the slant.
pub fn height(runs: &[Run], strip: &Strip, keep: f64) -> f64 {
    let whole = strip.whole();
    let mut e: Vec<([f64; 2], f64)> = runs.iter().map(|r| (strip.ends(r), r.w)).collect();
    e.sort_by(|p, q| p.0[0].total_cmp(&q.0[0]));
    let mut most = 0.0f64;
    let step: Vec<(f64, f64)> = (1..STEPS).map(|k| k as f64 / STEPS as f64).map(|t| (smooth(t), 6.0 * t * (1.0 - t))).collect();
    for (i, (p, wp)) in e.iter().enumerate() {
        for (q, wq) in e[i + 1..].iter() {
            for shift in [0.0, whole, -whole] {
                let (da, db) = (q[0] + shift - p[0], q[1] + shift - p[1]);
                let slope = (p[1] - p[0]).abs().max((q[1] - q[0]).abs());
                // Two that stand nearer than asked at an end already keep a part of that, not of what was asked: else the height has no end.
                let m = ((wp + wq) / 2.0).min(da.abs()).min(db.abs()) * keep;
                if da * db <= 0.0 || da.abs().min(db.abs()) > (wp + wq) / 2.0 * keep + slope {
                    continue;
                }
                for &(s, ds) in &step {
                    let gap = (da + (db - da) * s).abs() / m;
                    if gap > 1.0001 {
                        most = most.max((slope * ds).powi(2) / (gap * gap - 1.0));
                    }
                }
            }
        }
    }
    most.sqrt()
}

/// Which runs change places, each such pair cuts once; and how many of them cut flatter than 20 degrees.
pub fn cuts(runs: &[Run], strip: &Strip, high: f64) -> Vec<(usize, usize, bool)> {
    let whole = strip.whole();
    let e: Vec<[f64; 2]> = runs.iter().map(|r| strip.ends(r)).collect();
    let mut out = vec![];
    for i in 0..e.len() {
        for j in i + 1..e.len() {
            for shift in [0.0, whole, -whole] {
                let (da, db) = (e[j][0] + shift - e[i][0], e[j][1] + shift - e[i][1]);
                if da * db < 0.0 {
                    let s = da / (da - db);
                    // the step's slope where it has come so far: 6 t (1 - t), t by a few halvings
                    let (mut l, mut h) = (0.0, 1.0);
                    for _ in 0..20 {
                        let t = (l + h) / 2.0;
                        if smooth(t) < s { l = t } else { h = t }
                    }
                    let ds = 6.0 * l * (1.0 - l);
                    let way = |k: usize| ((e[k][1] - e[k][0]) * ds / high).atan();
                    out.push((i, j, (way(i) - way(j)).abs() < 20f64.to_radians()));
                }
            }
        }
    }
    out
}
