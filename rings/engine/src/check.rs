//! What can be wrong with a picture, asked of the drawn right-angled lines alone: `faults` of the page.

use crate::order::Order;
use crate::place::{Picture, Rect};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Faults {
    pub overlaps: usize,
    pub on_things: usize,
    pub slanted: usize,
    pub outside: usize,
    pub cuts: usize,
    pub same_cuts: usize,
    pub first: String,
}
impl Faults {
    pub fn any(&self) -> bool {
        self.overlaps + self.on_things + self.slanted + self.outside > 0
    }
}

#[derive(Clone, Copy)]
struct Piece {
    x: [f64; 2],
    y: [f64; 2],
    flat: bool,
    near: f64,
}
impl Piece {
    fn on(&self, r: &Rect, side: f64, t: f64) -> bool {
        self.x[1] > r.x + side + t && self.x[0] < r.x + r.w - side - t && self.y[1] > r.y + t && self.y[0] < r.y + r.h - t
    }
}

pub fn faults(order: &Order, p: &Picture) -> Faults {
    let mut f = Faults::default();
    let t = p.tiny;
    let say = |f: &mut String, s: String| {
        if f.is_empty() {
            *f = s;
        }
    };
    let pieces: Vec<Vec<Piece>> = p
        .paths
        .iter()
        .map(|e| {
            (1..e.points.len())
                .map(|n| {
                    let (a, b) = (e.points[n - 1], e.points[n]);
                    let (dx, dy) = ((a[0] - b[0]).abs(), (a[1] - b[1]).abs());
                    if dx.min(dy) > t * 2.1 || !(dx + dy).is_finite() {
                        f.slanted += 1;
                        say(&mut f.first, format!("slanted {} {a:?} {b:?}", e.tie));
                    }
                    Piece {
                        x: [a[0].min(b[0]), a[0].max(b[0])],
                        y: [a[1].min(b[1]), a[1].max(b[1])],
                        flat: dy <= dx,
                        near: e.near[n],
                    }
                })
                .collect()
        })
        .collect();
    let layer = |n: usize| order.ties[p.paths[n].tie].layer;
    let mut met: Vec<[f64; 2]> = vec![];
    for i in 0..pieces.len() {
        for j in i + 1..pieces.len() {
            met.clear();
            for a in &pieces[i] {
                for b in &pieces[j] {
                    if a.flat == b.flat {
                        let (across, along) =
                            if a.flat { ((a.y[0] - b.y[0]).abs(), (a.x, b.x)) } else { ((a.x[0] - b.x[0]).abs(), (a.y, b.y)) };
                        // a link whose layer is not there at all has no width, but for the last bits of a sum
                        let least = a.near.min(b.near);
                        if least > 1e-9
                            && across < least * 0.9
                            && along.0[1].min(along.1[1]) - along.0[0].max(along.1[0]) > t * 2.1
                        {
                            f.overlaps += 1;
                            say(
                                &mut f.first,
                                format!(
                                    "overlap {} {} at {:.3?} {:.3?} and {:.3?} {:.3?}, {across:.3} for {:.3} and {:.3}",
                                    p.paths[i].tie, p.paths[j].tie, a.x, a.y, b.x, b.y, a.near, b.near
                                ),
                            );
                        }
                    } else {
                        let (h, v) = if a.flat { (a, b) } else { (b, a) };
                        let (x, y) = (v.x[0], h.y[0]);
                        if x > h.x[0] - t
                            && x < h.x[1] + t
                            && y > v.y[0] - t
                            && y < v.y[1] + t
                            && !met.iter().any(|q| (q[0] - x).abs() < t * 2.1 && (q[1] - y).abs() < t * 2.1)
                        {
                            met.push([x, y]);
                            f.cuts += 1;
                            f.same_cuts += (layer(i) == layer(j)) as usize;
                        }
                    }
                }
            }
        }
    }
    for (e, l) in p.paths.iter().zip(&pieces) {
        let tie = &order.ties[e.tie];
        for (b, at) in p.boxes.iter().enumerate() {
            for (n, s) in l.iter().enumerate() {
                let own = b == tie.outer && n == 0 || b == tie.inner && n == l.len() - 1;
                let side = if own {
                    at.inset
                } else if b == tie.outer || b == tie.inner {
                    0.0
                } else {
                    -0.5 * at.size
                };
                if s.on(&at.at, side, t) {
                    f.on_things += 1;
                    say(&mut f.first, format!("link {} on box {b}", e.tie));
                }
            }
        }
        for r in &p.labels {
            if l.iter().any(|s| {
                s.x[1] + 2.0 * t > r.x + t && s.x[0] < r.x + r.w - t && s.y[1] + 2.0 * t > r.y + t && s.y[0] < r.y + r.h - t
            }) {
                f.on_things += 1;
                say(&mut f.first, format!("link {} on a label", e.tie));
            }
        }
        for (b, q) in [(tie.outer, e.points[0]), (tie.inner, e.points[e.points.len() - 1])] {
            let (y, h) = p.boxes[b].nodes[tie.layer];
            if q[1] < y - t || q[1] > y + h + t {
                f.on_things += 1;
                say(&mut f.first, format!("link {} not at its node", e.tie));
            }
        }
        let r = &p.rect;
        if e.points.iter().any(|q| q[0] < r.x || q[1] < r.y || q[0] > r.x + r.w || q[1] > r.y + r.h) {
            f.outside += 1;
        }
    }
    let things: Vec<Rect> = p.boxes.iter().map(|b| b.at).chain(p.labels.iter().copied()).collect();
    for (i, a) in things.iter().enumerate() {
        for b in &things[i + 1..] {
            if a.x < b.x + b.w - t && b.x < a.x + a.w - t && a.y < b.y + b.h - t && b.y < a.y + a.h - t {
                f.on_things += 1;
                say(&mut f.first, format!("two things {a:?} {b:?}"));
            }
        }
        let r = &p.rect;
        if a.x < r.x || a.y < r.y || a.x + a.w > r.x + r.w || a.y + a.h > r.y + r.h {
            f.outside += 1;
        }
    }
    f
}

/// Does every row still stand in the kept order, each at least its distance from the one before?
pub fn in_order(plan: &crate::order::Plan, p: &Picture) -> bool {
    plan.rows
        .iter()
        .flatten()
        .all(|&(a, b)| (a + 1..b.max(a + 1)).all(|i| p.places[plan.items[i].key] >= p.places[plan.items[i - 1].key] - 1e-3))
}
