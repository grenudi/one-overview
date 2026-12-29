//! A hand written down: one step a line, or between semicolons. Boxes are told by their names, so that a step means the same in every window.
//!
//! `over NAME` the pointer goes to a box; `move X Y`; `gone`; `wheel NOTCHES` where the pointer is, above nothing is away from the body;
//! `press`, `release`, `click`; `turn RINGS`; `layer NAME` its button; `back` all sizes automatic; `dark`; `wait MS`; `shot FILE` a picture.

use crate::living::Living;
use rings::focus::Event;

#[derive(Clone, Debug)]
pub enum Step {
    Over(String),
    Move([f64; 2]),
    Gone,
    Wheel(f64),
    Press,
    Release,
    Turn(f64),
    Layer(String),
    Back,
    Dark,
    Wait(f64),
    Shot(String),
}

pub fn read(text: &str) -> Result<Vec<Step>, String> {
    let mut out = vec![];
    for line in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let numbers = || {
            rest.split_ascii_whitespace()
                .map(|v| v.parse::<f64>().map_err(|_| format!("{line}: {v} is no number")))
                .collect::<Result<Vec<_>, _>>()
        };
        let one = || numbers().and_then(|n| n.first().copied().ok_or(format!("{line}: a number is missing")));
        let step = match word {
            "over" => Step::Over(rest.into()),
            "move" => match numbers()?[..] {
                [x, y] => Step::Move([x, y]),
                _ => return Err(format!("{line}: a place has two numbers")),
            },
            "gone" => Step::Gone,
            "wheel" => Step::Wheel(one()?),
            "press" => Step::Press,
            "release" => Step::Release,
            "click" => {
                out.push(Step::Press);
                Step::Release
            }
            "turn" => Step::Turn(one()?),
            "layer" => Step::Layer(rest.into()),
            "back" => Step::Back,
            "dark" => Step::Dark,
            "wait" => Step::Wait(one()?),
            "shot" => Step::Shot(rest.into()),
            _ => return Err(format!("{line}: no such step")),
        };
        out.push(step);
    }
    Ok(out)
}

/// Does what a hand can do; the pointer stays where it was last. Waiting and pictures are the caller's.
pub fn act(l: &mut Living, step: &Step, hand: &mut [f64; 2], now: f64) -> Result<(), String> {
    match step {
        Step::Over(name) => {
            *hand = l.place_of(name).ok_or(format!("no box is called {name}"))?;
            l.moved(*hand, now);
        }
        Step::Move(at) => {
            *hand = *at;
            l.moved(*hand, now);
        }
        Step::Gone => l.step(Event::Gone, now),
        Step::Wheel(notches) => l.wheel(*hand, -100.0 * notches, now),
        Step::Press => l.pressed(*hand, now),
        Step::Release => l.released(*hand, now),
        Step::Turn(rings) => l.step(Event::Turn(*rings), now),
        Step::Layer(name) => {
            let n = l.things.rows.layers.iter().position(|n| n == name).ok_or(format!("no layer is called {name}"))?;
            l.step(Event::Switch(n), now);
        }
        Step::Back => l.step(Event::AllBack, now),
        Step::Dark => l.dark = !l.dark,
        Step::Wait(_) | Step::Shot(_) => {}
    }
    Ok(())
}
