//! A reader's hand without a window: events at moments, a frame every so many milliseconds, every end picture there at once or some
//! moments later, as from the thread that works them out.
#![allow(dead_code)]

use rings::end::{Ends, How, STRAIGHT};
use rings::focus::{Event, Focus};
use rings::frame::{Frame, frame};
use rings::rows::{Kept, Rows};

pub struct Hand {
    pub rows: Rows,
    pub focus: Focus,
    pub ends: Ends,
    pub how: How,
    pub now: f64,
    /// From frame to frame.
    pub tact: f64,
    /// So long an end picture takes.
    pub late: f64,
    asked: Option<f64>,
    pub last: Option<Frame>,
}

pub const ROOM: [f64; 2] = [1500.0, 850.0];

impl Hand {
    pub fn new(name: &str, tact: f64) -> Hand {
        Hand::laid(name, tact, STRAIGHT)
    }
    pub fn laid(name: &str, tact: f64, how: How) -> Hand {
        let (order, _) = crate::rows::read(name);
        let names = (0..order.widths.len()).map(|b| format!("b{b}")).collect();
        let layers = (0..order.layers).map(|l| format!("l{l}")).collect();
        let rows = Rows { layers, kept: vec![Kept::new(0.0, order, names)] };
        let focus = Focus::new(&rows, ROOM);
        let mut hand = Hand { rows, focus, ends: Ends::new(how, 4), how, now: 1000.0, tact, late: 0.0, asked: None, last: None };
        hand.on(1);
        hand
    }
    pub fn give(&mut self, e: Event) {
        self.focus = self.focus.clone().step(&self.rows, e, self.now);
    }
    /// The next frame: the hand's state is asked, the end picture brought where it is due, and what is drawn is told back.
    pub fn next(&mut self) -> Frame {
        self.now += self.tact;
        self.give(Event::Tick);
        if let Some(m) = self.focus.wanted().cloned() {
            let since = *self.asked.get_or_insert(self.now);
            if self.now - since >= self.late || self.focus.end.is_none() {
                let end = self.ends.end(&self.rows, &m);
                self.asked = None;
                self.give(Event::Came(end));
            }
        }
        let f = frame(&self.rows, &self.focus, self.now, self.how).expect("an end picture is there");
        self.give(Event::Shown(f.seen()));
        self.last = Some(f.clone());
        f
    }
    pub fn on(&mut self, frames: usize) -> Vec<Frame> {
        (0..frames).map(|_| self.next()).collect()
    }
    /// Until nothing moves and nothing waits.
    pub fn rest(&mut self) -> Vec<Frame> {
        let mut all = vec![];
        loop {
            all.push(self.next());
            if self.focus.glide.is_none() && self.focus.wanted().is_none() && self.focus.wake() == rings::focus::Wake::Never {
                all.push(self.next());
                return all;
            }
            assert!(all.len() < 5000, "it never rests");
        }
    }
    pub fn wait(&mut self, ms: f64) -> Vec<Frame> {
        self.on((ms / self.tact).round() as usize)
    }
    pub fn middle(&self, id: usize) -> [f64; 2] {
        let r = &self.focus.seen.as_ref().expect("something is drawn").boxes[id];
        [r.x + r.w / 2.0, r.y + r.h / 2.0]
    }
    pub fn size(&self, id: usize) -> f64 {
        self.focus.seen.as_ref().expect("something is drawn").boxes[id].w
    }
    /// A place no box is near.
    pub fn free(&self) -> [f64; 2] {
        let boxes = &self.focus.seen.as_ref().expect("something is drawn").boxes;
        let spots = (1..30).flat_map(|x| (1..17).map(move |y| [x as f64 * 50.0, y as f64 * 50.0]));
        let away = |p: &[f64; 2]| {
            boxes
                .iter()
                .map(|r| (r.x - p[0]).max(p[0] - r.x - r.w).max(r.y - p[1]).max(p[1] - r.y - r.h))
                .fold(f64::INFINITY, f64::min)
        };
        spots.max_by(|a, b| away(a).total_cmp(&away(b))).expect("a room has places")
    }
}
