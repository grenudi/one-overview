//! What is seen at a moment: the end picture at rest, or one on the way from what was drawn last to the end picture.

use crate::end::{How, Links, links, look, most, whole};
use crate::focus::{Drawn, Focus, Hold, Lean, Seen};
use crate::marks;
use crate::order::Plan;
use crate::place::{Fit, Picture, Rect, ring_between};
use crate::rows::Rows;
use crate::sizes::{self, grown, layers_between, mixed};
use std::sync::Arc;

#[derive(Clone)]
pub struct Frame {
    pub at: f64,
    pub kept: usize,
    pub room: [f64; 2],
    pub plan: Arc<Plan>,
    pub picture: Arc<Picture>,
    pub links: Arc<Links>,
    pub k: f64,
    /// By band.
    pub sizes: Vec<f64>,
    /// The layers from the front to the back.
    pub depth: Vec<usize>,
    pub drawn: Arc<Drawn>,
}

impl Frame {
    fn middle(&self) -> [f64; 2] {
        middle(&self.picture)
    }
    /// Where a point of the picture is in the room.
    pub fn on(&self, p: [f64; 2]) -> [f64; 2] {
        let m = self.middle();
        [0, 1].map(|i| self.room[i] / 2.0 + self.drawn.lean[i] + (p[i] - m[i]) * self.k)
    }
    pub fn rect(&self, r: &Rect) -> Rect {
        let [x, y] = self.on([r.x, r.y]);
        Rect { x, y, w: r.w * self.k, h: r.h * self.k }
    }
    pub fn seen(&self) -> Seen {
        let boxes = &self.picture.boxes;
        Seen {
            kept: self.kept,
            room: self.room,
            at: self.at,
            drawn: self.drawn.clone(),
            boxes: boxes.iter().map(|b| self.rect(&b.at)).collect(),
            says: boxes.iter().map(|b| (b.told > 0.3).then(|| self.rect(&b.says))).collect(),
        }
    }
}

fn middle(p: &Picture) -> [f64; 2] {
    [p.rect.x + p.rect.w / 2.0, p.rect.y + p.rect.h / 2.0]
}

/// Where the picture stands, within the room that is free around it.
fn lean(focus: &Focus, from: [f64; 2], part: f64, p: &Picture, k: f64, room: [f64; 2]) -> [f64; 2] {
    let held = |h: Hold| {
        let (b, m) = (&p.boxes[h.id].at, middle(p));
        let at = [b.x + b.w * h.part[0], b.y + b.h * h.part[1]];
        [0, 1].map(|i| h.at[i] - room[i] / 2.0 - (at[i] - m[i]) * k)
    };
    let to = match focus.leaning {
        Lean::Stays => from,
        Lean::Holds(h) => held(h),
        Lean::Goes(to, _) => [0, 1].map(|i| mixed(from[i], to[i], part)),
    };
    let size = [p.rect.w, p.rect.h];
    [0, 1].map(|i| {
        let free = ((room[i] - size[i] * k) / 2.0).max(0.0);
        to[i].clamp(-free, free)
    })
}

/// None as long as no end picture has come.
pub fn frame(rows: &Rows, focus: &Focus, now: f64, how: How) -> Option<Frame> {
    let end = focus.end.as_ref()?;
    let meant = &end.meant;
    let kept = &rows.kept[meant.kept];
    let depth = meant.layers.depth.clone();
    let part = focus.part(now);
    let (glide, room) = (focus.glide.as_ref().filter(|_| part < 1.0), meant.room);
    let Some(g) = glide else {
        let from = focus.glide.as_ref().map_or_else(|| focus.seen.as_ref().map_or([0.0; 2], |s| s.drawn.lean), |g| g.from.lean);
        let drawn = Drawn {
            turned: meant.turned,
            layers: end.layers.clone(),
            weights: end.weights.clone(),
            owns: end.owns.clone(),
            places: end.places.clone(),
            floor: end.floor,
            common: end.common,
            lean: lean(focus, from, 1.0, &end.picture, end.k, room),
            marks: end.marks.clone(),
        };
        let sizes = sizes::bands(kept.bands(), meant.turned);
        return Some(Frame {
            at: now,
            kept: meant.kept,
            room,
            plan: end.plan.clone(),
            picture: end.picture.clone(),
            links: end.links.clone(),
            k: end.k,
            sizes,
            depth,
            drawn: Arc::new(drawn),
        });
    };
    let a = &g.from;
    let turned = mixed(a.turned, meant.turned, part);
    let layers = layers_between(&a.layers, &end.layers, part);
    let all = |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().zip(b).map(|(&a, &b)| grown(a, b, part)).collect() };
    let (weights, owns, common) = (all(&a.weights, &end.weights), all(&a.owns, &end.owns), grown(a.common, end.common, part));
    let sizes = sizes::bands(kept.bands(), turned);
    let look = look(kept, sizes.clone(), &layers, weights.clone(), owns.clone(), most(common), how);
    let scale = |p: &Picture| common.min(whole(p, room) * 1.004);
    let Fit { picture, k, floor } =
        ring_between(&kept.order, &g.plan, &look, (&a.places, a.floor), (&end.places, end.floor), part, scale);
    let marks: Vec<_> = a.marks.iter().zip(&*end.marks).map(|(a, b)| marks::between(a, b, part)).collect();
    let wishes: Vec<_> = picture.paths.iter().map(|e| marks[e.tie].clone()).collect();
    let links = links(kept, &picture, k, &depth, Some(&wishes));
    let lean = lean(focus, a.lean, part, &picture, k, room);
    let drawn = Drawn {
        turned,
        layers,
        weights,
        owns,
        places: Arc::new(picture.places.clone()),
        floor,
        common,
        lean,
        marks: Arc::new(marks),
    };
    Some(Frame {
        at: now,
        kept: meant.kept,
        room,
        plan: g.plan.clone(),
        picture: Arc::new(picture),
        links: Arc::new(links),
        k,
        sizes,
        depth,
        drawn: Arc::new(drawn),
    })
}
