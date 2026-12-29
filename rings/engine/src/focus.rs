//! What the reader's hand does: `(state, event, moment) -> state`. The state knows what is meant, the glide on its way there, and what was
//! drawn last. It never works a picture out: `wanted` says which end picture it waits for, and `Event::Came` brings it. Until then what moves
//! goes on, so no frame waits.
//!
//! All places are pixels in the room for the picture, all moments milliseconds.

use crate::end::{End, Meant, shown, top, weight};
use crate::marks::Mark;
use crate::order::Plan;
use crate::place::{Places, Rect};
use crate::rows::Rows;
use crate::sizes::{self, LayerAt, Layers};
use std::sync::Arc;

/// One notch of the wheel over a box makes it so much larger.
pub const NOTCH: f64 = 1.25;
pub const LEAST: f64 = 0.25;
/// So many ms within so many pixels is resting.
pub const REST: f64 = 160.0;
const STEADY: f64 = 10.0;
/// At the latest after this a box that was left goes back.
const LONGEST: f64 = 1000.0;
/// After any change of the picture the pointer must move so far before another box is meant: what slides under a resting one never takes over.
const MOVED: f64 = 8.0;
const LEND: f64 = 320.0;
const BACK: f64 = 360.0;
/// A roll of the wheel belongs to what it began over until the wheel rests so long or the pointer moves so far.
const ROLL: f64 = 250.0;
const ROLL_FAR: f64 = 12.0;

#[derive(Clone, Debug)]
pub enum Event {
    Moved([f64; 2]),
    /// The pointer left the picture.
    Gone,
    /// A hundred is one notch; below nothing is away from the reader's body, which makes larger.
    Wheel {
        at: [f64; 2],
        by: f64,
    },
    Pressed([f64; 2]),
    Released([f64; 2]),
    /// The largest size goes so many rings outwards.
    Turn(f64),
    /// A layer comes to the front; the one in front goes off.
    Switch(usize),
    AllBack,
    Hovers(bool),
    Room([f64; 2]),
    Came(Arc<End>),
    Shown(Seen),
    /// Nothing but the time.
    Tick,
}

/// The values of a frame, from which the next glide can set out.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub turned: f64,
    pub layers: Vec<LayerAt>,
    pub weights: Vec<f64>,
    pub owns: Vec<f64>,
    pub places: Arc<Places>,
    pub floor: f64,
    pub common: f64,
    /// How far the picture stands from the middle of the room.
    pub lean: [f64; 2],
    /// By tie, where its numbers wish to be.
    pub marks: Arc<Vec<Vec<Mark>>>,
}

/// Where the hand can reach things.
#[derive(Clone, Debug)]
pub struct Seen {
    pub kept: usize,
    pub room: [f64; 2],
    pub at: f64,
    pub drawn: Arc<Drawn>,
    pub boxes: Vec<Rect>,
    /// The small field with a box's own size, where it says one.
    pub says: Vec<Option<Rect>>,
}

/// A point of a box that stays where it is on the screen while the box grows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub id: usize,
    pub part: [f64; 2],
    pub at: [f64; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lean {
    Stays,
    Holds(Hold),
    /// To this place with the glide, where it stays or is held.
    Goes([f64; 2], Option<Hold>),
}

#[derive(Clone)]
pub struct Glide {
    pub from: Arc<Drawn>,
    /// All links that are there at the one end or the other.
    pub plan: Arc<Plan>,
    pub began: f64,
    pub long: f64,
    pub gentle: bool,
    /// Rings or layers change, not only a box.
    pub wide: bool,
}

#[derive(Clone, Copy, Default)]
struct Coming {
    long: f64,
    gentle: bool,
    wide: bool,
}
#[derive(Clone, Copy)]
struct Wait {
    id: usize,
    at: [f64; 2],
    due: f64,
}
#[derive(Clone, Copy)]
struct Leave {
    since: f64,
    at: [f64; 2],
    due: f64,
}
/// What goes with a borrowed size: where the picture stood before, and where the box did.
#[derive(Clone, Copy)]
struct Loan {
    hold: Option<Hold>,
    lean: [f64; 2],
    was: Option<Rect>,
    near: f64,
}
#[derive(Clone, Copy)]
struct Roll {
    id: Option<usize>,
    at: [f64; 2],
    last: f64,
}
#[derive(Clone, Copy)]
struct Held {
    id: usize,
    from: [f64; 2],
    moved: bool,
}

#[derive(Clone)]
pub struct Focus {
    pub meant: Meant,
    /// The picture that is shown, or that the glide goes to.
    pub end: Option<Arc<End>>,
    pub glide: Option<Glide>,
    pub seen: Option<Seen>,
    pub leaning: Lean,
    next_lean: Option<Lean>,
    coming: Coming,
    /// The box under the pointer, and the one that is picked.
    pub aim: Option<usize>,
    pub told: Option<usize>,
    /// Without motion every glide is at its end at once.
    pub still: bool,
    pub hovers: bool,
    pointer: Option<[f64; 2]>,
    waiting: Option<Wait>,
    leaving: Option<Leave>,
    /// A box that shall not borrow until the pointer has left it.
    spent: Option<usize>,
    calm_at: Option<[f64; 2]>,
    rolling: f64,
    loan: Option<Loan>,
    roll: Option<Roll>,
    rolled: f64,
    held: Option<Held>,
}

/// When the state wants to be asked again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wake {
    Now,
    At(f64),
    Never,
}

fn far(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn away(r: &Rect, p: [f64; 2]) -> f64 {
    (r.x - p[0]).max(0.0).max(p[0] - r.x - r.w).hypot((r.y - p[1]).max(0.0).max(p[1] - r.y - r.h))
}

impl Focus {
    pub fn new(rows: &Rows, room: [f64; 2]) -> Focus {
        Focus {
            meant: Meant {
                kept: rows.for_width(room[0]),
                room,
                turned: 0.0,
                own: vec![],
                lent: None,
                layers: Layers::new(rows.layers.len()),
            },
            end: None,
            glide: None,
            seen: None,
            leaning: Lean::Stays,
            next_lean: None,
            coming: Coming::default(),
            aim: None,
            told: None,
            still: false,
            hovers: true,
            pointer: None,
            waiting: None,
            leaving: None,
            spent: None,
            calm_at: None,
            rolling: -1e9,
            loan: None,
            roll: None,
            rolled: 0.0,
            held: None,
        }
    }

    /// The end picture that is not there yet.
    pub fn wanted(&self) -> Option<&Meant> {
        self.end.as_ref().is_none_or(|e| e.meant != self.meant).then_some(&self.meant)
    }

    pub fn wake(&self) -> Wake {
        if self.glide.is_some() {
            return Wake::Now;
        }
        match self.waiting.map(|w| w.due).into_iter().chain(self.leaving.map(|l| l.due)).reduce(f64::min) {
            Some(t) => Wake::At(t),
            None => Wake::Never,
        }
    }

    /// How far the glide is, 0 to 1, as time and as the eye sees it.
    pub fn part(&self, now: f64) -> f64 {
        let Some(g) = &self.glide else { return 1.0 };
        let k = ((now - g.began) / g.long).clamp(0.0, 1.0);
        if g.gentle { k * k * (3.0 - 2.0 * k) } else { k * (2.0 - k) }
    }

    pub fn step(mut self, rows: &Rows, event: Event, now: f64) -> Focus {
        match event {
            Event::Moved(at) => self.moved(at, now),
            Event::Gone => {
                self.aim = None;
                if self.held.is_none() {
                    if let Some(at) = self.pointer {
                        self.follow(at, true, now);
                    }
                    self.pointer = None;
                }
            }
            Event::Wheel { at, by } => self.wheel(at, by, now),
            Event::Pressed(at) => self.pressed(at),
            Event::Released(_) => self.released(),
            Event::Turn(by) => self.turn(self.meant.turned - by),
            Event::Switch(layer) => {
                self.meant.layers = self.meant.layers.switched(layer);
                self.lean_to(Lean::Stays);
                self.set_off(450.0, true, true);
            }
            Event::AllBack => {
                let ids: Vec<usize> = self.meant.own.iter().map(|o| o.0).collect();
                self.back(&ids);
            }
            Event::Hovers(on) => {
                self.hovers = on;
                self.settle_hand();
                if !on {
                    self.give_back();
                }
            }
            Event::Room(room) => {
                let kept = rows.for_width(room[0]);
                if kept != self.meant.kept {
                    let (layers, still, hovers) = (self.meant.layers.clone(), self.still, self.hovers);
                    let old = (self.end.take(), self.seen.take());
                    self = Focus { still, hovers, end: old.0, seen: old.1, ..Focus::new(rows, room) };
                    self.meant.layers = layers;
                }
                self.meant.room = room;
                self.lean_to(Lean::Stays);
            }
            Event::Came(end) => self.came(rows, end, now),
            Event::Shown(seen) => self.seen = Some(seen),
            Event::Tick => {}
        }
        if self.glide.as_ref().is_some_and(|g| now >= g.began + g.long) {
            self.glide = None;
            self.arrived();
            if self.held.is_none() && now - self.rolling > ROLL {
                self.aim = self.pointer.and_then(|p| self.meant_box(p));
            }
        }
        // nothing to wait for, only the picture's place changes
        if self.next_lean.is_some() && self.wanted().is_none() {
            let end = self.end.clone().expect("nothing is wanted");
            self.came(rows, end, now);
        }
        if self.waiting.is_some_and(|w| now >= w.due) {
            self.rested(now);
        }
        if self.leaving.is_some_and(|l| now >= l.due) {
            self.left(now);
        }
        self
    }

    // --- glides ---

    fn set_off(&mut self, long: f64, gentle: bool, wide: bool) {
        let c = &mut self.coming;
        *c = Coming { long: c.long.max(long), gentle: c.gentle || gentle, wide: c.wide || wide };
    }
    fn lean_to(&mut self, lean: Lean) {
        if let Lean::Goes(..) = lean {
            self.next_lean = Some(lean);
        } else {
            (self.leaning, self.next_lean) = (lean, None);
        }
    }
    /// Without a hold it goes on standing exactly there, not where the last frame of the glide had it.
    fn arrived(&mut self) {
        if let Lean::Goes(_, Some(hold)) = self.leaning {
            self.leaning = Lean::Holds(hold);
        }
    }

    fn came(&mut self, rows: &Rows, end: Arc<End>, now: f64) {
        if let Some(l) = self.next_lean.take() {
            self.leaning = l;
        }
        let coming = self.coming;
        if end.meant == self.meant {
            self.coming = Coming::default();
        }
        let from = self.seen.as_ref().filter(|s| s.kept == end.meant.kept && s.room == end.meant.room && !self.still);
        self.glide = from.map(|s| {
            let left = self.glide.as_ref().map_or(0.0, |g| g.began + g.long - now);
            let (a, b) = (shown(&s.drawn.layers), shown(&end.layers));
            let plan = if a.iter().zip(&b).all(|(a, b)| b >= a) {
                end.plan.clone()
            } else {
                Arc::new(rows.kept[s.kept].order.plan(&a.iter().zip(&b).map(|(a, b)| *a || *b).collect::<Vec<_>>(), true))
            };
            Glide {
                from: s.drawn.clone(),
                plan,
                began: if self.glide.is_some() { s.at } else { now },
                long: coming.long.max(left).max(1.0),
                gentle: coming.gentle,
                wide: coming.wide,
            }
        });
        if self.glide.is_none() {
            self.arrived();
        }
        self.end = Some(end);
    }

    // --- what the reader means ---

    fn ring_size(&self, id: usize) -> f64 {
        let e = self.end.as_ref().expect("something is drawn");
        sizes::bands(e.picture.bands.len(), self.meant.turned)[e.band_of(id)]
    }
    fn most(&self) -> f64 {
        self.end.as_ref().map_or(2.0, |e| e.most)
    }
    fn own_of(&self, id: usize) -> f64 {
        self.meant.own_of(id).min(top(self.most(), self.ring_size(id)))
    }
    fn seen_of(&self, id: usize) -> f64 {
        weight(&self.meant, id, self.most(), self.ring_size(id)).0
    }

    fn turn(&mut self, to: f64) {
        self.set_off(450.0 + 90.0 * (to - self.seen.as_ref().map_or(to, |s| s.drawn.turned)).abs().min(4.0), true, true);
        self.meant.turned = to;
        self.lean_to(Lean::Goes([0.0; 2], None));
        if let Some(l) = &mut self.loan {
            *l = Loan { hold: None, lean: [0.0; 2], was: None, ..*l };
            if self.leaving.is_some() {
                self.end_loan();
            }
        }
        self.settle_hand();
    }
    fn end_loan(&mut self) -> Option<Loan> {
        self.meant.lent = None;
        self.loan.take()
    }

    /// Gives a box a size of its own.
    fn weigh(&mut self, id: usize, to: f64, long: f64) {
        let mut to = to.min(top(self.most(), self.ring_size(id))).max(LEAST);
        // only on the way back: the fine steps of a trackpad must be able to leave 100 %
        if to.ln().abs() < 0.03 && to.ln().abs() < self.own_of(id).ln().abs() {
            to = 1.0;
        }
        let own = &mut self.meant.own;
        own.retain(|o| o.0 != id);
        if to != 1.0 {
            own.insert(own.partition_point(|o| o.0 < id), (id, to));
        }
        self.set_off(long, false, false);
    }
    fn back(&mut self, ids: &[usize]) {
        if ids.is_empty() {
            return;
        }
        match &mut self.loan {
            Some(l) => (l.hold, l.lean) = (None, [0.0; 2]),
            None => self.lean_to(Lean::Goes([0.0; 2], None)),
        }
        for &id in ids {
            self.weigh(id, 1.0, 450.0);
        }
    }
    /// The ring of this box becomes the largest, by the shorter way round.
    fn go_to(&mut self, id: usize) {
        let e = self.end.as_ref().expect("something is drawn");
        let n = e.picture.bands.len() as f64;
        let j = n - 1.0 - e.band_of(id) as f64;
        let d = ((-self.meant.turned).rem_euclid(n) - j).rem_euclid(n);
        self.turn(self.meant.turned + if d > n / 2.0 { d - n } else { d });
    }

    // --- which box is meant ---

    /// The nearest one; a tiny one is met from a little way off.
    fn nearest(&self, at: [f64; 2]) -> Option<usize> {
        let boxes = &self.seen.as_ref()?.boxes;
        let reach = |s: &Rect| ((24.0 - s.w.min(s.h)) / 2.0).max(2.0);
        (0..boxes.len())
            .map(|b| (b, away(&boxes[b], at)))
            .filter(|&(b, d)| d <= reach(&boxes[b]))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|b| b.0)
    }
    /// The borrower as long as the pointer is on its grown shape, or where it stood when it began: it goes back there.
    fn meant_box(&self, at: [f64; 2]) -> Option<usize> {
        let b = self.nearest(at);
        let (Some(id), Some(loan), Some(seen)) = (self.meant.lent, &self.loan, &self.seen) else { return b };
        if b == Some(id) || away(&seen.boxes[id], at) <= 2.0 {
            return Some(id);
        }
        let was = loan.was.is_some_and(|w| away(&w, at) <= loan.near);
        let other = b.is_some_and(|b| away(&seen.boxes[b], at) == 0.0 && self.calm_at.is_none_or(|c| far(at, c) > MOVED));
        if was && !other { Some(id) } else { b }
    }
    fn hold_at(&mut self, id: usize, at: [f64; 2]) {
        let Some(s) = &self.seen else { return };
        let r = &s.boxes[id];
        let part = [((at[0] - r.x) / r.w).clamp(0.0, 1.0), ((at[1] - r.y) / r.h).clamp(0.0, 1.0)];
        self.lean_to(Lean::Holds(Hold { id, part, at: [r.x + part[0] * r.w, r.y + part[1] * r.h] }));
    }

    // --- a box under the resting pointer borrows the largest ring's size ---

    fn settle_hand(&mut self) {
        (self.waiting, self.leaving, self.calm_at) = (None, None, self.pointer);
    }
    fn follow(&mut self, at: [f64; 2], gone: bool, now: f64) {
        self.pointer = Some(at);
        if !self.hovers {
            return;
        }
        if self.calm_at.is_some_and(|c| far(c, at) > MOVED) {
            self.calm_at = None;
        }
        let id = if gone { None } else { self.meant_box(at) };
        if id != self.spent {
            self.spent = None;
        }
        if let Some(lent) = self.meant.lent {
            if id == Some(lent) {
                (self.waiting, self.leaving) = (None, None);
                return;
            }
            if self.leaving.is_none_or(|l| far(l.at, at) > STEADY) {
                let since = self.leaving.map_or(now, |l| l.since);
                self.leaving = Some(Leave { since, at, due: now + REST.min(since + LONGEST - now).max(0.0) });
            }
        }
        let Some(id) = id.filter(|_| self.calm_at.is_none() && id != self.spent) else {
            self.waiting = None;
            return;
        };
        if self.waiting.is_none_or(|w| w.id != id || far(w.at, at) > STEADY) {
            self.waiting = Some(Wait { id, at, due: now + REST });
        }
    }
    fn rested(&mut self, now: f64) {
        let wait = self.waiting.as_mut().expect("someone waits");
        if self.glide.as_ref().is_some_and(|g| g.wide) || self.coming.wide || self.held.is_some() || now - self.rolling < ROLL {
            wait.due = now + 100.0;
            return;
        }
        let id = wait.id;
        self.waiting = None;
        if let Some(at) = self.pointer.filter(|&p| self.meant_box(p) == Some(id)) {
            self.lend(id, at);
        }
    }
    fn left(&mut self, now: f64) {
        let leave = self.leaving.as_mut().expect("someone leaves");
        if self.waiting.is_some() && now - leave.since < LONGEST { leave.due = now + 40.0 } else { self.give_back() }
    }
    fn lend(&mut self, id: usize, at: [f64; 2]) {
        let Some(seen) = &self.seen else { return };
        let (s, lean, own) = (seen.boxes[id], seen.drawn.lean, self.own_of(id));
        let old = self.loan;
        let (hold, lean) = match (old, self.next_lean.unwrap_or(self.leaning)) {
            (Some(l), _) => (l.hold, l.lean),
            (None, Lean::Goes(to, then)) => (then, to),
            (None, Lean::Holds(h)) => (Some(h), lean),
            (None, Lean::Stays) => (None, lean),
        };
        let before = self.meant.lent.replace(id);
        if old.is_none() && self.seen_of(id) < own * 1.03 {
            // it is as large already
            (self.meant.lent, self.spent) = (before, Some(id));
            return;
        }
        self.loan = Some(Loan { hold, lean, was: Some(s), near: ((24.0 - s.w.min(s.h)) / 2.0).max(2.0) });
        self.settle_hand();
        self.hold_at(id, at);
        self.set_off(LEND, true, false);
    }
    fn give_back(&mut self) {
        let Some(l) = self.end_loan() else { return };
        self.settle_hand();
        self.lean_to(Lean::Goes(l.lean, l.hold));
        self.set_off(BACK, true, false);
    }

    // --- the hand itself ---

    fn moved(&mut self, at: [f64; 2], now: f64) {
        if let Some(h) = &mut self.held {
            h.moved |= far(h.from, at) >= 6.0;
            return;
        }
        self.aim = if let Some(r) = self.roll.filter(|r| r.goes_on(at, now)) { r.id } else { self.meant_box(at) };
        self.follow(at, false, now);
    }
    fn wheel(&mut self, at: [f64; 2], by: f64, now: f64) {
        if self.seen.is_none() {
            return;
        }
        (self.rolling, self.pointer) = (now, Some(at));
        if !self.roll.is_some_and(|r| r.goes_on(at, now)) {
            let id = self.meant_box(at);
            (self.roll, self.rolled, self.aim) = (Some(Roll { id, at, last: now }), 0.0, id);
            if let Some(id) = id {
                self.hold_at(id, at);
            }
        }
        let roll = self.roll.as_mut().expect("the wheel rolls");
        roll.last = now;
        if let Some(id) = roll.id {
            // a borrower keeps the size one sees as the ground for its own; another one's loan ends
            let from = self.seen_of(id);
            self.end_loan();
            self.settle_hand();
            self.spent = Some(id);
            self.weigh(id, from * NOTCH.powf(-by / 100.0), 180.0);
            return;
        }
        self.rolled += by;
        if self.rolled.abs() >= 50.0 {
            self.turn(self.meant.turned + self.rolled.signum());
            self.rolled = 0.0;
        }
    }
    fn pressed(&mut self, at: [f64; 2]) {
        let Some(seen) = &self.seen else { return };
        let says = |b: &usize| seen.says[*b].is_some_and(|r| away(&r, at) <= (seen.boxes[*b].h * 0.15).min(6.0));
        if let Some(id) = (0..seen.boxes.len()).find(says) {
            return self.back(&[id]);
        }
        self.waiting = None;
        match self.nearest(at) {
            Some(id) => self.held = Some(Held { id, from: at, moved: false }),
            None => self.told = None,
        }
    }
    fn released(&mut self) {
        let Some(h) = self.held.take().filter(|h| !h.moved) else { return };
        self.told = if self.told == Some(h.id) { None } else { Some(h.id) };
        if self.told.is_some() {
            self.go_to(h.id);
        }
    }
}

impl Roll {
    fn goes_on(&self, at: [f64; 2], now: f64) -> bool {
        now - self.last <= ROLL && far(at, self.at) <= ROLL_FAR
    }
}
