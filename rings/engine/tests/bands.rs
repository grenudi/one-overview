//! What stands on the links: the rules for numbers and gaps, asked of the drawn band alone.

mod rows;
use rings::calm::{Seg, calm};
use rings::carve::{Band, HIGH, LEAST_HIGH, TIGHT, carve, long, numbers};
use rings::order::Order;
use rings::place::{Method, Picture};

const REAL: [&str; 4] = ["build", "real", "wide", "layers"];

struct Drawn<'a> {
    order: &'a Order,
    picture: &'a Picture,
    ways: Vec<Vec<Seg>>,
    bands: Vec<Band>,
    texts: Vec<&'a str>,
    k: f64,
}

fn all(name: &str, method: impl Into<rows::How>, mut each: impl FnMut(usize, Drawn)) {
    let (order, cases) = rows::read(name);
    let told = numbers(&order, &order.plan(&vec![true; order.layers], true));
    let mut n = 0;
    rows::walk(&order, &cases, method, |_, _, f, _| {
        let p = &f.picture;
        let ways = calm(p, 6.0);
        let rank: Vec<i32> = p.paths.iter().map(|e| -(order.ties[e.tie].layer as i32)).collect();
        let texts: Vec<&str> = p.paths.iter().map(|e| &*told[e.tie]).collect();
        let bands = carve(&order, p, &ways, f.k, &rank, &texts);
        each(n, Drawn { order: &order, picture: p, ways, bands, texts, k: f.k });
        n += 1;
    });
}

/// Asked of points along the bands, not of what `carve` thought: where two bands cut is found anew from close points.
fn rules(d: &Drawn) -> Vec<String> {
    let mut wrong = vec![];
    let (p, k) = (d.picture, d.k);
    let step = 1.0 / k;
    let lines: Vec<Vec<[f64; 2]>> = d
        .bands
        .iter()
        .zip(&d.ways)
        .map(|(b, w)| {
            let n = (b.long() / step).ceil();
            (0..=n as usize).map(|i| b.way(w).point(b.long() * i as f64 / n).0).collect()
        })
        .collect();
    let cell = 20.0 / k;
    let mut grid: std::collections::HashMap<(i64, i64), Vec<(usize, usize)>> = Default::default();
    for (i, l) in lines.iter().enumerate() {
        for (n, q) in l.iter().enumerate() {
            grid.entry(((q[0] / cell).floor() as i64, (q[1] / cell).floor() as i64)).or_default().push((i, n));
        }
    }
    for (i, b) in d.bands.iter().enumerate() {
        let e = &p.paths[i];
        let tie = &d.order.ties[e.tie];
        let way = b.way(&d.ways[i]);
        let (from, to) = (p.boxes[tie.outer].inset, b.long() - p.boxes[tie.inner].inset);
        let mut say = |rule: &str, at: f64| wrong.push(format!("link {} at {at:.2} of {:.2}: {rule}", e.tie, b.long()));
        let mut before = from;
        for t in &b.texts {
            let (l, h) = (t.at - t.half, t.at + t.half);
            if l < before - 1e-6 || h > to + 1e-6 {
                say("a number beyond its link's end or on the number before it", t.at);
            }
            before = h;
            if (t.half * 2.0 - long(d.texts[i]) * t.high).abs() > 1e-9 || t.high * k < LEAST_HIGH {
                say("a number not whole or too small", t.at);
            }
            if b.gaps.iter().any(|g| g[0].at < h - 1e-6 && g[1].at > l + 1e-6) {
                say("a number on a gap", t.at);
            }
            for j in 0..=20 {
                let a = l + (h - l) * j as f64 / 20.0;
                if t.high > HIGH * b.wide(a) + 1e-6 {
                    say("a number higher than its band", a);
                    break;
                }
            }
            for (n, s) in d.ways[i].iter().enumerate() {
                if s.arc.is_some_and(|a| a.1 < TIGHT * b.wide((b.at[n] + b.at[n + 1]) / 2.0))
                    && b.at[n] < h - 1e-6
                    && b.at[n + 1] > l + 1e-6
                {
                    say("a number on a bend too tight", t.at);
                }
            }
            // no other band's middle comes over the number's own ground
            'over: for j in 0..=10 {
                let q = way.point(l + (h - l) * j as f64 / 10.0).0;
                let c = [(q[0] / cell).floor() as i64, (q[1] / cell).floor() as i64];
                for (x, y) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
                    for &(o, n) in grid.get(&(c[0] + x, c[1] + y)).into_iter().flatten() {
                        let r = lines[o][n];
                        if o != i && (r[0] - q[0]).hypot(r[1] - q[1]) < t.high / 2.0 {
                            say(&format!("link {} runs over a number", p.paths[o].tie), t.at);
                            break 'over;
                        }
                    }
                }
            }
        }
    }
    wrong
}

#[test]
fn every_number_stands_whole_on_its_link() {
    let mut wrong = vec![];
    for name in REAL.iter().map(|n| n.to_string()).chain((0..40).map(|n| format!("r{n}"))) {
        for how in [Method::Asking.into(), rows::STRAIGHT] {
            all(&name, how, |n, d| wrong.extend(rules(&d).into_iter().map(|w| format!("{how:?} {name} {n} {w}"))));
        }
    }
    assert!(wrong.is_empty(), "{} broken, the first {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}
