//! The kept orders from a file such as `orders/real-size.txt`: rows with tabs between.
//!
//! `layers NAME..`, `alone NAME LINE` for each thing without ties, and for each order `order FROM NUMBERS` followed by `names NAME..`.

use rings::order::{End, Order, Slot, Tie};
use rings::rows::{Kept, Rows};

pub struct Things {
    pub rows: Rows,
    /// The things that have no ties.
    pub alone: Vec<String>,
}

struct Numbers<'a>(std::str::SplitAsciiWhitespace<'a>);
impl Numbers<'_> {
    fn next<T: std::str::FromStr>(&mut self) -> Result<T, String> {
        let word = self.0.next().ok_or("an order ends too early")?;
        word.parse().map_err(|_| format!("{word} is not the number that belongs there"))
    }
    fn list<T: std::str::FromStr>(&mut self, count: usize) -> Result<Vec<T>, String> {
        (0..count).map(|_| self.next()).collect()
    }
}

fn order(text: &str) -> Result<Order, String> {
    let mut n = Numbers(text.split_ascii_whitespace());
    let (layers, rings) = (n.next()?, n.next::<usize>()?);
    let bands_at: Vec<usize> = n.list(rings)?;
    let boxes = n.next()?;
    let widths = n.list(boxes)?;
    let count = n.next::<usize>()?;
    let mut ties = Vec::with_capacity(count);
    for _ in 0..count {
        let (id, layer, outer, inner) = (n.next()?, n.next()?, n.next()?, n.next()?);
        let out = End { half: n.next()?, side: n.next()? };
        let into = End { half: n.next()?, side: n.next()? };
        let turns = n.next()?;
        ties.push(Tie { id, layer, outer, inner, out, into, turns: n.list(turns)?, u: n.list(turns + 1)? });
    }
    let mut all = Vec::with_capacity(rings);
    for _ in 0..rings {
        let mut sides: [Vec<Slot>; 4] = Default::default();
        for side in &mut sides {
            for _ in 0..n.next::<usize>()? {
                side.push(if n.next::<u8>()? == 0 { Slot::Box(n.next()?) } else { Slot::Tie(n.next()?) });
            }
        }
        all.push(sides);
    }
    let known = |slot: &Slot| match *slot {
        Slot::Box(b) => b < boxes,
        Slot::Tie(t) => t < count,
    };
    let sound = ties.iter().all(|t| t.layer < layers && t.outer < boxes && t.inner < boxes && t.out.half < 4 && t.into.half < 4)
        && all.iter().flatten().flatten().all(known);
    if !sound {
        Err("an order names a box, a tie or a layer that is not there".into())
    } else {
        Ok(Order { layers, bands_at, widths, ties, rings: all })
    }
}

pub fn read(path: &str) -> Result<Things, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut things = Things { rows: Rows { layers: vec![], kept: vec![] }, alone: vec![] };
    let mut open: Option<(f64, Order)> = None;
    for line in text.lines() {
        let mut words = line.split('\t');
        let kind = words.next().unwrap_or_default();
        let mut rest = words.map(String::from);
        match kind {
            "layers" => things.rows.layers = rest.collect(),
            "alone" => things.alone.extend(rest.next()),
            "order" => {
                let from = rest.next().and_then(|v| v.parse().ok()).ok_or("an order says from which width it is used")?;
                open = Some((from, order(&rest.next().unwrap_or_default())?));
            }
            "names" => {
                let (from, order) = open.take().ok_or("names come after their order")?;
                let names: Vec<String> = rest.collect();
                if names.len() != order.widths.len() {
                    return Err(format!("{} names for {} boxes", names.len(), order.widths.len()));
                }
                things.rows.kept.push(Kept::new(from, order, names));
            }
            other => return Err(format!("{path}: a line begins with {other:?}")),
        }
    }
    if things.rows.kept.is_empty() || things.rows.kept.iter().any(|k| k.order.layers != things.rows.layers.len()) {
        return Err(format!("{path}: no order, or not as many layers as named"));
    }
    Ok(things)
}

#[cfg(test)]
mod tests {
    use rings::end::{Ends, STRAIGHT};
    use rings::focus::Focus;

    /// Our own things, as the window opens with them, in a wide, a middling and a narrow room.
    #[test]
    fn the_kept_orders_open_and_keep_the_rules() {
        let things = super::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../orders/real-size.txt")).expect("the file is whole");
        assert_eq!(things.rows.kept.len(), 3);
        for (n, room) in [[380.0, 700.0], [1000.0, 700.0], [1900.0, 900.0]].into_iter().enumerate() {
            let focus = Focus::new(&things.rows, room);
            let meant = focus.wanted().expect("at the start an end picture is waited for");
            assert_eq!(meant.kept, n);
            let end = Ends::new(STRAIGHT, 1).end(&things.rows, meant);
            let found = rings::check::faults(&things.rows.kept[n].order, &end.picture);
            assert!(!found.any() && rings::check::in_order(&end.plan, &end.picture), "{room:?}: {found:?}");
        }
    }
}
