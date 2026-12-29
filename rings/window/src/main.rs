//! rings FILE [--gl] [--dark|--light] [--size W H] [--play STEPS] [--times FILE]: the picture of things and their ties, in a window.
//!
//! rings FILE --picture OUT.png [--bare] [--page] [--zoom Z] [...]: the same without a window. STEPS are those of `script.rs`, or the name of a
//! file with them; `--picture` is written at their end. `--bare`: only the picture, in a room of that size. `--page`: laid as the web page lays
//! it, for holding the two beside each other.
//!
//! Keys: t times, d dark, h hover on and off, a all sizes automatic, up and down turn the rings, q or Escape closes.

mod band;
mod colour;
mod draw;
mod file;
mod font;
mod living;
mod panel;
mod script;
mod show;

use draw::{Brush, Canvas, Card, PLAIN, instance};
use living::Living;
use rings::end::{PAGE, STRAIGHT};
use script::Step;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut file = None;
    let (mut gl, mut dark, mut bare, mut page, mut zoom, mut size) = (false, None, false, false, 1.0, [1600.0, 1000.0]);
    let (mut play, mut times, mut picture) = (vec![], None, None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut next = || rest.next().cloned().ok_or(format!("{a} needs something after it"));
        let number = |v: String| v.parse::<f64>().map_err(|_| format!("{v} is no number"));
        match &a[..] {
            "--gl" => gl = true,
            "--dark" => dark = Some(true),
            "--light" => dark = Some(false),
            "--bare" => bare = true,
            "--page" => page = true,
            "--zoom" => zoom = number(next()?)?,
            "--size" => size = [number(next()?)?, number(next()?)?],
            "--play" => {
                let v = next()?;
                play = script::read(&std::fs::read_to_string(&v).unwrap_or(v))?;
            }
            "--times" => times = Some(next()?),
            "--picture" => picture = Some(next()?),
            _ if a.starts_with("--") || file.is_some() => {
                return Err(format!("{a}: see the head of main.rs for what can be said"));
            }
            _ => file = Some(a.clone()),
        }
    }
    let things = file::read(&file.ok_or("which file with orders?")?)?;
    let how = if page { PAGE } else { STRAIGHT };
    let Some(out) = picture else {
        return show::run(
            move |ready| Living::new(things, how, size, 1.0, bare, ready),
            show::Wishes { gl, play, times, size, dark },
        );
    };

    let mut living = Living::new(things, how, size, zoom, bare, || {})?;
    (living.waits, living.dark) = (true, dark.unwrap_or(false));
    let card = Card::new(&instance(gl, None), None)?;
    let canvas = Canvas::new(&card, size.map(|v| (v * zoom).round() as u32));
    let mut brush = Brush::new(&card, PLAIN, &living.fonts);
    // a clock of its own: sixty frames a second, however long each takes
    let (mut now, mut hand) = (0.0, [0.0; 2]);
    let mut frame = |living: &mut Living, now: f64| {
        living.build(&mut brush, now);
        living.draw(&mut brush, &card, &canvas.view, canvas.size);
    };
    frame(&mut living, now);
    for step in play {
        match step {
            Step::Wait(ms) => {
                let end = now + ms;
                while now < end {
                    now = (now + 1000.0 / 60.0).min(end);
                    frame(&mut living, now);
                    let _ = card.device.poll(wgpu::PollType::wait_indefinitely());
                }
            }
            Step::Shot(path) => {
                frame(&mut living, now);
                canvas.write(&card, &path)?;
            }
            step => script::act(&mut living, &step, &mut hand, now)?,
        }
    }
    frame(&mut living, now);
    canvas.write(&card, &out)?;
    println!("{}\n{}", card.name(), living.notes.told());
    times.map_or(Ok(()), |path| std::fs::write(&path, living.notes.told()).map_err(|e| format!("{path}: {e}")))
}
