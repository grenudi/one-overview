//! Only with the feature `clock`: how much of the time each part takes. Without it nothing here does anything.

#[cfg(feature = "clock")]
mod on {
    use std::cell::RefCell;
    use std::time::Instant;
    thread_local!(static AT: RefCell<(Option<Instant>, Vec<(&'static str, f64, usize)>)> = const { RefCell::new((None, vec![])) });
    /// The time since the last call goes to this part.
    pub fn part(name: &'static str) {
        AT.with_borrow_mut(|(last, parts)| {
            let ms = last.map_or(0.0, |l| l.elapsed().as_secs_f64() * 1e3);
            match parts.iter_mut().find(|p| p.0 == name) {
                Some(p) => (p.1, p.2) = (p.1 + ms, p.2 + 1),
                None => parts.push((name, ms, 1)),
            }
            *last = Some(Instant::now());
        });
    }
    pub fn told() -> Vec<(&'static str, f64, usize)> {
        AT.with_borrow_mut(|a| std::mem::take(&mut a.1))
    }
}
#[cfg(feature = "clock")]
pub use on::{part, told};

#[cfg(not(feature = "clock"))]
pub fn part(_: &'static str) {}
#[cfg(not(feature = "clock"))]
pub fn told() -> Vec<(&'static str, f64, usize)> {
    vec![]
}
