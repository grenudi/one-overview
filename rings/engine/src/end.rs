//! The picture a glide ends in, from what the reader means. It takes some ten milliseconds, so whoever draws works it out beside the drawing.

use crate::calm::{Seg, calm};
use crate::carve::{Band, carve_as};
use crate::marks::{self, Mark};
use crate::order::Plan;
use crate::place::{Fit, Layer, Look, Method, PIXELS, Picture, Places, Start, ring_fit};
use crate::rows::{Kept, Rows};
use crate::sizes::{self, LayerAt, Layers};
use std::sync::Arc;

/// All that the reader can mean. Two equal ones have the same picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Meant {
    pub kept: usize,
    /// The room for the picture.
    pub room: [f64; 2],
    /// How many ticks the ring sizes have turned; it may go round and round.
    pub turned: f64,
    /// Boxes with a size of their own in relation to their ring, as told, by growing number.
    pub own: Vec<(usize, f64)>,
    /// The box that borrows the largest ring's size.
    pub lent: Option<usize>,
    pub layers: Layers,
}
impl Meant {
    pub fn own_of(&self, id: usize) -> f64 {
        self.own.iter().find(|o| o.0 == id).map_or(1.0, |o| o.1)
    }
}

#[derive(Debug)]
pub struct End {
    pub meant: Meant,
    pub plan: Arc<Plan>,
    pub bands_at: Vec<usize>,
    pub layers: Vec<LayerAt>,
    /// How large a step of size is on the screen in every turn, and with it how large a box may get.
    pub common: f64,
    pub most: f64,
    pub weights: Vec<f64>,
    pub owns: Vec<f64>,
    pub picture: Arc<Picture>,
    pub places: Arc<Places>,
    pub k: f64,
    pub floor: f64,
    pub links: Arc<Links>,
    pub marks: Arc<Vec<Vec<Mark>>>,
}

/// What the links of a picture look like: by path its bent way, and its band with the numbers and gaps in it.
#[derive(Debug, Default)]
pub struct Links {
    pub ways: Vec<Vec<Seg>>,
    pub bands: Vec<Band>,
}

/// `depth`: the layers from the front to the back. `wishes`: by path, where its numbers go; at rest none.
pub fn links(kept: &Kept, picture: &Picture, k: f64, depth: &[usize], wishes: Option<&[Vec<Mark>]>) -> Links {
    let tie = |e: &crate::place::Path| &kept.order.ties[e.tie];
    let ways = calm(picture, 6.0);
    let rank: Vec<i32> = picture
        .paths
        .iter()
        .map(|e| -(depth.iter().position(|&l| l == tie(e).layer).expect("every layer has a depth") as i32))
        .collect();
    let texts: Vec<&str> = picture.paths.iter().map(|e| &*kept.numbers[e.tie]).collect();
    let bands = carve_as(&kept.order, picture, &ways, k, &rank, &texts, wishes);
    Links { ways, bands }
}

impl End {
    /// The band a box stands in.
    pub fn band_of(&self, id: usize) -> usize {
        self.bands_at[self.plan.ring_of[id]]
    }
}

/// How the pictures are laid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How {
    pub method: Method,
    pub straight: bool,
}
pub const STRAIGHT: How = How { method: Method::Direct, straight: true };
/// As the web page lays them; its pictures at rest alone, for holding the two beside each other.
pub const PAGE: How = How { method: Method::Asking, straight: false };

pub fn whole(p: &Picture, room: [f64; 2]) -> f64 {
    (room[0] / p.rect.w).min(room[1] / p.rect.h)
}

/// How large a box may get: twice the largest ring, and where that is still too small to read, until its name has 17 px.
pub fn most(common: f64) -> f64 {
    (17.0 / (12.0 * common)).clamp(2.0, 5.0)
}

pub fn look(kept: &Kept, sizes: Vec<f64>, layers: &[LayerAt], weights: Vec<f64>, owns: Vec<f64>, most: f64, how: How) -> Look {
    Look {
        line: kept.line,
        gap: kept.gap,
        bend: kept.bend,
        labels: sizes::labels(&sizes).iter().map(|l| (l.wide, 11.0)).collect(),
        sizes,
        layers: layers.iter().map(|l| Layer { size: l.size, there: l.there }).collect(),
        weights,
        owns,
        most,
        method: how.method,
        tries: if how.straight { 1 } else { 7 },
        straight: how.straight,
    }
}

pub fn shown(layers: &[LayerAt]) -> Vec<bool> {
    layers.iter().map(|l| l.there > 0.0).collect()
}

/// A step of size is one size on the screen, whichever ring has it: that of the turn that needs most room. The turns are asked beside each
/// other on so many threads.
pub fn common(kept: &Kept, plan: &Plan, layers: &[LayerAt], room: [f64; 2], how: How, threads: usize) -> f64 {
    let (bands, boxes) = (kept.bands(), kept.order.widths.len());
    let one = |half: usize| {
        let look = look(kept, sizes::bands(bands, half as f64 / 2.0), layers, vec![1.0; boxes], vec![1.0; boxes], 2.0, how);
        let f = ring_fit(&kept.order, plan, &look, Start::Fresh, None, |p| whole(p, room), 0.0, 6);
        f.k.min(whole(&f.picture, room))
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        let work = || {
            let mut least = f64::INFINITY;
            loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n >= bands * 2 {
                    return least;
                }
                least = least.min(one(n));
            }
        };
        let others: Vec<_> = (1..threads).map(|_| s.spawn(work)).collect();
        others.into_iter().map(|t| t.join().expect("a turn is laid")).fold(work(), f64::min)
    })
}

/// How large a box may be in relation to its ring, when the ring has this size.
pub fn top(most: f64, ring: f64) -> f64 {
    (most / ring).max(1.0)
}

/// What a box weighs, with what it borrows: as large as if its ring were the largest.
pub fn weight(meant: &Meant, id: usize, most: f64, ring: f64) -> (f64, f64) {
    let own = meant.own_of(id).min(top(most, ring));
    (if meant.lent == Some(id) { own.max(top(most, ring).min(1.0 / ring)) } else { own }, own)
}

pub fn end(rows: &Rows, meant: &Meant, common: f64, how: How) -> End {
    let kept = &rows.kept[meant.kept];
    let layers = meant.layers.at();
    let plan = Arc::new(kept.order.plan(&shown(&layers), true));
    let sizes = sizes::bands(kept.bands(), meant.turned);
    let most = most(common);
    let (weights, owns): (Vec<f64>, Vec<f64>) =
        (0..kept.order.widths.len()).map(|b| weight(meant, b, most, sizes[kept.order.bands_at[plan.ring_of[b]]])).unzip();
    let look = look(kept, sizes, &layers, weights.clone(), owns.clone(), most, how);
    let Fit { picture, k, floor } =
        ring_fit(&kept.order, &plan, &look, Start::Fresh, None, |p| common.min(whole(p, meant.room) * 1.004), PIXELS / common, 6);
    let links = links(kept, &picture, k, &meant.layers.depth, None);
    let mut marks = vec![vec![]; kept.order.ties.len()];
    for (e, b) in picture.paths.iter().zip(&links.bands) {
        marks[e.tie] = marks::of(b);
    }
    let (links, marks) = (Arc::new(links), Arc::new(marks));
    End {
        links,
        marks,
        meant: meant.clone(),
        plan,
        bands_at: kept.order.bands_at.clone(),
        layers,
        common,
        most,
        weights,
        owns,
        places: Arc::new(picture.places.clone()),
        picture: Arc::new(picture),
        k,
        floor,
    }
}

/// What a common size hangs on: which kept order, the room, the layers.
type Common = (usize, [f64; 2], Vec<LayerAt>);

/// Works ends out and remembers the common sizes, which hang on the layers and the room alone, and the last few ends: a box left goes back to
/// the picture it came from.
pub struct Ends {
    how: How,
    threads: usize,
    known: Vec<(Common, f64)>,
    last: Vec<Arc<End>>,
}
impl Ends {
    pub fn new(how: How, threads: usize) -> Ends {
        Ends { how, threads, known: vec![], last: vec![] }
    }
    pub fn common(&mut self, rows: &Rows, meant: &Meant) -> f64 {
        let key = (meant.kept, meant.room, meant.layers.at());
        if let Some(k) = self.known.iter().find(|k| k.0 == key) {
            return k.1;
        }
        let kept = &rows.kept[meant.kept];
        let k = common(kept, &kept.order.plan(&shown(&key.2), true), &key.2, meant.room, self.how, self.threads);
        if self.known.len() >= 64 {
            self.known.remove(0);
        }
        self.known.push((key, k));
        k
    }
    pub fn end(&mut self, rows: &Rows, meant: &Meant) -> Arc<End> {
        if let Some(e) = self.last.iter().find(|e| e.meant == *meant) {
            return e.clone();
        }
        let k = self.common(rows, meant);
        let e = Arc::new(end(rows, meant, k, self.how));
        if self.last.len() >= 32 {
            self.last.remove(0);
        }
        self.last.push(e.clone());
        e
    }
}
