//! The program without its window: the state, who works out the end pictures, and one frame after the other. The window and the picture without
//! a window both turn this.

use crate::colour::{DARK, LIGHT, Palette};
use crate::draw::{Brush, Card, Part};
use crate::file::Things;
use crate::font::Fonts;
use crate::panel::{Action, Panel, Told, panel, scaled};
use rings::end::{End, Ends, How, Meant};
use rings::focus::{Event, Focus, Wake};
use rings::frame::{Frame, frame};
use rings::scene::scene;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

/// Works the end pictures out beside the drawing. Only the last wish counts: one that has been overtaken before it was begun is never made.
struct Maker {
    wish: Arc<(Mutex<Option<Meant>>, Condvar)>,
    came: Receiver<(Arc<End>, f64)>,
    asked: Option<Meant>,
}
impl Maker {
    fn new(things: Arc<Things>, how: How, ready: impl Fn() + Send + 'static) -> Maker {
        let wish = Arc::new((Mutex::new(None::<Meant>), Condvar::new()));
        let (send, came) = channel();
        let here = wish.clone();
        std::thread::spawn(move || {
            let mut ends = Ends::new(how, 4);
            loop {
                let meant = {
                    let mut wish = here.0.lock().expect("nobody fails with the wish in hand");
                    loop {
                        match wish.take() {
                            Some(m) => break m,
                            None => wish = here.1.wait(wish).expect("nobody fails with the wish in hand"),
                        }
                    }
                };
                let begun = Instant::now();
                let end = ends.end(&things.rows, &meant);
                if send.send((end, begun.elapsed().as_secs_f64() * 1e3)).is_err() {
                    return;
                }
                ready();
            }
        });
        Maker { wish, came, asked: None }
    }
    fn ask(&mut self, meant: &Meant) {
        if self.asked.as_ref() != Some(meant) {
            self.asked = Some(meant.clone());
            *self.wish.0.lock().expect("nobody fails with the wish in hand") = Some(meant.clone());
            self.wish.1.notify_one();
        }
    }
}

pub struct Living {
    pub things: Arc<Things>,
    pub focus: Focus,
    pub fonts: Fonts,
    pub dark: bool,
    pub times: bool,
    /// The picture alone, without what stands around it.
    pub bare: bool,
    how: How,
    maker: Maker,
    /// Every end picture is waited for: for pictures by a clock that stands still meanwhile.
    pub waits: bool,
    /// The window in points, and pixels to a point.
    size: [f64; 2],
    zoom: f64,
    pub last: Option<Frame>,
    buttons: Vec<(rings::place::Rect, Action)>,
    room: rings::place::Rect,
    pub notes: Notes,
}

/// How long things took, in ms.
#[derive(Default)]
pub struct Notes {
    pub work: Vec<f64>,
    pub hand: Vec<f64>,
    pub shown: Vec<f64>,
    pub apart: Vec<f64>,
    pub ends: Vec<f64>,
}
pub fn spread(v: &[f64]) -> Option<[f64; 3]> {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    (!v.is_empty()).then(|| [at(0.5), at(0.9), at(1.0)])
}
impl Notes {
    fn corner(&self) -> String {
        let one = |v: &Vec<f64>| v.last().map_or("-".into(), |v| format!("{v:.1}"));
        let of = |v: &Vec<f64>| {
            spread(&v[v.len().saturating_sub(120)..])
                .map_or(String::new(), |[a, b, c]| format!(" (of the last 120: {a:.1}, nine of ten under {b:.1}, most {c:.1})"))
        };
        format!(
            "work {} ms{}\nto the card {} ms{}\nhand to shown {} ms{}; end picture {} ms",
            one(&self.work),
            of(&self.work),
            one(&self.hand),
            of(&self.hand),
            one(&self.shown),
            of(&self.shown),
            one(&self.ends)
        )
    }
    pub fn told(&self) -> String {
        let rows = [
            ("work: from the state to rows of numbers", &self.work),
            ("handing them to the card", &self.hand),
            ("from the hand to the frame handed over", &self.shown),
            ("from frame to frame while something moves", &self.apart),
            ("an end picture, on its own thread", &self.ends),
        ];
        let line = |(name, v): (&str, &Vec<f64>)| match spread(v) {
            Some([a, b, c]) => {
                format!("{name:<44} {:>6} times   middle {a:7.2}   nine of ten under {b:7.2}   most {c:7.2}\n", v.len())
            }
            None => format!("{name:<44} not measured\n"),
        };
        rows.into_iter().map(line).collect()
    }
}

impl Living {
    pub fn new(
        things: Things,
        how: How,
        size: [f64; 2],
        zoom: f64,
        bare: bool,
        ready: impl Fn() + Send + 'static,
    ) -> Result<Living, String> {
        let things = Arc::new(things);
        let maker = Maker::new(things.clone(), how, ready);
        let focus = Focus::new(&things.rows, size);
        let room = rings::place::Rect::default();
        let mut l = Living {
            focus,
            fonts: Fonts::read()?,
            dark: false,
            times: false,
            bare,
            how,
            maker,
            waits: false,
            size,
            zoom,
            last: None,
            buttons: vec![],
            room,
            notes: Notes::default(),
            things,
        };
        l.resized(size, zoom, 0.0);
        Ok(l)
    }
    fn panel(&self) -> Panel<'_> {
        let told = Told {
            names: &self.things.rows.layers,
            layers: &self.focus.meant.layers,
            own: !self.focus.meant.own.is_empty(),
            alone: &self.things.alone,
            times: self.times.then(|| self.notes.corner()),
        };
        panel(&told, &self.fonts, self.size)
    }
    pub fn palette(&self) -> &'static Palette {
        if self.dark { &DARK } else { &LIGHT }
    }

    pub fn resized(&mut self, size: [f64; 2], zoom: f64, now: f64) {
        (self.size, self.zoom) = (size, zoom);
        self.room = if self.bare { rings::place::Rect { x: 0.0, y: 0.0, w: size[0], h: size[1] } } else { self.panel().room };
        self.step(Event::Room([self.room.w, self.room.h]), now);
    }
    pub fn step(&mut self, event: Event, now: f64) {
        self.focus = self.focus.clone().step(&self.things.rows, event, now);
    }
    /// A point of the window, in points, as one of the picture's room; none beside it.
    fn inside(&self, at: [f64; 2]) -> Option<[f64; 2]> {
        let p = [at[0] - self.room.x, at[1] - self.room.y];
        (p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= self.room.w && p[1] <= self.room.h).then_some(p)
    }
    pub fn button(&self, at: [f64; 2]) -> Option<Action> {
        self.buttons.iter().find(|(r, _)| at[0] >= r.x && at[1] >= r.y && at[0] <= r.x + r.w && at[1] <= r.y + r.h).map(|b| b.1)
    }
    pub fn moved(&mut self, at: [f64; 2], now: f64) {
        let e = self.inside(at).map_or(Event::Gone, Event::Moved);
        self.step(e, now);
    }
    pub fn wheel(&mut self, at: [f64; 2], by: f64, now: f64) {
        if let Some(at) = self.inside(at) {
            self.step(Event::Wheel { at, by }, now);
        }
    }
    pub fn pressed(&mut self, at: [f64; 2], now: f64) {
        match (self.button(at), self.inside(at)) {
            (Some(Action::Switch(l)), _) => self.step(Event::Switch(l), now),
            (Some(Action::AllBack), _) => self.step(Event::AllBack, now),
            (None, Some(at)) => self.step(Event::Pressed(at), now),
            (None, None) => {}
        }
    }
    pub fn released(&mut self, at: [f64; 2], now: f64) {
        self.step(Event::Released([at[0] - self.room.x, at[1] - self.room.y]), now);
    }
    /// The middle of a box in the window, by its name.
    pub fn place_of(&self, name: &str) -> Option<[f64; 2]> {
        let seen = self.focus.seen.as_ref()?;
        let id = self.things.rows.kept[seen.kept].names.iter().position(|n| n == name)?;
        let b = &seen.boxes[id];
        Some([self.room.x + b.x + b.w / 2.0, self.room.y + b.y + b.h / 2.0])
    }

    /// Takes in what has come and says what is wanted. This never waits, but where `waits` says so.
    fn settle(&mut self, now: f64) {
        while let Ok((end, ms)) = self.maker.came.try_recv() {
            self.notes.ends.push(ms);
            self.step(Event::Came(end), now);
        }
        self.step(Event::Tick, now);
        while let Some(meant) = self.focus.wanted() {
            self.maker.ask(meant);
            if !self.waits {
                break;
            }
            let Ok((end, ms)) = self.maker.came.recv() else { return };
            self.notes.ends.push(ms);
            self.step(Event::Came(end), now);
        }
    }

    /// One frame, ready to be handed over; false as long as there is nothing to show.
    pub fn build(&mut self, brush: &mut Brush, now: f64) -> bool {
        let begun = Instant::now();
        self.settle(now);
        let Some(f) = frame(&self.things.rows, &self.focus, now, self.how) else { return false };
        self.step(Event::Shown(f.seen()), now);
        let (aim, told) = (self.focus.aim, self.focus.told);
        let from = [self.room.x * self.zoom, self.room.y * self.zoom];
        let buttons = {
            let s = scene(&self.things.rows, &f, aim, told, from, self.zoom);
            let p = (!self.bare).then(|| self.panel());
            let around = p.as_ref().map(|p| scaled(&p.sheet, self.zoom)).unwrap_or_default();
            brush.build(
                self.palette(),
                &self.fonts,
                &[Part::Sheet(&s.under), Part::Links(&s.links), Part::Sheet(&s.over), Part::Sheet(&around)],
            );
            p.map(|p| p.buttons).unwrap_or_default()
        };
        self.buttons = buttons;
        self.last = Some(f);
        self.notes.work.push(begun.elapsed().as_secs_f64() * 1e3);
        true
    }
    pub fn draw(&mut self, brush: &mut Brush, card: &Card, view: &wgpu::TextureView, size: [u32; 2]) {
        let begun = Instant::now();
        brush.draw(card, view, size, self.palette());
        self.notes.hand.push(begun.elapsed().as_secs_f64() * 1e3);
    }
    pub fn wake(&self) -> Wake {
        self.focus.wake()
    }
}
