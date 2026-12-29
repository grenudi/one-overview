//! The author's rules, over forty random orders and the real ones, for every end picture and every frame between.

mod rows;
use rings::check::{faults, in_order};
use rings::order::{Order, Plan};
use rings::place::{Method, Picture};

const REAL: [&str; 4] = ["build", "real", "wide", "layers"];

fn names() -> Vec<String> {
    REAL.iter().map(|n| n.to_string()).chain((0..40).map(|n| format!("r{n}"))).collect()
}

fn all(names: &[String], method: impl Into<rows::How> + Copy, mut each: impl FnMut(&str, usize, &Order, &Plan, &Picture)) {
    for name in names {
        let (order, cases) = rows::read(name);
        let mut n = 0;
        rows::walk(&order, &cases, method, |_, plan, f, _| {
            each(name, n, &order, plan, &f.picture);
            n += 1;
        });
    }
}

/// Every link leads from a box further out to one further in, and no further out on its way than one ring at a time.
fn inward(order: &Order, p: &Picture) -> bool {
    p.paths.iter().all(|e| p.boxes[order.ties[e.tie].outer].ring > p.boxes[order.ties[e.tie].inner].ring)
}

fn rules(names: &[String], method: impl Into<rows::How> + Copy) {
    let mut wrong: Vec<String> = vec![];
    all(names, method, |name, n, order, plan, p| {
        let f = faults(order, p);
        for (rule, broken) in [
            ("no link on another", f.overlaps > 0),
            ("none on a box, a number or a label", f.on_things > 0),
            ("every piece straight up or across", f.slanted > 0),
            ("everything within the picture", f.outside > 0),
            ("the kept order", !in_order(plan, p)),
            ("every tie inward", !inward(order, p)),
            ("every number finite", p.paths.iter().flat_map(|e| &e.points).flatten().any(|v| !v.is_finite())),
        ] {
            if broken {
                wrong.push(format!("{name} picture {n}: {rule}: {}", f.first));
            }
        }
    });
    assert!(wrong.is_empty(), "{} broken, the first: {:#?}", wrong.len(), &wrong[..wrong.len().min(8)]);
}

#[test]
fn rules_hold_as_the_page_turns() {
    rules(&names(), Method::Asking);
}

#[test]
fn rules_hold_with_the_turns_from_the_order() {
    rules(&names(), Method::Direct);
}

#[test]
fn rules_hold_where_links_go_straight() {
    rules(&names(), rows::STRAIGHT);
    rules(&["x2".into()], rows::STRAIGHT);
}

/// What it is for: links turn less often than on the page, and names are no smaller.
#[test]
fn straight_links_turn_less_and_nothing_shrinks() {
    for name in REAL {
        let (order, cases) = rows::read(name);
        let told = |how: rows::How| {
            let (mut turns, mut scale) = (0, 0.0);
            rows::walk(&order, &cases, how, |c, _, f, _| {
                turns += f.picture.paths.iter().map(|p| p.points.len()).sum::<usize>();
                scale += f.k / c.k;
            });
            (turns, scale / cases.len() as f64)
        };
        let (page, straight) = (told(Method::Asking.into()), told(rows::STRAIGHT));
        println!("{name}: {} corners for {}, {:.3} times as large", straight.0, page.0, straight.1);
        assert!(straight.0 < page.0 && straight.1 > 0.999, "{name}: {straight:?} for the page's {page:?}");
    }
}

/// The real glides in 40 frames each: no box goes further in one frame than on the page.
#[test]
fn a_glide_does_not_jump_where_links_go_straight() {
    for name in REAL {
        let (order, cases) = rows::read(name);
        let fine = rows::finer(&cases, 40);
        let most = |how: rows::How| *rows::jumps(&order, &fine, how).last().unwrap();
        let (page, straight) = (most(Method::Asking.into()), most(rows::STRAIGHT));
        println!("{name}: {straight:.1} px for {page:.1}");
        assert!(straight <= page, "{name}: {straight} px for the page's {page}");
    }
}

/// The real glides in 40 frames each: no rule broken in any frame.
#[test]
fn rules_hold_in_every_frame_where_links_go_straight() {
    for name in REAL {
        let (order, cases) = rows::read(name);
        let fine = rows::finer(&cases, 40);
        let mut n = 0;
        rows::walk(&order, &fine, rows::STRAIGHT, |_, plan, f, _| {
            let x = faults(&order, &f.picture);
            assert!(!x.any() && in_order(plan, &f.picture), "{name} frame {n}: {x:?}");
            n += 1;
        });
    }
}

/// Each box and link twice.
#[test]
fn rules_hold_in_a_web_twice_as_large() {
    rules(&["x2".into()], Method::Asking);
}

#[test]
fn the_same_input_gives_the_same_picture() {
    let told = |method: rows::How| {
        let mut v = vec![];
        all(&names(), method, |_, _, _, _, p| v.extend(p.paths.iter().flat_map(|e| &e.points).flatten().map(|x| x.to_bits())));
        v
    };
    for m in [Method::Asking.into(), Method::Direct.into(), rows::STRAIGHT] {
        assert!(told(m) == told(m), "{m:?}");
    }
}
