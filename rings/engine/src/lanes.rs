//! How deep in the room between two rings each link has its level piece, so that nothing jumps while the picture glides.
//!
//! At rest two links that come beside each other on a side stand a whole lane apart, and a link that goes straight takes no lane. Asked
//! anew in every frame that would take or give a whole lane at once, and all that lies further out would jump by it. So each room remembers
//! for every pair how much of a lane there was between the two at either end of the glide, and in a frame this share goes evenly from the
//! one to the other. It is held between two bounds that hang on the frame's own places without a jump: never less than keeps the two bent
//! links off each other, and never more than the way the two have come beside each other allows.

use crate::order::ALONG;
use crate::turns::Leg;

const INF: f64 = f64::INFINITY;
/// Two links on a slant beside each other keep at least this part of their distance.
const KEEP: f64 = 0.8;
/// At rest two links have a whole lane between them from so many lanes beside each other on. Links often stand exactly one lane apart, and
/// without this the last bit of a sum would decide.
const SOON: f64 = 0.3;

/// Two whose level pieces end so many lanes from each other know nothing of each other.
const FAR: f64 = 40.0;
const EARLY: f64 = 0.7;
/// After this part of a glide its frames need no longer be as the picture they come from.
const AMID: f64 = 0.15;

/// Two links on one side of a room.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pair {
    /// The two ties and the side.
    key: u64,
    /// Of a lane between them.
    share: f64,
    /// How far they came beside each other, in lanes.
    far: f64,
    /// How far their level pieces lie over each other, in lanes; below nothing where they end before.
    over: f64,
    /// How much the one pushes the other further in.
    push: f64,
}

/// What a room remembers.
#[derive(Clone, Debug, Default)]
pub struct Held {
    /// Growing by key.
    pairs: Vec<Pair>,
    /// By tie, growing: the share of its ground towards the rings, how far it goes sideways, in lanes, and whether against the coordinate.
    grounds: Vec<(usize, f64, f64, bool)>,
}
impl Held {
    fn pair(&self, key: u64) -> Pair {
        self.pairs.binary_search_by(|p| p.key.cmp(&key)).map_or(Pair { key, over: -FAR, ..Pair::default() }, |i| self.pairs[i])
    }
    fn ground(&self, tie: usize) -> (f64, f64) {
        self.grounds.binary_search_by(|p| p.0.cmp(&tie)).map_or((0.0, 0.0), |i| (self.grounds[i].1, self.grounds[i].2))
    }
    /// Whether it goes sideways against the coordinate.
    fn back(&self, tie: usize) -> Option<bool> {
        self.grounds.binary_search_by(|p| p.0.cmp(&tie)).ok().map(|i| self.grounds[i].3)
    }
    /// Whether the link had a place of its own in this room.
    pub fn knows(&self, tie: usize) -> bool {
        self.ground(tie).0 > 0.0
    }
}

#[derive(Clone, Copy)]
pub struct Between<'a> {
    pub from: &'a Held,
    pub to: &'a Held,
    pub part: f64,
}
impl Between<'_> {
    /// Evenly from the one end to the other, and near nothing where the two have come less far than at the end that asks for it. An end where
    /// they were not known says nothing.
    fn share(&self, ends: [(f64, f64); 2], known: [bool; 2], far: f64) -> f64 {
        let [a, b] = match known {
            [true, false] => [ends[0]; 2],
            [false, true] => [ends[1]; 2],
            _ => ends,
        };
        let v = a.0 + (b.0 - a.0) * self.part;
        let full = [a, b].iter().filter(|e| e.0 > 0.0).map(|e| e.1).fold(3.0, f64::min);
        if full > 0.0 { v * (far / full).min(1.0) } else { v }
    }
    /// How much the one of two pushes the other further in. Where they will come to lie over each other it begins with the glide and is whole
    /// when they do, as far as the two ends tell; they would else go all their way in the moment they meet.
    fn push(&self, [a, b]: [Pair; 2], known: [bool; 2]) -> f64 {
        if known != [true; 2] {
            return 0.0;
        }
        // the part of the glide in which the one that is not yet, or no longer, over the other comes there; somewhat before, since not all goes
        // evenly on the way
        let meet = |from: &Pair, to: &Pair| (EARLY * -from.over / (to.over - from.over)).clamp(1e-3, 1.0);
        let whole = |p: &Pair| p.push >= 1.0;
        match (whole(&a), whole(&b)) {
            (false, true) if a.over < 0.0 && b.over > 0.0 => a.push + (1.0 - a.push) * (self.part / meet(&a, &b)).min(1.0),
            (true, false) if b.over < 0.0 && a.over > 0.0 => {
                b.push + (1.0 - b.push) * ((1.0 - self.part) / meet(&b, &a)).min(1.0)
            }
            _ => a.push + (b.push - a.push) * self.part,
        }
    }
}

/// The least part of its width that a link keeps beside another, however near.
const THIN: f64 = 0.35;

/// One leg as the room sees it.
pub struct Lane {
    pub leg: Leg,
    pub tie: usize,
    /// It counts: its layer is there, and it goes sideways now or at an end of the glide; and it was, or will be, there at either end.
    pub there: bool,
    pub known: [bool; 2],
    /// For one that does not go sideways here: whether it goes back in the picture this one is mixed with.
    pub back: Option<bool>,
}

pub struct Laid {
    /// By lane, how deep it lies on each side, from the outer ring inwards.
    pub deep: Vec<[f64; 4]>,
    /// The distance each keeps on its level piece, and the one the bent links have there.
    pub near: Vec<f64>,
    pub wide: Vec<f64>,
    /// The distances of the upright pieces before and after it, where another one ends beside them.
    pub comes: Vec<f64>,
    pub goes: Vec<f64>,
    /// The same for the bent links there: how near they are where the two go beside each other for long.
    pub slim: Vec<[f64; 2]>,
    pub high: [f64; 4],
    pub held: Held,
}

/// The part of a side that a leg covers with its level piece.
fn span(l: &Leg, h: usize) -> Option<(f64, f64)> {
    let p = &l.run;
    if p.corners == 0 {
        return (p.ha == h).then(|| (p.a.min(p.b), p.a.max(p.b)));
    }
    let with = p.way as f64 * ALONG[h] > 0.0;
    if h == p.ha {
        Some(if with { (p.a, INF) } else { (-INF, p.a) })
    } else if h == p.hb {
        Some(if with { (-INF, p.b) } else { (p.b, INF) })
    } else {
        (p.corners == 2 && (p.ha as i32 + p.way).rem_euclid(4) as usize == h).then_some((-INF, INF))
    }
}

/// The least share of a lane for two links that came `o` lanes beside each other and have `h` lanes of height to slant in.
fn least(o: f64, h: f64) -> f64 {
    if o <= 0.0 {
        return 0.0;
    }
    if o > 1e4 {
        return KEEP;
    }
    ((KEEP * o.hypot(h) - h) / o).max(0.05 * (o - 1.0).clamp(0.0, 1.0))
}

/// The links with a level piece on a side, from the outer ring inwards. Those that begin here come in from outside and lie furthest out, those
/// that end here leave inwards and lie furthest in; the others are between. So whatever two of them do, no more than one of them cuts the other
/// for it, and the order hangs on where a link stands in its row alone: it stays while the places move. Of two that go sideways on this side
/// alone the further on in their direction lies further out; of two that go against each other always the one along the coordinate, for were it
/// chosen by the places, the two would change their depths in the midst of a glide.
fn outside_in(lanes: &[Lane], h: usize) -> Vec<usize> {
    let mut list: Vec<(u8, bool, f64, usize)> = lanes
        .iter()
        .enumerate()
        .filter(|(_, l)| span(&l.leg, h).is_some())
        .map(|(i, l)| {
            let p = &l.leg.run;
            let (kind, back, v) = if p.corners == 0 {
                (2, l.back.unwrap_or(p.b < p.a), p.a)
            } else {
                let back = p.way as f64 * ALONG[h] < 0.0;
                if h == p.ha {
                    (0, back, p.a)
                } else if h == p.hb {
                    (3, back, p.b)
                } else {
                    (1, p.way < 0, p.way as f64 * ALONG[p.ha] * p.a)
                }
            };
            (kind, back, if back && kind != 1 { v } else { -v }, i)
        })
        .collect();
    list.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
    list.into_iter().map(|l| l.3).collect()
}

fn key(a: usize, b: usize, h: usize) -> u64 {
    ((a.min(b) as u64) << 34) | ((a.max(b) as u64) << 2) | h as u64
}

/// `none[h]`: how high the room is on a side without any link; `ground`: from a ring to the middle of a link of no width.
pub fn lay(lanes: &[Lane], none: [f64; 4], ground: f64, between: Option<Between>) -> Laid {
    let n = lanes.len();
    let widths: Vec<f64> = lanes.iter().map(|l| l.leg.run.w).collect();
    let mut l = Laid {
        deep: vec![[0.0; 4]; n],
        near: widths.clone(),
        wide: widths,
        comes: vec![INF; n],
        goes: vec![INF; n],
        slim: vec![[INF; 2]; n],
        high: none,
        held: Held::default(),
    };
    let spans: Vec<[Option<(f64, f64)>; 4]> = lanes.iter().map(|l| [0, 1, 2, 3].map(|h| span(&l.leg, h))).collect();
    let long = |i: usize| spans[i].iter().flatten().map(|s| s.1 - s.0).fold(0.0, f64::max);
    let share: Vec<f64> = (0..n)
        .map(|i| {
            if !lanes[i].there {
                return 0.0;
            }
            let (tie, far) = (lanes[i].tie, (long(i) / lanes[i].leg.run.w).min(1e6));
            let v =
                between.map_or((far / SOON).min(1.0), |b| b.share([b.from.ground(tie), b.to.ground(tie)], lanes[i].known, far));
            let run = &lanes[i].leg.run;
            l.held.grounds.push((tie, v, far, run.corners == 0 && run.b < run.a));
            v
        })
        .collect();
    // how far from both ends of a glide a frame is, 0 to 1: at the ends it must be as the picture that rests there
    let amid = between.map_or(0.0, |b| (b.part.min(1.0 - b.part) / AMID).clamp(0.0, 1.0));
    // goes straight for a moment, from the one way sideways to the other
    let turned: Vec<bool> = lanes
        .iter()
        .map(|l| between.is_some_and(|b| matches!((b.from.back(l.tie), b.to.back(l.tie)), (Some(x), Some(y)) if x != y)))
        .collect();
    for h in 0..4 {
        let half = none[h] / 2.0;
        let edge = |i: usize| half + (ground + lanes[i].leg.run.w / 2.0 - half) * share[i];
        // how far two are to stand from each other, as a share of their distance, which is told too; how far they are beside each other, in lanes,
        // and along each other
        let apart = |i: usize, j: usize| {
            let (Some(s), Some(t)) = (spans[i][h], spans[j][h]) else { return None };
            let w = (lanes[i].leg.run.w + lanes[j].leg.run.w) / 2.0;
            let along = s.1.min(t.1) - s.0.max(t.0);
            let o = ((along + w).min(s.1 - s.0).min(t.1 - t.0) / w).min(1e6);
            if between.is_none() && along + w <= 0.0 || between.is_some() && o <= 0.0 {
                return None;
            }
            let r = match &between {
                None => (o / SOON).min(1.0),
                Some(b) => {
                    let k = key(lanes[i].tie, lanes[j].tie, h);
                    let of = |p: Pair| (p.share, p.far);
                    b.share([of(b.from.pair(k)), of(b.to.pair(k))], [0, 1].map(|n| lanes[i].known[n] && lanes[j].known[n]), o)
                        .max(least(o, half * 2.0 / w))
                }
            };
            Some((r, w, o, along))
        };
        let order: Vec<usize> = outside_in(lanes, h).into_iter().filter(|&i| lanes[i].there).collect();
        for (m, &i) in order.iter().enumerate() {
            let mut deep = edge(i);
            for &j in &order[..m] {
                let (Some(s), Some(t)) = (spans[i][h], spans[j][h]) else { continue };
                let (p, q) = (&lanes[j].leg.run, &lanes[i].leg.run);
                let k = key(lanes[i].tie, lanes[j].tie, h);
                let w = (p.w + q.w) / 2.0;
                let over = ((s.1.min(t.1) - s.0.max(t.0)) / w).min(1e6);
                let known = [0, 1].map(|n| lanes[i].known[n] && lanes[j].known[n]);
                let apart = apart(i, j);
                let r = apart.map_or(0.0, |a| a.0);
                // two whose level pieces end beside each other need not lie over each other: the less they do the less the one pushes the other,
                // else it would let go of it all at once. In a glide this goes as slowly as they come nearer: over as many lanes as it is pushed
                let push = if apart.is_some() { (over + 1.0).clamp(0.0, 1.0) } else { 0.0 };
                let lanes_in = 1.0 + ((l.deep[j][h] + r * w - edge(i)) / w - 1.0).max(0.0) * amid;
                let mut soon = between.map_or(0.0, |b| b.push([b.from.pair(k), b.to.pair(k)], known)).max(push);
                if amid > 0.0 {
                    soon = soon.max((1.0 + over / lanes_in).clamp(0.0, 1.0) * amid);
                }
                if turned[j] {
                    // it changes its side among the others while it has no length: just then it pushes none
                    soon *= 1.0 - amid * (1.0 - (t.1 - t.0) / (w * lanes_in)).max(0.0);
                }
                if over > -FAR {
                    l.held.pairs.push(Pair { key: k, share: r, far: apart.map_or(0.0, |a| a.2), over, push: soon });
                }
                deep = deep.max(edge(i) + (l.deep[j][h] + r * w - edge(i)) * soon);
                let Some((r, w, o, along)) = apart else { continue };
                // what there is between two is shared by their widths, else a wide link would be thin beside a thin one
                let part = |v: &mut f64, i: usize, share: f64| *v = v.min(share * lanes[i].leg.run.w);
                let across = (p.a - q.b).abs();
                if push < 1.0 && p.ha == h && q.hb == h && across < w {
                    part(&mut l.comes[j], j, across / w);
                    part(&mut l.goes[i], i, across / w);
                }
                // of two that change places the outer leaves inwards where the other comes in: there they cross in their bends
                let across = (p.b - q.a).abs();
                if p.hb == h && q.ha == h && across < w {
                    part(&mut l.goes[j], j, across / w);
                    part(&mut l.comes[i], i, across / w);
                }
                if along > 0.0 {
                    // in a glide where they only begin to go beside each other they begin to be nearer
                    let r = r + (1.0 - r) * (1.0 - along / w).max(0.0) * amid;
                    part(&mut l.near[i], i, r);
                    part(&mut l.near[j], j, r);
                }
                let high = half * 2.0 / w;
                let c = if o > 1e4 { r } else { r.max((high + r * o) / o.hypot(high)) };
                part(&mut l.wide[i], i, c);
                part(&mut l.wide[j], j, c);
            }
            l.deep[i][h] = deep;
            l.high[h] = l.high[h].max(deep + edge(i));
            // and where the two lie far from each other in depth they go beside each other for long, too near: there both are thin
            for &j in &order[..m] {
                let (p, q) = (&lanes[j].leg.run, &lanes[i].leg.run);
                let (w, across) = ((p.w + q.w) / 2.0, (p.b - q.a).abs());
                if p.hb == h && q.ha == h && across < w {
                    let much = (((deep - l.deep[j][h]) / w - 1.0) / 1.5).clamp(0.0, 1.0);
                    let thin = 1.0 - (1.0 - (across / w).max(THIN)) * much;
                    l.slim[j][1] = l.slim[j][1].min(thin * p.w);
                    l.slim[i][0] = l.slim[i][0].min(thin * q.w);
                }
            }
        }
        // what does not count takes no room and gives no way: it lies between those beside it and keeps no distance of its own yet
        let all = outside_in(lanes, h);
        for (m, &i) in all.iter().enumerate().filter(|(_, i)| !lanes[**i].there) {
            // one that ends before it begins holds it the less the further off it ends, else it would let go of it all at once
            let beside = |j: usize| {
                let (s, t) = (spans[i][h]?, spans[j][h]?);
                let w = (lanes[i].leg.run.w + lanes[j].leg.run.w) / 2.0;
                lanes[j].there.then(|| (l.deep[j][h], w - (s.0.max(t.0) - s.1.min(t.1) - w).max(0.0)))
            };
            let out = all[..m].iter().filter_map(|&j| beside(j)).map(|(d, w)| d + w).fold(0.0, f64::max);
            let low = all[m..].iter().filter_map(|&j| beside(j)).map(|(d, w)| d - w).fold(INF, f64::min);
            l.deep[i][h] = if out > low { (out + low) / 2.0 } else { half.clamp(out, low) };
            l.near[i] = 0.0;
        }
    }
    l.held.pairs.sort_by(|a, b| a.key.cmp(&b.key).then(b.share.total_cmp(&a.share)));
    l.held.pairs.dedup_by_key(|p| p.key);
    l.held.grounds.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    l.held.grounds.dedup_by_key(|p| p.0);
    l
}
