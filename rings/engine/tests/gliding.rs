//! Nothing jumps: at a thousand frames a second no point of a drawn link, no box and no number goes much further from one frame to the next
//! than in the frames beside it. And no rule breaks in any frame, at the rates of a screen and at that one. The last frame and the picture
//! at rest after it are frames like the others.

mod hand;
#[path = "rows/motion.rs"]
mod motion;
mod rows;

use hand::Hand;
use rings::check::{faults, in_order};
use rings::focus::Event;
use rings::frame::Frame;

/// What is seen of a frame, in the pixels of the room.
#[derive(Default)]
struct Sight {
    shape: motion::Shape,
    /// By number its tie, its middle and how high it is.
    numbers: Vec<(usize, [f64; 2], f64)>,
}

fn sight(f: &Frame) -> Sight {
    let on = |q: [f64; 2]| f.on(q);
    let p = &f.picture;
    let numbers = p.paths.iter().zip(f.links.ways.iter().zip(&f.links.bands)).flat_map(|(e, (way, band))| {
        band.texts.iter().map(move |t| {
            let n = band.at.partition_point(|&a| a <= t.at).clamp(1, way.len()) - 1;
            let (s, v) = (&way[n], (t.at - band.at[n]) / (band.at[n + 1] - band.at[n]).max(1e-12));
            let q = match s.arc {
                None => [0, 1].map(|i| s.from[i] + (s.to[i] - s.from[i]) * v),
                Some((m, r, a, turn)) => [m[0] + r * (a + turn * v).cos(), m[1] + r * (a + turn * v).sin()],
            };
            (e.tie, q, t.high)
        })
    });
    Sight {
        numbers: numbers.map(|(t, q, h)| (t, on(q), h * f.k)).collect(),
        shape: motion::Shape {
            ties: p.paths.iter().map(|e| e.tie).collect(),
            // a link thinner than a quarter of a pixel is not seen: its layer has gone or is about to come
            ways: f
                .links
                .ways
                .iter()
                .zip(&p.paths)
                .map(|(w, e)| {
                    if e.wide.iter().copied().fold(0.0, f64::max) * f.k < 0.25 {
                        vec![]
                    } else {
                        motion::points(w, 3.0 / f.k).into_iter().map(on).collect()
                    }
                })
                .collect(),
            boxes: p.boxes.iter().map(|b| f.rect(&b.at)).map(|r| [r.x, r.y, r.x + r.w, r.y + r.h]).collect(),
        },
    }
}

/// How far each number of `b` is from one of the same link in `a`, in place or in height; one out of nothing is as far as it is high.
fn numbers(a: &Sight, b: &Sight) -> f64 {
    let far =
        |x: &(usize, [f64; 2], f64), y: &(usize, [f64; 2], f64)| (x.1[0] - y.1[0]).hypot(x.1[1] - y.1[1]).max((x.2 - y.2).abs());
    b.numbers.iter().map(|n| a.numbers.iter().filter(|m| m.0 == n.0).map(|m| far(m, n)).fold(n.2, f64::min)).fold(0.0, f64::max)
}

#[derive(Default, Debug)]
struct Told {
    frames: usize,
    links: Vec<f64>,
    /// Over the even share; and over the frames before and after as well.
    boxes: (f64, f64),
    numbers: (f64, f64),
    jumps: Vec<f64>,
    worst: String,
    broken: Vec<String>,
}
fn over(v: &[f64]) -> String {
    format!(
        "{:?}, most {:.1}",
        [1.0, 2.0, 5.0, 10.0].map(|px| v.iter().filter(|&&v| v > px).count()),
        v.iter().copied().fold(0.0, f64::max)
    )
}

/// Goes through the frames of one or more glides. The way of a glide is from the frame it began in to the picture it ends in.
fn follow(hand: &Hand, name: &str, frames: &[(Frame, f64, usize)], told: &mut Told) {
    let order = &hand.rows.kept[0].order;
    let sights: Vec<Sight> = frames.iter().map(|f| sight(&f.0)).collect();
    struct Step {
        links: Vec<f64>,
        boxes: Vec<f64>,
        number: f64,
        share: f64,
        whole: (Vec<f64>, Vec<f64>),
        of: (usize, usize),
    }
    let far = |a: usize, b: usize| {
        let (links, boxes) = motion::step(&sights[a].shape, &sights[b].shape);
        (links.into_iter().map(|l| l.0).collect::<Vec<_>>(), boxes)
    };
    let mut begin = 0;
    let mut steps: Vec<Step> = vec![];
    for n in 1..frames.len() {
        if frames[n].2 != frames[n - 1].2 {
            begin = n - 1;
        }
        // where this glide would have led is seen only if it was let go to its end
        let end = (n..frames.len()).take_while(|&m| frames[m].2 == frames[n].2).last().unwrap_or(n);
        let part = frames[n].1 - if n - 1 == begin { 0.0 } else { frames[n - 1].1 };
        let share = if frames[end].1 > 0.0 { (part / frames[end].1).max(0.0) } else { 0.0 };
        let (links, boxes) = far(n - 1, n);
        let whole = match steps.last() {
            Some(s) if s.of == (begin, end) => s.whole.clone(),
            _ => {
                let mut whole = far(begin, end);
                // a link that comes or goes is seen on a part of the way alone: its share is told from the first and the last frame it is seen in
                let seen = |m: usize, t: usize| {
                    sights[m].shape.ties.iter().position(|&u| u == t).is_some_and(|i| !sights[m].shape.ways[i].is_empty())
                };
                let part = |m: usize| if m == begin { 0.0 } else { frames[m].1 };
                let mut spans: std::collections::BTreeMap<(usize, usize), Vec<usize>> = Default::default();
                for t in 0..order.ties.len() {
                    let mut on = (begin..=end).filter(|&m| seen(m, t));
                    if let Some(a) = on.next() {
                        spans.entry((a, on.next_back().unwrap_or(a))).or_default().push(t);
                    }
                }
                whole.0.resize(order.ties.len(), 0.0);
                for ((a, b), ties) in spans.into_iter().filter(|s| s.0 != (begin, end) && part(s.0.1) > part(s.0.0)) {
                    let of = far(a, b).0;
                    for t in ties {
                        whole.0[t] = of.get(t).copied().unwrap_or(0.0) * frames[end].1 / (part(b) - part(a));
                    }
                }
                whole
            }
        };
        let number = numbers(&sights[n - 1], &sights[n]).max(numbers(&sights[n], &sights[n - 1]));
        steps.push(Step { links, boxes, number, share, whole, of: (begin, end) });
        let x = faults(order, &frames[n].0.picture);
        if x.any() || !in_order(&frames[n].0.plan, &frames[n].0.picture) {
            told.broken.push(format!("{name} frame {n}: {}", x.first));
        }
    }
    let at = |v: &[f64], t: usize| v.get(t).copied().unwrap_or(0.0);
    for (n, s) in steps.iter().enumerate() {
        told.frames += 1;
        let beside =
            |of: &dyn Fn(&Step) -> f64| n.checked_sub(1).map_or(0.0, |m| of(&steps[m])).max(steps.get(n + 1).map_or(0.0, of));
        // over its even share; and what is more than in the frames before and after as well
        let (mut over, mut jump, mut worst) = (0.0f64, 0.0f64, 0);
        for (t, &l) in s.links.iter().enumerate() {
            let share = at(&s.whole.0, t) * s.share;
            over = over.max(l - share);
            let j = l - share.max(beside(&|s| at(&s.links, t)));
            if j > jump {
                (jump, worst) = (j, t);
            }
        }
        let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
        if jump > most(&told.jumps) {
            told.worst = format!("{name} frame {} of {:?}, link {worst}, {:.1} px", n + 1, s.of, s.links[worst]);
        }
        if let Some(px) = std::env::var("JUMPS").ok().and_then(|v| v.parse::<f64>().ok()) {
            for (t, &l) in s.links.iter().enumerate() {
                let j = l - (at(&s.whole.0, t) * s.share).max(beside(&|s| at(&s.links, t)));
                if j > px {
                    println!(
                        "  {:.0} ms: {name} frame {} of {:?}, link {t} of layer {}, {j:.1} px",
                        hand.tact,
                        n + 1,
                        s.of,
                        order.ties[t].layer
                    );
                }
            }
        }
        told.links.push(over);
        told.jumps.push(jump);
        for (b, &v) in s.boxes.iter().enumerate() {
            let share = at(&s.whole.1, b) * s.share;
            told.boxes = (told.boxes.0.max(v - share), told.boxes.1.max(v - share.max(beside(&|s| s.boxes[b]))));
        }
        let share = most(&s.whole.0) * s.share;
        let j = s.number - share.max(beside(&|s| s.number));
        if let Some(px) = std::env::var("JUMPS").ok().and_then(|v| v.parse::<f64>().ok()).filter(|&px| j > px) {
            let (a, b) = (&sights[n], &sights[n + 1]);
            for (t, tie) in order.ties.iter().enumerate() {
                let of =
                    |s: &Sight| Sight { numbers: s.numbers.iter().copied().filter(|x| x.0 == t).collect(), ..Default::default() };
                let (x, y) = (of(a), of(b));
                if numbers(&x, &y).max(numbers(&y, &x)) > px {
                    println!(
                        "  number: {name} frame {} link {t} of layer {}, {j:.1} px: {:.1?} | {:.1?}",
                        n + 1,
                        tie.layer,
                        x.numbers,
                        y.numbers
                    );
                }
            }
        }
        told.numbers = (told.numbers.0.max(s.number - share), told.numbers.1.max(j));
    }
}

/// With each frame how far its glide is, and which glide it is.
fn go(hand: &mut Hand, frames: usize, all: &mut Vec<(Frame, f64, usize)>) {
    for _ in 0..frames {
        let glide = |h: &Hand| h.focus.glide.as_ref().map(|g| (g.began, g.long, std::sync::Arc::as_ptr(&g.from)));
        let before = glide(hand);
        let f = hand.next();
        let (after, mut which) = (glide(hand), all.last().map_or(0, |l| l.2));
        if after.is_some() && after != before {
            which += 1;
        }
        all.push((f, hand.focus.part(hand.now), which));
    }
}
fn rest(hand: &mut Hand, all: &mut Vec<(Frame, f64, usize)>) {
    loop {
        go(hand, 1, all);
        if hand.focus.glide.is_none() && hand.focus.wanted().is_none() && hand.focus.wake() == rings::focus::Wake::Never {
            return go(hand, 1, all);
        }
    }
}

/// `real` has the same order as `layers`.
const NAMES: [&str; 3] = ["build", "wide", "layers"];
type Tell<'a> = &'a mut dyn FnMut(&mut Hand, &str, Vec<(Frame, f64, usize)>);

/// Beside each other, since each takes long. No rule may break in any frame.
fn everywhere(what: &str, rates: &[f64], act: impl Fn(&mut Hand, Tell) + Sync) -> Vec<(String, Told)> {
    let told: Vec<(String, Told)> = std::thread::scope(|s| {
        let act = &act;
        // FPS=1000 with JUMPS=2 shows every jump over two pixels of all the glides
        let rates = std::env::var("FPS").ok().and_then(|v| v.parse::<f64>().ok()).map_or(rates.to_vec(), |v| vec![v]);
        let all: Vec<_> = rates
            .into_iter()
            .map(|fps| {
                s.spawn(move || {
                    NAMES
                        .iter()
                        .map(|name| {
                            let (mut hand, mut told) = (Hand::new(name, 1000.0 / fps), Told::default());
                            act(&mut hand, &mut |hand, step, frames| follow(hand, step, &frames, &mut told));
                            (format!("{name} at {fps}"), told)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        all.into_iter().flat_map(|t| t.join().expect("frames are followed")).collect()
    });
    for (name, t) in &told {
        println!(
            "{what}, {name}: {} frames; over 1, 2, 5, 10 px: a link over its even share {}; and over the frames beside it {}; a box {:.1} {:.1}; a number {:.1} {:.1}; {}",
            t.frames,
            over(&t.links),
            over(&t.jumps),
            t.boxes.0,
            t.boxes.1,
            t.numbers.0,
            t.numbers.1,
            t.worst
        );
    }
    for (name, t) in &told {
        assert!(t.broken.is_empty(), "{what}, {name}: {:#?}", &t.broken[..t.broken.len().min(5)]);
    }
    told
}

/// At the rates of a screen what is only fast looks like a jump, so there the rules alone are judged.
const SCREENS: [f64; 2] = [60.0, 144.0];

/// The finer the frames the less a smooth way goes in one, and a jump stays as it is: at a thousand a second what goes further than in the
/// frames beside it is a jump. Wished is none over two pixels. Reached is this: `few` frames of all have a link that jumps over two pixels,
/// and none jumps further than `most`; boxes keep to 1.2 pixels, numbers to `number`.
fn smooth(what: &str, few: usize, most: f64, number: f64, act: impl Fn(&mut Hand, Tell) + Sync) {
    let told = everywhere(what, &[1000.0], act);
    let of = |f: &dyn Fn(&Told) -> f64| told.iter().map(|t| f(&t.1)).fold(0.0, f64::max);
    let jumps: Vec<f64> = told.iter().flat_map(|t| t.1.jumps.iter().copied().filter(|&j| j > 2.0)).collect();
    let (link, boxes, numbers) = (jumps.iter().copied().fold(0.0, f64::max), of(&|t| t.boxes.1), of(&|t| t.numbers.1));
    println!("{what}: {} frames with a link over 2 px, most {link:.2}; a box {boxes:.2}, a number {numbers:.2}", jumps.len());
    assert!(
        jumps.len() <= few && link <= most && boxes <= 1.2 && numbers <= number,
        "{what}: {} frames over 2 px, a link {link:.2}, a box {boxes:.2}, a number {numbers:.2}",
        jumps.len()
    );
}

/// The frame before anything happens belongs to it.
fn start(hand: &mut Hand) -> Vec<(Frame, f64, usize)> {
    let mut all = vec![];
    go(hand, 1, &mut all);
    all
}

fn turn(hand: &mut Hand, tell: Tell, turns: &[f64]) {
    for &by in turns {
        let mut all = start(hand);
        hand.give(Event::Turn(by));
        rest(hand, &mut all);
        tell(hand, &format!("turn {by} to {}", hand.focus.meant.turned), all);
    }
}

fn turn_round(hand: &mut Hand, tell: Tell, turns: &[(f64, f64)]) {
    for &(by, ms) in turns {
        let mut all = start(hand);
        hand.give(Event::Turn(by));
        let half = (ms / hand.tact) as usize;
        go(hand, half, &mut all);
        hand.give(Event::Turn(-by));
        rest(hand, &mut all);
        tell(hand, &format!("turn {by} and back"), all);
    }
}

fn switch(hand: &mut Hand, tell: Tell, layers: &[usize]) {
    for &layer in layers {
        if layer >= hand.rows.layers.len() {
            continue;
        }
        let mut all = start(hand);
        hand.give(Event::Switch(layer));
        rest(hand, &mut all);
        tell(hand, &format!("switch {layer} to {:?}", hand.focus.meant.layers), all);
    }
}

fn hover(hand: &mut Hand, tell: Tell, id: usize, ms: f64) {
    let mut all = start(hand);
    let at = hand.middle(id);
    hand.give(Event::Moved([at[0] + 40.0, at[1] + 40.0]));
    hand.give(Event::Moved(at));
    let some = (ms / hand.tact) as usize;
    go(hand, some, &mut all);
    hand.give(Event::Gone);
    rest(hand, &mut all);
    tell(hand, &format!("over {id} for {ms}"), all);
}

fn wheel(hand: &mut Hand, tell: Tell, id: usize) {
    let mut all = start(hand);
    let at = hand.middle(id);
    for _ in 0..3 {
        hand.give(Event::Wheel { at, by: -100.0 });
        let some = (60.0 / hand.tact) as usize;
        go(hand, some, &mut all);
    }
    rest(hand, &mut all);
    hand.give(Event::AllBack);
    rest(hand, &mut all);
    tell(hand, &format!("wheel over {id}"), all);
}

#[test]
fn as_the_rings_turn() {
    everywhere("turning", &SCREENS, |hand, tell| turn(hand, tell, &[1.0, 1.0, -1.0, 2.0, 1.0, 1.0, 1.0]));
}

#[test]
fn as_a_glide_is_turned_round_half_way() {
    everywhere("turned round", &SCREENS, |hand, tell| turn_round(hand, tell, &[(1.0, 270.0), (1.0, 150.0), (-1.0, 400.0)]));
}

#[test]
fn as_layers_go_and_come() {
    everywhere("layers", &SCREENS, |hand, tell| switch(hand, tell, &[0, 1, 0, 2, 1, 1]));
}

#[test]
fn as_the_pointer_rests_on_boxes_and_leaves_early() {
    everywhere("hover", &SCREENS, |hand, tell| {
        let boxes = hand.rows.kept[0].order.widths.len();
        for id in (0..boxes).step_by(boxes / 5) {
            for ms in [160.0 + 150.0, 160.0 + 900.0] {
                hover(hand, tell, id, ms);
            }
        }
    });
}

#[test]
fn as_the_wheel_rolls_over_a_box() {
    everywhere("wheel over a box", &SCREENS, |hand, tell| {
        let boxes = hand.rows.kept[0].order.widths.len();
        for id in (0..boxes).step_by(boxes / 4) {
            wheel(hand, tell, id);
        }
    });
}

// The glides with the worst jumps there were, among all of the above.
#[test]
fn smooth_as_the_rings_turn() {
    smooth("turning finely", 3, 4.1, 2.1, |hand, tell| turn(hand, tell, &[1.0, 1.0, -1.0, 2.0]));
}

#[test]
fn smooth_as_layers_go_and_come() {
    smooth("layers finely", 16, 3.4, 3.4, |hand, tell| switch(hand, tell, &[0, 1, 0, 2, 1, 1]));
}

#[test]
fn smooth_as_a_box_is_looked_at() {
    smooth("a box finely", 7, 5.0, 2.9, |hand, tell| {
        hover(hand, tell, 10, 160.0 + 150.0);
        if hand.rows.kept[0].order.widths.len() > 48 {
            wheel(hand, tell, 48);
        }
    });
}
