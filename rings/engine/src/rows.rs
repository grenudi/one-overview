//! What the engine is given: things and their ties in a kept order.

use crate::carve::numbers;
use crate::order::Order;

/// One order of the things, for pictures of some width.
#[derive(Clone, Debug)]
pub struct Kept {
    /// Used where the room for the picture is at least so wide.
    pub from: f64,
    pub order: Order,
    pub names: Vec<String>,
    /// Each tie's number.
    pub numbers: Vec<String>,
    /// The distances of links, of boxes, and the room a link has to begin its bend in.
    pub line: f64,
    pub gap: f64,
    pub bend: f64,
}
impl Kept {
    pub fn new(from: f64, order: Order, names: Vec<String>) -> Kept {
        let numbers = numbers(&order, &order.plan(&vec![true; order.layers], true));
        let narrow = from < 640.0;
        let (line, gap, bend) = if narrow { (4.95, 13.2, 3.0) } else { (6.9, 21.0, 5.0) };
        Kept { from, order, names, numbers, line, gap, bend }
    }
    pub fn bands(&self) -> usize {
        self.order.bands_at.last().map_or(0, |b| b + 1)
    }
}

/// The same things in one or more orders, by growing width.
#[derive(Clone, Debug)]
pub struct Rows {
    /// The layers' names.
    pub layers: Vec<String>,
    pub kept: Vec<Kept>,
}
impl Rows {
    pub fn for_width(&self, wide: f64) -> usize {
        self.kept.iter().rposition(|k| wide >= k.from).unwrap_or(0)
    }
}
