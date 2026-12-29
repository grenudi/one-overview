//! How far things go on the screen from one frame to the next, asked of what is drawn: the bent links, the boxes.

use rings::calm::Seg;

/// What is seen of a picture, in pixels from the middle of the window: each link's bent way as close points, each box's four sides.
#[derive(Clone, Default)]
pub struct Shape {
    pub ties: Vec<usize>,
    pub ways: Vec<Vec<[f64; 2]>>,
    pub boxes: Vec<[f64; 4]>,
}

pub fn points(way: &[Seg], step: f64) -> Vec<[f64; 2]> {
    let mut out = vec![way[0].from];
    for s in way {
        match s.arc {
            None => out.push(s.to),
            Some((m, r, a0, f)) => {
                let n = (f.abs() * r / step).ceil().max(1.0);
                out.extend((1..=n as usize).map(|i| a0 + f * i as f64 / n).map(|a| [m[0] + r * a.cos(), m[1] + r * a.sin()]));
            }
        }
    }
    out
}

fn away(q: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
    let l = u[0] * u[0] + u[1] * u[1];
    let t = if l > 0.0 { ((v[0] * u[0] + v[1] * u[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
    (v[0] - u[0] * t).hypot(v[1] - u[1] * t)
}
/// The furthest any point of a (points closer than 6 px) is from the line b.
fn off(a: &[[f64; 2]], b: &[[f64; 2]]) -> (f64, [f64; 2]) {
    let mut most = (0.0, [0.0; 2]);
    let mut near = 0;
    let mut ask = |q: [f64; 2]| {
        let mut least = f64::INFINITY;
        // from where the last one was nearest, both ways: what is far enough away cannot be nearer than what is known
        for (n, s) in b.windows(2).enumerate().skip(near).chain(b.windows(2).enumerate().take(near)) {
            let d = away(q, s[0], s[1]);
            if d < least {
                (least, near) = (d, n);
                if d < most.0 {
                    return;
                }
            }
        }
        if least > most.0 {
            most = (least, q);
        }
    };
    for s in a.windows(2) {
        let n = ((s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1]) / 6.0).ceil().max(1.0);
        (0..n as usize).for_each(|i| ask([0, 1].map(|c| s[0][c] + (s[1][c] - s[0][c]) * i as f64 / n)));
    }
    ask(a[a.len() - 1]);
    most
}

/// For each link and each box how far it goes between two frames, and where that is.
pub fn step(a: &Shape, b: &Shape) -> (Vec<(f64, [f64; 2])>, Vec<f64>) {
    let far = |x: (f64, [f64; 2]), y: (f64, [f64; 2])| if x.0 > y.0 { x } else { y };
    let mut links = vec![(0.0, [0.0; 2]); 0];
    for (n, t) in a.ties.iter().enumerate() {
        if links.len() <= *t {
            links.resize(*t + 1, (0.0, [0.0; 2]));
        }
        if let Some(m) = b.ties.iter().position(|u| u == t).filter(|&m| !a.ways[n].is_empty() && !b.ways[m].is_empty()) {
            links[*t] = far(off(&a.ways[n], &b.ways[m]), off(&b.ways[m], &a.ways[n]));
        }
    }
    (links, a.boxes.iter().zip(&b.boxes).map(|(a, b)| (0..4).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max)).collect())
}
