//! What the reader's hand does, as the page does it: told as events at moments, read off the state and off what is drawn.

mod hand;
mod rows;

use hand::{Hand, ROOM};
use rings::focus::{Event, NOTCH, REST, Wake};
use rings::scene::scene;

fn hand() -> Hand {
    Hand::new("layers", 1000.0 / 60.0)
}
fn wheel(h: &mut Hand, at: [f64; 2], by: f64) {
    h.give(Event::Wheel { at, by });
}
/// The smallest and the largest box, as drawn.
fn ends(h: &Hand) -> (usize, usize) {
    let boxes = &h.focus.seen.as_ref().unwrap().boxes;
    let by = |a: &usize, b: &usize| boxes[*a].h.total_cmp(&boxes[*b].h);
    ((0..boxes.len()).min_by(by).unwrap(), (0..boxes.len()).max_by(by).unwrap())
}
fn near(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() <= by
}
/// The pointer comes to a box from beside it and rests there.
fn over(h: &mut Hand, id: usize) -> [f64; 2] {
    let at = h.middle(id);
    h.give(Event::Moved([at[0] + 40.0, at[1] + 40.0]));
    h.give(Event::Moved(at));
    at
}

#[test]
fn a_notch_beside_the_boxes_turns_the_ring_sizes_by_one() {
    let mut h = hand();
    let at = h.free();
    wheel(&mut h, at, 100.0);
    h.rest();
    assert_eq!(h.focus.meant.turned, 1.0);
    h.now += 400.0;
    wheel(&mut h, at, -100.0);
    h.rest();
    assert_eq!(h.focus.meant.turned, 0.0);
    assert!(h.focus.meant.own.is_empty() && h.focus.meant.lent.is_none());
}

#[test]
fn fine_steps_of_a_trackpad_are_gathered_and_a_rest_forgets_them() {
    let mut h = hand();
    let at = h.free();
    for n in 1..=4 {
        wheel(&mut h, at, 10.0);
        h.next();
        assert_eq!(h.focus.meant.turned, 0.0, "after {n} steps of ten");
    }
    wheel(&mut h, at, 10.0);
    assert_eq!(h.focus.meant.turned, 1.0);
    h.rest();
    for _ in 0..4 {
        h.now += 300.0;
        wheel(&mut h, at, 20.0);
    }
    assert_eq!(h.focus.meant.turned, 1.0, "what lies apart is not one roll");
}

#[test]
fn a_turn_all_the_way_round_is_the_same_picture() {
    let mut h = hand();
    let before: Vec<f64> = h.focus.seen.as_ref().unwrap().boxes.iter().map(|b| b.h).collect();
    for _ in 0..h.focus.end.as_ref().unwrap().picture.bands.len() {
        h.give(Event::Turn(1.0));
        h.rest();
    }
    let after = &h.focus.seen.as_ref().unwrap().boxes;
    assert!(before.iter().zip(after).all(|(a, b)| near(*a, b.h, 0.01)));
}

#[test]
fn the_wheel_over_a_box_grows_it_alone_and_where_it_stands() {
    let mut h = hand();
    let (_, id) = ends(&h);
    let (at, high) = (h.middle(id), h.focus.seen.as_ref().unwrap().boxes[id].h);
    let from = h.focus.meant.own_of(id);
    wheel(&mut h, at, -100.0);
    for f in h.rest() {
        let b = f.seen().boxes[id];
        assert!(
            near(b.x + b.w / 2.0, at[0], 0.5) && near(b.y + b.h / 2.0, at[1], 0.5),
            "the point under the pointer went from {at:?} to {b:?}"
        );
    }
    assert!(h.focus.meant.own.len() == 1 && near(h.focus.meant.own_of(id), from * NOTCH, 1e-9));
    assert_eq!(h.focus.meant.turned, 0.0);
    assert!(h.focus.seen.as_ref().unwrap().boxes[id].h > high);
    h.now += 400.0;
    wheel(&mut h, at, 100.0);
    h.rest();
    assert!(h.focus.meant.own.is_empty(), "a notch back and it is automatic again");
}

#[test]
fn a_roll_stays_with_what_it_began_over() {
    let mut h = hand();
    let (_, id) = ends(&h);
    let at = h.middle(id);
    for _ in 0..12 {
        wheel(&mut h, at, 100.0);
        h.wait(50.0);
    }
    assert_eq!(h.focus.meant.turned, 0.0, "the box has shrunk away from the pointer, the rings do not turn");
    assert!(h.focus.meant.own_of(id) < 1.0);
}

#[test]
fn a_click_on_a_size_gives_it_back() {
    let mut h = hand();
    let (_, id) = ends(&h);
    let at = h.middle(id);
    wheel(&mut h, at, -100.0);
    h.rest();
    let r = h.focus.seen.as_ref().unwrap().says[id].expect("a box with its own size says so");
    let on = [r.x + r.w / 2.0, r.y + r.h / 2.0];
    h.give(Event::Pressed(on));
    h.give(Event::Released(on));
    h.rest();
    assert!(h.focus.meant.own.is_empty() && h.focus.seen.as_ref().unwrap().says.iter().all(Option::is_none));
}

#[test]
fn all_go_back_at_once() {
    let mut h = hand();
    for id in [0, 5, 9] {
        let at = h.middle(id);
        h.now += 400.0;
        wheel(&mut h, at, -100.0);
        h.rest();
    }
    assert_eq!(h.focus.meant.own.len(), 3);
    h.give(Event::AllBack);
    h.rest();
    assert!(h.focus.meant.own.is_empty());
    assert_eq!(h.focus.seen.as_ref().unwrap().drawn.lean, [0.0; 2], "and the picture is in the middle again");
}

#[test]
fn a_box_under_the_resting_pointer_borrows_the_largest_size_and_gives_it_back() {
    let mut h = hand();
    let id = ends(&h).0;
    let boxes = h.focus.seen.as_ref().unwrap().boxes.clone();
    over(&mut h, id);
    h.wait(REST - 40.0);
    assert_eq!(h.focus.meant.lent, None, "not before it rests");
    h.wait(800.0);
    assert_eq!(h.focus.meant.lent, Some(id));
    let now = h.focus.seen.as_ref().unwrap().boxes.clone();
    assert!(now[id].h > boxes[id].h * 2.0);
    let e = h.focus.end.as_ref().unwrap();
    let sizes = rings::sizes::bands(e.picture.bands.len(), 0.0);
    let largest = sizes.iter().copied().fold(0.0, f64::max);
    assert!(near(e.weights[id] * sizes[e.band_of(id)], largest, 1e-9), "as large as if its ring were the largest");
    assert!(h.focus.meant.own.is_empty(), "borrowed, not its own");
    h.give(Event::Gone);
    h.rest();
    assert_eq!(h.focus.meant.lent, None);
    let after = &h.focus.seen.as_ref().unwrap().boxes;
    for (a, b) in boxes.iter().zip(after) {
        assert!(near(a.x, b.x, 0.01) && near(a.y, b.y, 0.01) && near(a.h, b.h, 0.01), "everything is where it was: {a:?} {b:?}");
    }
}

#[test]
fn a_pointer_passing_over_borrows_nothing() {
    let mut h = hand();
    for x in 0..60 {
        h.give(Event::Moved([x as f64 * 25.0, ROOM[1] / 2.0]));
        h.next();
        assert_eq!(h.focus.meant.lent, None);
    }
}

#[test]
fn what_slides_under_a_resting_pointer_never_takes_over() {
    let mut h = hand();
    let at = h.middle(ends(&h).0);
    h.give(Event::Moved(at));
    for _ in 0..6 {
        h.give(Event::Turn(1.0));
        h.rest();
        h.wait(600.0);
        assert_eq!(h.focus.meant.lent, None);
    }
}

#[test]
fn hovering_can_be_put_off() {
    let mut h = hand();
    let id = ends(&h).0;
    over(&mut h, id);
    h.wait(700.0);
    h.give(Event::Hovers(false));
    h.rest();
    assert_eq!(h.focus.meant.lent, None);
    over(&mut h, id);
    h.wait(700.0);
    assert_eq!(h.focus.meant.lent, None);
}

#[test]
fn the_wheel_makes_a_borrowed_size_its_own() {
    let mut h = hand();
    let id = ends(&h).0;
    let at = over(&mut h, id);
    h.wait(800.0);
    let high = h.focus.seen.as_ref().unwrap().boxes[id].h;
    wheel(&mut h, at, 100.0);
    h.rest();
    let now = h.focus.seen.as_ref().unwrap().boxes[id].h;
    assert!(h.focus.meant.lent.is_none() && h.focus.meant.own_of(id) > 1.0);
    assert!(now < high && now > high / NOTCH / 1.15, "a notch smaller than it was seen: {high} to {now}");
}

#[test]
fn a_click_on_a_box_makes_its_ring_the_largest() {
    let mut h = hand();
    let id = ends(&h).0;
    let at = h.middle(id);
    h.give(Event::Pressed(at));
    h.give(Event::Released(at));
    h.rest();
    assert_eq!(h.focus.told, Some(id));
    let e = h.focus.end.as_ref().unwrap();
    let sizes = rings::sizes::bands(e.picture.bands.len(), h.focus.meant.turned);
    assert!(sizes.iter().all(|&s| s <= sizes[e.band_of(id)]));
    let at = h.middle(id);
    h.give(Event::Pressed(at));
    h.give(Event::Released(at));
    assert_eq!(h.focus.told, None);
}

#[test]
fn a_layer_goes_off_from_the_front_and_comes_back_to_it() {
    let mut h = hand();
    let there = |h: &Hand| (0..h.rows.layers.len()).map(|l| h.focus.meant.layers.behind(l)).collect::<Vec<_>>();
    assert_eq!(there(&h), [Some(0), Some(1), Some(2)]);
    h.give(Event::Switch(0));
    h.rest();
    assert_eq!(there(&h), [None, Some(0), Some(1)]);
    let s = h.last.clone().unwrap();
    assert!(scene(&h.rows, &s, None, None, [0.0; 2], 1.0).links.iter().all(|l| l.layer != 0), "its links are gone");
    h.give(Event::Switch(2));
    h.give(Event::Switch(2));
    h.rest();
    assert_eq!(there(&h), [None, Some(0), None]);
    h.give(Event::Switch(1));
    assert_eq!(there(&h), [None, Some(0), None], "the last one stays");
    h.give(Event::Switch(0));
    h.rest();
    assert_eq!(there(&h), [Some(0), Some(1), None]);
}

#[test]
fn the_picture_follows_the_window_and_keeps_what_was_meant() {
    let mut h = hand();
    let id = ends(&h).1;
    let at = h.middle(id);
    wheel(&mut h, at, -100.0);
    h.rest();
    h.give(Event::Turn(1.0));
    h.rest();
    h.give(Event::Switch(1));
    h.rest();
    let meant = h.focus.meant.clone();
    for room in [[1000.0, 600.0], [700.0, 900.0], [2400.0, 1300.0]] {
        h.give(Event::Room(room));
        h.rest();
        let now = &h.focus.meant;
        assert!(now.turned == meant.turned && now.own == meant.own && now.layers == meant.layers);
        let inside = |b: &rings::place::Rect| b.x > -0.5 && b.y > -0.5 && b.x + b.w < room[0] + 0.5 && b.y + b.h < room[1] + 0.5;
        assert!(h.focus.seen.as_ref().unwrap().boxes.iter().all(inside), "all in a room of {room:?}");
    }
}

#[test]
fn no_frame_waits_for_an_end_picture() {
    let mut h = hand();
    h.late = 120.0;
    h.give(Event::Turn(1.0));
    let moved = |h: &mut Hand| {
        let before = h.focus.seen.as_ref().unwrap().drawn.turned;
        h.next();
        (h.focus.seen.as_ref().unwrap().drawn.turned - before).abs() > 1e-6
    };
    assert!(!moved(&mut h), "it waits where it stands");
    h.rest();
    h.give(Event::Turn(1.0));
    h.wait(200.0);
    h.give(Event::Turn(1.0));
    for _ in 0..3 {
        assert!(moved(&mut h), "the glide on its way goes on while the next is worked out");
    }
    h.rest();
    assert_eq!(h.focus.seen.as_ref().unwrap().drawn.turned, h.focus.meant.turned);
}

#[test]
fn at_rest_nothing_wakes_it() {
    let mut h = hand();
    let id = ends(&h).0;
    over(&mut h, id);
    h.wait(900.0);
    h.give(Event::Gone);
    h.rest();
    assert_eq!(h.focus.wake(), Wake::Never);
}

#[test]
fn the_scene_shows_each_box_each_link_and_only_words_that_can_be_read() {
    let mut h = hand();
    h.rest();
    let f = h.last.clone().unwrap();
    let s = scene(&h.rows, &f, None, None, [0.0; 2], 1.0);
    assert_eq!(s.links.len(), h.rows.kept[0].order.ties.len());
    let layers = h.focus.meant.layers.at();
    assert!(layers[0].dim == 1.0 && layers[1].dim < 1.0, "a layer behind is paler");
    assert!(s.links.iter().all(|l| !l.pieces.is_empty() && l.there == layers[l.layer].dim && !l.lit));
    assert!(
        s.under.words.len() > 10 && s.under.words.iter().all(|w| w.high >= 4.99 && !w.text.is_empty()),
        "a name or a layer's word is there only where it can be read"
    );
    assert!(
        !s.over.words.is_empty() && s.over.words.iter().all(|w| w.text.ends_with('%')),
        "over the links are the sizes of the rings, small ones too, as on the page"
    );
    let twice = scene(&h.rows, &f, None, None, [0.0; 2], 2.0);
    let first = |s: &rings::scene::Scene| s.under.blocks[0].at;
    assert!(near(first(&twice).w, first(&s).w * 2.0, 1e-6), "twice the pixels is twice the picture");
    let ties = &h.rows.kept[0].order.ties;
    let id = ties[0].inner;
    let lit = scene(&h.rows, &f, None, Some(id), [0.0; 2], 1.0);
    let on = |t: usize| lit.links.iter().any(|l| l.tie == t && l.lit);
    let stands = |b: usize| b == id || (0..ties.len()).any(|t| ties[t].outer == b && on(t));
    assert!(
        lit.links.iter().all(|l| l.lit == stands(ties[l.tie].inner)),
        "all that stands on the picked box is lit, straight or through others"
    );
    assert!(lit.links.iter().all(|l| l.lit || l.there < 0.2) && lit.links.iter().any(|l| !l.lit), "the rest is quiet");
}
