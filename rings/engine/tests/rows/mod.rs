//! Reads `tests/orders`: a kept order, then the sizes of rings, boxes and layers of picture after picture, as the web page turned them.
// each test takes what it needs of this
#![allow(dead_code)]

use rings::order::{End, Order, Plan, Slot, Tie};
use rings::place::{Fit, Layer, Look, Method, Picture, Places, Start, ring_between, ring_fit};

pub struct Case {
    pub between: bool,
    pub part: f64,
    pub k0: f64,
    pub window: [f64; 2],
    pub look: Look,
    /// The scale the web page came to.
    pub k: f64,
}

/// How the pictures are laid: a method alone is the page's way of placing.
#[derive(Clone, Copy, Debug)]
pub struct How {
    pub method: Method,
    pub straight: bool,
}
impl From<Method> for How {
    fn from(method: Method) -> How {
        How { method, straight: false }
    }
}
pub const STRAIGHT: How = How { method: Method::Direct, straight: true };
impl How {
    /// How often a picture is laid to be rid of links that turn twice. Straight once is enough: more brings a hundredth, and costs double.
    fn tries(&self) -> usize {
        if self.straight { 1 } else { 7 }
    }
}

/// By a word: page, direct or straight.
pub fn how(word: &str) -> How {
    match word {
        "page" => Method::Asking.into(),
        "direct" => Method::Direct.into(),
        "straight" => STRAIGHT,
        _ => panic!("page, direct or straight, not {word}"),
    }
}

struct Row<'a>(std::str::SplitAsciiWhitespace<'a>);
impl Row<'_> {
    fn f(&mut self) -> f64 {
        self.0.next().expect("a number").parse().expect("a number")
    }
    fn n(&mut self) -> usize {
        self.f() as usize
    }
    fn list(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.f()).collect()
    }
}

pub fn read(name: &str) -> (Order, Vec<Case>) {
    let file = format!("{}/tests/orders/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file}: {e}"));
    let mut lines = text.lines();
    let mut r = Row(lines.next().unwrap().split_ascii_whitespace());
    let layers = r.n();
    let rings = r.n();
    let bands_at: Vec<usize> = (0..rings).map(|_| r.n()).collect();
    let boxes = r.n();
    let widths = r.list(boxes);
    let ties = (0..r.n())
        .map(|_| {
            let (id, layer, outer, inner) = (r.n() as u32, r.n(), r.n(), r.n());
            let out = End { half: r.n(), side: r.f() as i32 };
            let into = End { half: r.n(), side: r.f() as i32 };
            let n = r.n();
            Tie { id, layer, outer, inner, out, into, turns: r.list(n).into_iter().map(|v| v as i32).collect(), u: r.list(n + 1) }
        })
        .collect();
    let rings = (0..rings)
        .map(|_| {
            [0; 4].map(|_| {
                (0..r.n())
                    .map(|_| match r.n() {
                        0 => Slot::Box(r.n()),
                        _ => Slot::Tie(r.n()),
                    })
                    .collect()
            })
        })
        .collect();
    let order = Order { layers, bands_at, widths, ties, rings };
    let bands = order.bands_at.last().unwrap() + 1;
    let cases = lines
        .map(|l| {
            let mut r = Row(l.split_ascii_whitespace());
            let (between, part, k0, window) = (r.f() > 0.0, r.f(), r.f(), [r.f(), r.f()]);
            let sizes = r.list(bands);
            let labels = r.list(bands).into_iter().map(|w| (w, 11.0)).collect();
            let layers = (0..layers).map(|_| Layer { size: r.f(), there: r.f() }).collect();
            let weights = r.list(boxes);
            let look = Look {
                line: 6.9,
                gap: 21.0,
                bend: 5.0,
                sizes,
                labels,
                layers,
                owns: weights.clone(),
                weights,
                most: 2.0,
                method: Method::Asking,
                tries: 7,
                straight: false,
            };
            Case { between, part, k0, window, look, k: r.f() }
        })
        .collect();
    (order, cases)
}

impl Case {
    pub fn scale(&self, p: &Picture) -> f64 {
        self.k0.min((self.window[0] / p.rect.w).min(self.window[1] / p.rect.h) * 1.004)
    }
}

/// The same glides in so many frames each: sizes, labels and weights go evenly from the one end to the other.
pub fn finer(cases: &[Case], frames: usize) -> Vec<Case> {
    let ends: Vec<usize> = (0..cases.len()).filter(|&n| !cases[n].between).collect();
    let mut fine: Vec<Case> = vec![];
    for (n, &e) in ends.iter().enumerate() {
        if n > 0 && e > ends[n - 1] + 1 {
            let (a, b) = (&cases[ends[n - 1]].look, &cases[e].look);
            for f in 1..frames {
                let t = f as f64 / frames as f64;
                let mixed = |x: f64, y: f64| x + (y - x) * t;
                let near = &cases[ends[n - 1] + 1];
                let weights: Vec<f64> = a.weights.iter().zip(&b.weights).map(|(x, y)| x * (y / x).powf(t)).collect();
                let look = Look {
                    sizes: a.sizes.iter().zip(&b.sizes).map(|(&x, &y)| mixed(x, y)).collect(),
                    labels: a.labels.iter().zip(&b.labels).map(|(x, y)| (mixed(x.0, y.0), x.1)).collect(),
                    owns: weights.clone(),
                    weights,
                    ..near.look.clone()
                };
                fine.push(Case { part: t, look, ..*near });
            }
        }
        fine.push(Case { look: cases[e].look.clone(), ..cases[e] });
    }
    fine
}

/// How far a box goes on the screen from each frame to the next, less an even share of its whole way. Seen from the picture's middle.
pub fn jumps(order: &Order, fine: &[Case], how: impl Into<How>) -> Vec<f64> {
    let mut all: Vec<(bool, Vec<[f64; 2]>)> = vec![];
    walk(order, fine, how, |c, _, f, _| {
        let r = &f.picture.rect;
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        all.push((
            c.between,
            f.picture.boxes.iter().map(|b| [(b.at.x + b.at.w / 2.0 - x) * f.k, (b.at.y + b.at.h / 2.0 - y) * f.k]).collect(),
        ));
    });
    let furthest =
        |a: usize, b: usize| all[a].1.iter().zip(&all[b].1).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).fold(0.0, f64::max);
    let (mut out, mut last) = (vec![], 0);
    for n in (1..all.len()).filter(|&n| !all[n].0) {
        if n > last + 1 {
            let share = furthest(last, n) / (n - last) as f64;
            out.extend((last + 1..=n).map(|m| furthest(m - 1, m) - share));
        }
        last = n;
    }
    out.sort_by(f64::total_cmp);
    out
}

/// Walks through the cases as the page does: the picture a glide ends in first, then the frames between.
#[derive(Default)]
pub struct Walk {
    /// The places and the least distance of the two end pictures.
    pub from: Option<(Places, f64)>,
    pub to: Option<(Places, f64)>,
    extra: Vec<u32>,
    k: f64,
}
impl Walk {
    /// `ends[n]`: whether the frames before case n lead to it.
    pub fn rest(&self, order: &Order, plan: &Plan, c: &Case, how: How) -> Fit {
        let look = Look { method: how.method, straight: how.straight, tries: how.tries(), ..c.look.clone() };
        ring_fit(order, plan, &look, Start::Fresh, None, |p| c.scale(p), 2.7 / c.k0, 6)
    }
    pub fn between(&self, order: &Order, plan: &Plan, c: &Case, how: How) -> Fit {
        let look = Look {
            method: how.method,
            straight: how.straight,
            tries: std::env::var("TRIES").ok().and_then(|t| t.parse().ok()).unwrap_or(how.tries()),
            ..c.look.clone()
        };
        let ((from, f), (to, g)) = (self.from.as_ref().unwrap(), self.to.as_ref().unwrap());
        if how.straight {
            return ring_between(order, plan, &look, (from, *f), (to, *g), c.part, |p| c.scale(p));
        }
        ring_fit(order, plan, &look, Start::Between(from, to, c.part), Some(&self.extra), |p| c.scale(p), 2.7 / self.k, 2)
    }
    pub fn shown(&mut self, f: &Fit) {
        self.extra = f.picture.extra.clone();
        self.k = f.k;
    }
}

/// Every case with the picture the core makes of it, and how long that took by the given clock.
pub fn walk(order: &Order, cases: &[Case], how: impl Into<How>, mut each: impl FnMut(&Case, &Plan, &Fit, f64)) {
    let how = how.into();
    let shown = |c: &Case| c.look.layers.iter().map(|l| l.there > 0.0).collect::<Vec<_>>();
    let mut w = Walk::default();
    let mut n = 0;
    while n < cases.len() {
        let end = (n..cases.len()).find(|&m| !cases[m].between).expect("a glide ends");
        let plan = order.plan(&shown(&cases[end]), true);
        let clock = std::time::Instant::now();
        let rest = w.rest(order, &plan, &cases[end], how);
        let ms = clock.elapsed().as_secs_f64() * 1e3;
        w.to = Some((rest.picture.places.clone(), rest.floor));
        for c in &cases[n..end] {
            let clock = std::time::Instant::now();
            let f = w.between(order, &plan, c, how);
            let ms = clock.elapsed().as_secs_f64() * 1e3;
            w.shown(&f);
            each(c, &plan, &f, ms);
        }
        each(&cases[end], &plan, &rest, ms);
        w.shown(&rest);
        w.from = w.to.take();
        n = end + 1;
    }
}
