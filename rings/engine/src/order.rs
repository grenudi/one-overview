//! The kept order, and what follows from it alone. Nothing here hangs on a size, so a plan is made once and used for every frame.

/// Whether a ring runs with growing x or y on its side: above, right, below, left.
pub const ALONG: [f64; 4] = [1.0, 1.0, -1.0, -1.0];
/// One round of a ring, in sides.
pub const ROUND: i32 = 4;

#[derive(Clone, Copy, Debug)]
pub struct End {
    pub half: usize,
    /// -1 the left side of its box, 1 the right.
    pub side: i32,
}

#[derive(Clone, Debug)]
pub struct Tie {
    pub id: u32,
    pub layer: usize,
    pub outer: usize,
    pub inner: usize,
    pub out: End,
    pub into: End,
    /// Rounds between two rings, from the inner end outwards.
    pub turns: Vec<i32>,
    /// Places as numbers from 0 to 4, from the inner end outwards.
    pub u: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Box(usize),
    Tie(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Order {
    pub layers: usize,
    /// The band of each ring, growing.
    pub bands_at: Vec<usize>,
    /// How wide each box is at size 1.
    pub widths: Vec<f64>,
    pub ties: Vec<Tie>,
    /// Each ring's four sides, in the ring's own direction.
    pub rings: Vec<[Vec<Slot>; 4]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Box(usize),
    Label(usize),
    /// A link's end beside its box; an index into `Plan::stubs`.
    Stub(usize),
    /// A link on its way past a ring.
    Lane(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub kind: Kind,
    pub ring: usize,
    pub half: usize,
    /// The first item of its row, and one past the last.
    pub row: (usize, usize),
    /// The same number in every plan of this order.
    pub key: usize,
}

#[derive(Clone, Debug)]
pub struct Stub {
    pub tie: usize,
    pub of: usize,
    pub inward: bool,
    pub side: i32,
    pub half: usize,
    pub meets: usize,
    pub item: Option<usize>,
    on: f64,
    tied: f64,
    far: usize,
}

/// A place a link passes: in a row, or fixed to the upright side of a box.
#[derive(Clone, Copy, Debug)]
pub struct Pass {
    pub ring: usize,
    pub half: usize,
    pub item: Option<usize>,
    pub stub: Option<usize>,
}
impl Pass {
    pub fn rigid(&self) -> bool {
        self.item.is_none()
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Pull {
    /// Another place on the same side.
    To(Pass),
    /// The corner by which the link goes there: which way, of which ring's side.
    Corner(f64, usize, usize),
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub items: Vec<Item>,
    /// `rows[ring][half]`: from item to item.
    pub rows: Vec<[(usize, usize); 4]>,
    pub stubs: Vec<Stub>,
    /// The ties that are shown, and for each its way from the outer end to the inner one.
    pub ties: Vec<usize>,
    pub ways: Vec<Vec<Pass>>,
    pub ring_of: Vec<usize>,
    pub half_of: Vec<usize>,
    pub box_item: Vec<usize>,
    /// The ends at a box: `[layer][left, right]`, from the top down.
    pub nodes: Vec<Vec<[Vec<usize>; 2]>>,
    pub ends: Vec<Vec<usize>>,
    /// What pulls at an item; for a box together with the end by which it does.
    pub pulls: Vec<Vec<(Pull, Option<usize>)>>,
    pub keys: usize,
}

impl Order {
    pub fn plan(&self, shown: &[bool], labels: bool) -> Plan {
        let (boxes, rings, bands) = (self.widths.len(), self.rings.len(), self.bands_at.last().map_or(0, |b| b + 1));
        let see = |t: usize| shown[self.ties[t].layer];
        let mut ring_of = vec![0; boxes];
        let mut half_of = vec![0; boxes];
        let mut lanes: Vec<Vec<(usize, usize)>> = vec![vec![]; self.ties.len()];
        for (r, ring) in self.rings.iter().enumerate() {
            for (h, side) in ring.iter().enumerate() {
                for s in side {
                    match *s {
                        Slot::Box(b) => (ring_of[b], half_of[b]) = (r, h),
                        Slot::Tie(t) => lanes[t].push((r, h)),
                    }
                }
            }
        }
        let ties: Vec<usize> = (0..self.ties.len()).filter(|&t| see(t)).collect();
        // the ends, two of each tie
        let mut stubs = Vec::with_capacity(ties.len() * 2);
        for &t in &ties {
            let e = &self.ties[t];
            let n = e.turns.len();
            let mut stub = |of: usize, end: End, inward: bool, other: f64| {
                let ring = ring_of[of];
                let meets = if end.half % 2 == 1 {
                    1
                } else if ring > 0 {
                    if (end.half == 0) != inward { 0 } else { 2 }
                } else {
                    end.half
                };
                stubs.push(Stub {
                    tie: t,
                    of,
                    inward,
                    side: end.side,
                    half: end.half,
                    meets,
                    item: None,
                    on: ALONG[end.half] * other,
                    tied: ALONG[end.half] * e.id as f64,
                    far: 0,
                });
            };
            stub(e.outer, e.out, true, e.u[n - 1] - (ROUND * e.turns[n - 1]) as f64);
            stub(e.inner, e.into, false, e.u[1] + (ROUND * e.turns[0]) as f64);
        }
        let mut by_id: Vec<usize> = (0..ties.len()).collect();
        by_id.sort_by_key(|&n| self.ties[ties[n]].id);
        let mut ends = vec![vec![]; boxes];
        for n in by_id {
            for s in [2 * n, 2 * n + 1] {
                ends[stubs[s].of].push(s);
            }
        }
        let mut beside = vec![[vec![], vec![]]; boxes];
        let mut nodes = Vec::with_capacity(boxes);
        for b in 0..boxes {
            let on = |stubs: &[Stub], p: usize, q: usize| {
                stubs[p].on.total_cmp(&stubs[q].on).then(stubs[p].tied.total_cmp(&stubs[q].tied))
            };
            ends[b].sort_by(|&p, &q| on(&stubs, p, q));
            for (n, side) in [-1, 1].into_iter().enumerate() {
                let list: Vec<usize> =
                    ends[b].iter().copied().filter(|&s| stubs[s].side == side && stubs[s].meets != 1).collect();
                for (k, &s) in list.iter().enumerate() {
                    stubs[s].far = if n == 1 { k } else { list.len() - k };
                }
                beside[b][n] = list;
            }
            nodes.push(
                (0..self.layers)
                    .map(|layer| {
                        [-1, 1].map(|side| {
                            let mut l: Vec<usize> = ends[b]
                                .iter()
                                .copied()
                                .filter(|&s| stubs[s].side == side && self.ties[stubs[s].tie].layer == layer)
                                .collect();
                            l.sort_by(|&p, &q| {
                                let (a, c) = (&stubs[p], &stubs[q]);
                                a.meets.cmp(&c.meets).then_with(|| match a.meets {
                                    0 => a.far.cmp(&c.far),
                                    2 => c.far.cmp(&a.far),
                                    _ => on(&stubs, p, q),
                                })
                            });
                            l
                        })
                    })
                    .collect(),
            );
        }
        // the rows, by growing x or y
        let mut items: Vec<Item> = vec![];
        let mut rows = Vec::with_capacity(rings);
        let mut box_item = vec![0; boxes];
        let mut lane_item = std::collections::HashMap::new();
        for (r, ring) in self.rings.iter().enumerate() {
            let mut row_of = [(0, 0); 4];
            for (h, side) in ring.iter().enumerate() {
                let from = items.len();
                let mut kinds: Vec<Kind> = vec![];
                let mut add = |s: &Slot| match *s {
                    Slot::Tie(t) if see(t) => kinds.push(Kind::Lane(t)),
                    Slot::Tie(_) => {}
                    Slot::Box(b) if h % 2 == 1 => kinds.push(Kind::Box(b)),
                    Slot::Box(b) => {
                        kinds.extend(beside[b][0].iter().map(|&s| Kind::Stub(s)));
                        kinds.push(Kind::Box(b));
                        kinds.extend(beside[b][1].iter().map(|&s| Kind::Stub(s)));
                    }
                };
                if ALONG[h] > 0.0 {
                    side.iter().for_each(&mut add)
                } else {
                    side.iter().rev().for_each(&mut add)
                }
                if labels && h == 2 {
                    let band = self.bands_at[r];
                    if self.bands_at.get(r + 1) != Some(&band) {
                        kinds.push(Kind::Label(band));
                    }
                }
                let row = (from, from + kinds.len());
                for kind in kinds {
                    let n = items.len();
                    let key = match kind {
                        Kind::Box(b) => {
                            box_item[b] = n;
                            b
                        }
                        Kind::Label(b) => boxes + b,
                        Kind::Stub(s) => {
                            stubs[s].item = Some(n);
                            boxes + bands + stubs[s].tie * 2 + stubs[s].inward as usize
                        }
                        Kind::Lane(t) => {
                            lane_item.insert((t, r), n);
                            boxes + bands + self.ties.len() * 2 + t * rings + r
                        }
                    };
                    items.push(Item { kind, ring: r, half: h, row, key });
                }
                row_of[h] = row;
            }
            rows.push(row_of);
        }
        let pass = |s: usize| Pass { ring: ring_of[stubs[s].of], half: stubs[s].half, item: stubs[s].item, stub: Some(s) };
        let ways: Vec<Vec<Pass>> = ties
            .iter()
            .enumerate()
            .map(|(n, &t)| {
                let mut w = vec![pass(2 * n)];
                w.extend(lanes[t].iter().rev().map(|&(r, h)| Pass {
                    ring: r,
                    half: h,
                    item: Some(lane_item[&(t, r)]),
                    stub: None,
                }));
                w.push(pass(2 * n + 1));
                w
            })
            .collect();
        // where a neighbour along the link pulls to
        let toward = |n: usize, k: usize, m: usize| {
            let (c, e) = (&ways[n], &self.ties[ties[n]]);
            let (a, b) = (c[k], c[m]);
            if a.half == b.half {
                return Pull::To(b);
            }
            let l = c.len() - 1;
            let u = |j: usize| e.u[l - j].floor();
            let t = (ROUND * e.turns[l - k.max(m)]) as f64;
            let way = if m > k { u(m) - (u(k) + t) } else { u(m) + t - u(k) };
            let sign = if way > 0.0 {
                1.0
            } else if way < 0.0 {
                -1.0
            } else {
                0.0
            };
            Pull::Corner(sign * ALONG[a.half], a.ring, a.half % 2)
        };
        let mut pulls = vec![vec![]; items.len()];
        for b in 0..boxes {
            pulls[box_item[b]] = ends[b]
                .iter()
                .map(|&s| {
                    if stubs[s].inward {
                        (toward(s / 2, 0, 1), Some(s))
                    } else {
                        (toward(s / 2, ways[s / 2].len() - 1, ways[s / 2].len() - 2), Some(s))
                    }
                })
                .collect();
        }
        for (n, w) in ways.iter().enumerate() {
            for (k, p) in w.iter().enumerate() {
                if let Some(i) = p.item {
                    if k > 0 {
                        pulls[i].push((toward(n, k, k - 1), None));
                    }
                    if k + 1 < w.len() {
                        pulls[i].push((toward(n, k, k + 1), None));
                    }
                }
            }
        }
        Plan {
            items,
            rows,
            stubs,
            ties,
            ways,
            ring_of,
            half_of,
            box_item,
            nodes,
            ends,
            pulls,
            keys: boxes + bands + self.ties.len() * (2 + rings),
        }
    }
}
