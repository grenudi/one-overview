//! A picture while a layer comes or goes: between the one laid with the layer and the one laid as if it were not there at all, the nearer to
//! the first the more of it is there. Both keep the same order, so each distance that holds in both holds in all between; and at either
//! end the picture is the very one that rests there. One laid with half a layer would let go of its gaps all at once.

use crate::place::{BoxAt, Layer, Path, Picture, Places, Rect};

/// The sets of layers to lay with, and how much of each: the layers that are there at least so much, for each such much. Two that come and
/// go at the same time need three pictures. None when every layer is there or not.
pub fn sets(layers: &[Layer]) -> Vec<(Vec<bool>, f64)> {
    let mut much: Vec<f64> = layers.iter().map(|l| l.there).filter(|&t| t > 0.0).collect();
    much.sort_by(|a, b| b.total_cmp(a));
    much.dedup();
    let most = much.first().copied().unwrap_or(1.0);
    much.iter()
        .enumerate()
        .map(|(n, &t)| (layers.iter().map(|l| l.there >= t).collect(), (t - much.get(n + 1).unwrap_or(&0.0)) / most))
        .collect()
}

/// The least part of its width that a bent link keeps beside another.
const THIN: f64 = 0.35;

/// In the midst of a glide two pieces that change sides, or come from two pictures, can pass each other nearer than either wants: there both
/// keep no more distance than there is, and are drawn thinner the longer they go beside each other.
pub fn thin(p: &mut Picture) {
    struct Piece {
        path: usize,
        n: usize,
        /// Not all are level to the last bit.
        at: [f64; 2],
        along: [f64; 2],
        near: f64,
    }
    let tiny = p.tiny;
    // each pair asks with the widths as they came, so that no order decides
    let (wides, near0): (Vec<Vec<f64>>, Vec<Vec<f64>>) = p.paths.iter().map(|e| (e.wide.clone(), e.near.clone())).unzip();
    let mut all: [Vec<Piece>; 2] = Default::default();
    for (path, e) in p.paths.iter().enumerate() {
        for n in 1..e.points.len() {
            let (a, b) = (e.points[n - 1], e.points[n]);
            let flat = ((a[1] - b[1]).abs() <= (a[0] - b[0]).abs()) as usize;
            let along = [a[1 - flat].min(b[1 - flat]), a[1 - flat].max(b[1 - flat])];
            if e.near[n] > 0.0 && along[1] - along[0] > tiny {
                all[flat].push(Piece { path, n, at: [a[flat].min(b[flat]), a[flat].max(b[flat])], along, near: e.near[n] });
            }
        }
    }
    for list in &mut all {
        list.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]));
        let most = list.iter().map(|l| l.near).fold(0.0, f64::max);
        for (i, a) in list.iter().enumerate() {
            for b in list[i + 1..].iter().take_while(|b| b.at[0] - a.at[0] < most) {
                let (across, along) = ((b.at[0] - a.at[1]).max(0.0), a.along[1].min(b.along[1]) - a.along[0].max(b.along[0]));
                if a.path == b.path || along <= tiny {
                    continue;
                }
                let least = a.near.min(b.near);
                if across < least {
                    for s in [a, b] {
                        let near = &mut p.paths[s.path].near[s.n];
                        *near = near.min(least - (least - across) * (along / tiny - 1.0).min(1.0));
                    }
                }
            }
        }
    }
    // The widths go by whole legs, so that nothing changes where only the distances along one do, and a leg goes on over a step as far as that
    // is less than a lane.
    struct Leg {
        path: usize,
        flat: usize,
        own: std::ops::Range<usize>,
        at: [f64; 2],
        near: f64,
        /// Its pieces and those over a step.
        parts: Vec<Part>,
    }
    struct Part {
        at: [f64; 2],
        along: [f64; 2],
        near: f64,
        there: f64,
        counts: f64,
    }
    let mut legs: [Vec<Leg>; 2] = Default::default();
    for (path, e) in p.paths.iter().enumerate() {
        let mut own: Vec<Leg> = vec![];
        for n in 1..e.points.len() {
            let (a, b) = (e.points[n - 1], e.points[n]);
            let flat = ((a[1] - b[1]).abs() <= (a[0] - b[0]).abs()) as usize;
            if own.last().is_none_or(|l| l.flat != flat) {
                own.push(Leg { path, flat, own: n..n, at: [f64::INFINITY, f64::NEG_INFINITY], near: 0.0, parts: vec![] });
            }
            let leg = own.last_mut().unwrap();
            leg.own.end = n + 1;
            leg.at = [leg.at[0].min(a[flat]).min(b[flat]), leg.at[1].max(a[flat]).max(b[flat])];
            let along = [a[1 - flat].min(b[1 - flat]), a[1 - flat].max(b[1 - flat])];
            if e.part[n] > 0.0 && along[1] - along[0] > tiny {
                let there = e.part[n].clamp(1e-9, 1.0);
                let near = near0[path][n];
                leg.near = leg.near.max(near);
                // one that lies by another with no distance at all is not to be thinned for it: the less it keeps the less it counts
                let counts = (near / (0.2 * wides[path][n] * there).max(1e-12)).min(1.0);
                leg.parts.push(Part { at: [a[flat].min(b[flat]), a[flat].max(b[flat])], along, near, there, counts });
            }
        }
        let count: Vec<usize> = own.iter().map(|l| l.parts.len()).collect();
        for i in 2..own.len() {
            let (step, near) = (
                (own[i].at[0] - own[i - 2].at[1]).max(own[i - 2].at[0] - own[i].at[1]).max(0.0),
                own[i].near.min(own[i - 2].near),
            );
            let (u, v) = (own[i - 2].own.clone(), own[i].own.clone());
            let c = 1 - own[i].flat;
            let on =
                (e.points[u.end - 1][c] - e.points[u.start - 1][c]) * (e.points[v.end - 1][c] - e.points[v.start - 1][c]) > 0.0;
            let goes = 1.0 - step / near.max(1e-12);
            if on && goes > 0.0 {
                for (to, from) in [(i, i - 2), (i - 2, i)] {
                    let over: Vec<_> =
                        own[from].parts[..count[from]].iter().map(|q| Part { counts: q.counts * goes, ..*q }).collect();
                    own[to].parts.extend(over);
                }
            }
        }
        own.into_iter().filter(|l| !l.parts.is_empty()).for_each(|l| legs[l.flat].push(l));
    }
    for list in &mut legs {
        list.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]));
        let most = list.iter().map(|l| l.near).fold(0.0, f64::max);
        for (i, a) in list.iter().enumerate() {
            for b in list[i + 1..].iter().take_while(|b| b.at[0] - a.at[0] < 2.0 * most) {
                if a.path == b.path {
                    continue;
                }
                // how long they go too near beside each other, in distances, and how much too near on the whole
                let (mut long, mut less) = (0.0, 0.0);
                for x in &a.parts {
                    for y in &b.parts {
                        let l = (x.along[1].min(y.along[1]) - x.along[0].max(y.along[0])).max(0.0) * x.counts * y.counts;
                        // Of a piece that is not in every picture yet, or whose layer comes or goes, only a part is there: it counts so much
                        // for the others, and the others for it. What there is between two is shared by their widths, as in `lanes`.
                        let w = (x.near * (y.there / x.there).min(1.0) + y.near * (x.there / y.there).min(1.0)) / 2.0;
                        let across = (y.at[0] - x.at[1]).max(x.at[0] - y.at[1]).max(0.0);
                        if l > 0.0 && across < w {
                            let under = 1.0 - (across / w).max(THIN);
                            let l = l / w * (under * 8.0).min(1.0);
                            long += l;
                            less += l * under * x.there.min(y.there);
                        }
                    }
                }
                if long <= 1.0 {
                    continue;
                }
                let less = less / long * ((long - 1.0) / 1.5).min(1.0);
                for s in [a, b] {
                    let e = &mut p.paths[s.path];
                    for n in s.own.clone() {
                        e.wide[n] = e.wide[n].min(wides[s.path][n] * (1.0 - less));
                    }
                }
            }
        }
    }
}

fn rect(all: &[(Rect, f64)]) -> Rect {
    all.iter().fold(Rect::default(), |s, (r, v)| Rect { x: s.x + r.x * v, y: s.y + r.y * v, w: s.w + r.w * v, h: s.h + r.h * v })
}

/// So much of each picture; they have the same links with the same corners. Tells the places of each beside the mixed ones, since a glide
/// that sets out from here must find both.
pub fn mix(parts: Vec<(Picture, f64)>) -> Picture {
    let sum = |of: &dyn Fn(&Picture) -> f64| parts.iter().map(|(p, v)| of(p) * v).sum::<f64>();
    let rects = |of: &dyn Fn(&Picture) -> Rect| rect(&parts.iter().map(|(p, v)| (of(p), *v)).collect::<Vec<_>>());
    // the one with all layers
    let last = &parts[parts.len() - 1].0;
    let paths = (0..last.paths.len()).map(|n| {
        let e = &last.paths[n];
        debug_assert!(parts.iter().all(|p| p.0.paths[n].points.len() == e.points.len()));
        let mut path = Path {
            tie: e.tie,
            there: sum(&|p| p.paths[n].there),
            points: (0..e.points.len()).map(|i| [0, 1].map(|c| sum(&|p| p.paths[n].points[i][c]))).collect(),
            near: (0..e.near.len()).map(|i| sum(&|p| p.paths[n].near[i])).collect(),
            wide: (0..e.wide.len()).map(|i| sum(&|p| p.paths[n].wide[i])).collect(),
            part: (0..e.part.len()).map(|i| sum(&|p| p.paths[n].part[i])).collect(),
        };
        // a level piece that is not in every picture yet: how near the bent link comes to those beside it hangs on how long the piece is by now
        for i in 1..e.points.len().saturating_sub(1) {
            let still = |q: &Path| {
                q.near[i] == 0.0
                    && q.wide[i] > 0.0
                    && [0, 1].iter().all(|&c| (q.points[i][c] - q.points[i - 1][c]).abs() <= last.tiny)
            };
            if parts.iter().any(|p| still(&p.0.paths[n])) && path.wide[i] > 0.0 {
                let far = |a: usize| {
                    (path.points[a][0] - path.points[a - 1][0]).abs() + (path.points[a][1] - path.points[a - 1][1]).abs()
                };
                let (w, r) = (path.wide[i], path.near[i] / path.wide[i]);
                let (long, high) = (far(i), if i > 1 { far(i - 1) } else { 0.0 } + far(i + 1));
                path.wide[i] = w * r.max((high + r * long) / long.hypot(high).max(1e-12)).min(1.0);
            }
        }
        path.tidy(last.tiny);
        path
    });
    let boxes = last.boxes.iter().enumerate().map(|(b, x)| BoxAt {
        at: rects(&|p| p.boxes[b].at),
        nodes: (0..x.nodes.len()).map(|l| (sum(&|p| p.boxes[b].nodes[l].0), sum(&|p| p.boxes[b].nodes[l].1))).collect(),
        says: rects(&|p| p.boxes[b].says),
        ..x.clone()
    });
    let places = Places {
        at: (0..last.places.at.len()).map(|i| sum(&|p| p.places.at[i])).collect(),
        sets: parts.iter().map(|(p, _)| p.places.clone()).collect(),
        ..last.places.clone()
    };
    Picture {
        rect: rects(&|p| p.rect),
        paths: paths.collect(),
        boxes: boxes.collect(),
        labels: (0..last.labels.len()).map(|n| rects(&|p| p.labels[n])).collect(),
        bands: (0..last.bands.len()).map(|n| rects(&|p| p.bands[n])).collect(),
        places,
        ..last.clone()
    }
}
