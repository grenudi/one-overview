//! How large each ring and each layer is, and how a size goes from one value to the next.

/// How much smaller each ring is than the one before it.
pub const STEP: f64 = 0.7525;
/// How much smaller a layer is than the one in front of it.
pub const BEHIND: f64 = 0.5;
/// How strong a layer is to the eye, by how many stand in front of it.
pub const DIM: [f64; 4] = [1.0, 0.6, 0.42, 0.29];

/// The size of each band, from the middle outwards, when the sizes have turned by so many ticks. A tick hands every band its neighbour's size,
/// and the last takes the first's; between two ticks each goes evenly from the one value to the other.
pub fn bands(count: usize, turned: f64) -> Vec<f64> {
    let n = turned.floor();
    let t = turned - n;
    let at = |j: usize, n: i64| (j as i64 + n).rem_euclid(count as i64) as f64;
    (0..count).map(|band| count - 1 - band).map(|j| STEP.powf(at(j, n as i64) * (1.0 - t) + at(j, n as i64 + 1) * t)).collect()
}

/// What a ring says of its size: the percent, and how much it is the largest or the smallest.
#[derive(Clone, Copy, Debug)]
pub struct Label {
    pub percent: f64,
    pub most: f64,
    pub least: f64,
    /// How wide it is at size 1; it is 11 high.
    pub wide: f64,
}

pub fn labels(sizes: &[f64]) -> Vec<Label> {
    let last = sizes.len() as f64 - 1.0;
    sizes
        .iter()
        .map(|&v| {
            let e = v.ln() / STEP.ln();
            let (most, least) = ((1.0 - e * 2.0).max(0.0), (1.0 - (last - e) * 2.0).max(0.0));
            Label { percent: v * 100.0, most, least, wide: 25.0 + 26.0 * most.max(least) }
        })
        .collect()
}

/// One layer as it is drawn: its size, how much of it is there while it comes or goes, and its strength for the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerAt {
    pub size: f64,
    pub there: f64,
    pub dim: f64,
}

/// The layers from the front to the back, and which are switched off; those stand last.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    pub depth: Vec<usize>,
    pub off: Vec<bool>,
}
impl Layers {
    pub fn new(count: usize) -> Layers {
        Layers { depth: (0..count).collect(), off: vec![false; count] }
    }
    /// How many stand in front of it; none for a layer that is off.
    pub fn behind(&self, layer: usize) -> Option<usize> {
        self.depth.iter().filter(|&&l| !self.off[l]).position(|&l| l == layer)
    }
    /// The one in front goes off, unless it is the last; any other comes to the front.
    pub fn switched(&self, layer: usize) -> Layers {
        let mut n = self.clone();
        n.depth.retain(|&l| l != layer);
        if self.behind(layer) == Some(0) {
            if self.off.iter().filter(|&&o| !o).count() == 1 {
                return self.clone();
            }
            n.off[layer] = true;
            n.depth.push(layer);
        } else {
            n.off[layer] = false;
            n.depth.insert(0, layer);
        }
        n
    }
    pub fn at(&self) -> Vec<LayerAt> {
        (0..self.off.len())
            .map(|l| match self.behind(l) {
                Some(n) => LayerAt { size: BEHIND.powi(n as i32), there: 1.0, dim: DIM[n.min(3)] },
                None => LayerAt { size: 1.0, there: 0.0, dim: 0.0 },
            })
            .collect()
    }
}

/// Evenly in the eye: by the same factor in the same time.
pub fn grown(a: f64, b: f64, part: f64) -> f64 {
    if part >= 1.0 || a == b { b } else { a * (b / a).powf(part) }
}
pub fn mixed(a: f64, b: f64, part: f64) -> f64 {
    if part >= 1.0 { b } else { a + (b - a) * part }
}
/// A layer that comes has the size it will have, and one that goes keeps its own: only how much of it is there changes.
pub fn layers_between(from: &[LayerAt], to: &[LayerAt], part: f64) -> Vec<LayerAt> {
    from.iter()
        .zip(to)
        .map(|(a, b)| {
            let first = if a.there > 0.0 { a.size } else { b.size };
            let last = if b.there > 0.0 { b.size } else { first };
            LayerAt { size: grown(first, last, part), there: mixed(a.there, b.there, part), dim: mixed(a.dim, b.dim, part) }
        })
        .collect()
}
