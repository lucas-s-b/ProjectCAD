//! Selection tools found in other CAD programs: Explode (rectangles and polylines into lines), Overkill (remove
//! exact duplicates), layer isolation and Measure (lengths and areas, written to the status line and Output).
use crate::app::CadApp;
use cad_document::{Command, ConstraintId, Entity, EntityId};
use cad_geometry::{DVec2, Shape};
use std::collections::BTreeSet;

/// The lines a rectangle or polyline breaks into; None for any other shape.
pub fn explode(shape: &Shape) -> Option<Vec<Shape>> {
    let pts: Vec<DVec2> = match shape {
        // A block reference breaks into its placed shapes; attribute values become plain texts.
        Shape::Insert { shapes, .. } => return Some(shapes.clone()),
        Shape::Rect { min, max } => vec![*min, DVec2::new(max.x, min.y), *max, DVec2::new(min.x, max.y), *min],
        Shape::Polyline { points, closed } if points.len() >= 2 => {
            let mut p = points.clone();
            if *closed {
                p.push(points[0]);
            }
            p
        }
        _ => return None,
    };
    Some(pts.windows(2).filter(|w| w[0] != w[1]).map(|w| Shape::Line { a: w[0], b: w[1] }).collect())
}

/// The ids whose shape, layer and construction flag equal an earlier entity's: the later copies of each duplicate.
pub fn duplicates<'a>(entities: impl IntoIterator<Item = &'a Entity>) -> Vec<EntityId> {
    let mut seen: Vec<&Entity> = Vec::new();
    let mut out = Vec::new();
    for e in entities {
        if seen.iter().any(|s| s.shape == e.shape && s.layer == e.layer && s.construction == e.construction) {
            out.push(e.id);
        } else {
            seen.push(e);
        }
    }
    out
}

/// (length, enclosed area) of a 2D shape; None where it has none.
pub fn measure(shape: &Shape) -> (Option<f64>, Option<f64>) {
    use std::f64::consts::PI;
    match shape {
        Shape::Line { a, b } => (Some(a.distance(*b)), None),
        Shape::Circle { radius: r, .. } => (Some(2.0 * PI * r), Some(PI * r * r)),
        Shape::Rect { min, max } => {
            let d = *max - *min;
            (Some(2.0 * (d.x.abs() + d.y.abs())), Some((d.x * d.y).abs()))
        }
        Shape::Arc { radius, sweep, .. } => (Some(radius * sweep.abs()), None),
        Shape::Ellipse { rx, ry, .. } => {
            // Ramanujan's second approximation: relative error under 1e-9 below an axis ratio of 5.
            let h = ((rx - ry) / (rx + ry)).powi(2);
            (Some(PI * (rx + ry) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()))), Some(PI * rx * ry))
        }
        Shape::Polyline { points, closed } => {
            let mut len: f64 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
            if !*closed {
                return (Some(len), None);
            }
            if let (Some(f), Some(l)) = (points.first(), points.last()) {
                len += f.distance(*l);
            }
            let n = points.len();
            let twice: f64 = (0..n).map(|i| points[i].perp_dot(points[(i + 1) % n])).sum();
            (Some(len), Some(twice.abs() / 2.0))
        }
        _ => (None, None),
    }
}

impl CadApp {
    fn remove_cmds(&self, ids: &[EntityId]) -> Vec<Command> {
        let constraints: BTreeSet<ConstraintId> = ids.iter().flat_map(|id| self.doc.constraints_of(*id)).collect();
        constraints.into_iter().map(Command::RemoveConstraint).chain(ids.iter().map(|id| Command::Remove(*id))).collect()
    }

    /// Replaces each selected rectangle and polyline by its lines, as one undo step.
    pub fn explode_selection(&mut self) {
        let mut gone = Vec::new();
        let mut added = Vec::new();
        for e in self.selection.iter().filter_map(|id| self.doc.get(*id)) {
            let Some(lines) = explode(&e.shape) else { continue };
            gone.push(e.id);
            added.extend(lines.into_iter().map(|shape| (shape, e.layer, e.sketch, e.construction)));
        }
        if gone.is_empty() {
            self.status = "Explode: select rectangles, polylines or blocks".into();
            return;
        }
        let mut cmds = self.remove_cmds(&gone);
        let mut ids = Vec::new();
        for (shape, layer, sketch, construction) in added {
            let id = self.doc.alloc_id();
            ids.push(id);
            let name = format!("{} {}", shape.kind(), id);
            cmds.push(Command::Add(Entity { id, name, shape, layer, sketch, construction, group: None, meta: Default::default(), order: 0, width: 0.0 }));
        }
        self.exec(cmds);
        self.status = format!("Exploded {} entities into {} shapes", gone.len(), ids.len());
        self.set_selection(ids);
    }

    /// Removes exact duplicates in the active sketch, as one undo step.
    pub fn overkill(&mut self) {
        let dupes = duplicates(self.doc.entities_in(self.sketch));
        if !dupes.is_empty() {
            self.exec(self.remove_cmds(&dupes));
        }
        self.status = format!("Overkill: removed {} duplicates", dupes.len());
    }

    /// Hides every layer but those of the selection; `restore_layers` shows them again.
    pub fn isolate_layers(&mut self) {
        let keep: BTreeSet<_> = self.selection.iter().filter_map(|id| self.doc.get(*id)).map(|e| e.layer).collect();
        let Some(&first) = keep.iter().next() else {
            self.status = "Isolate layers: select something first".into();
            return;
        };
        let layers: Vec<_> = self.doc.layers().cloned().collect();
        if self.layer_iso.is_none() {
            self.layer_iso = Some(layers.iter().map(|l| (l.id, l.visible)).collect());
        }
        let cmds = layers
            .into_iter()
            .filter(|l| l.visible != keep.contains(&l.id))
            .map(|mut l| {
                l.visible = keep.contains(&l.id);
                Command::SetLayer(l)
            })
            .collect();
        self.exec(cmds);
        // The current layer must stay drawable.
        self.layer = first;
        self.status = format!("Isolated {} layers", keep.len());
    }

    pub fn restore_layers(&mut self) {
        let Some(saved) = self.layer_iso.take() else { return };
        let cmds = saved
            .into_iter()
            .filter_map(|(id, visible)| self.doc.layer(id).filter(|l| l.visible != visible).map(|l| (l.clone(), visible)))
            .map(|(mut l, visible)| {
                l.visible = visible;
                Command::SetLayer(l)
            })
            .collect();
        self.exec(cmds);
        self.status = "Layers restored".into();
    }

    /// Moves the selection to the current layer (CADCraft LAYCUR), as one undo step.
    pub fn selection_to_current_layer(&mut self) {
        let layer = self.layer;
        let cmds: Vec<Command> = self
            .selection
            .iter()
            .filter(|id| self.doc.get(**id).is_some_and(|e| e.layer != layer))
            .map(|id| Command::SetEntityLayer { id: *id, layer })
            .collect();
        let n = cmds.len();
        self.exec(cmds);
        self.status = format!("Moved {n} entities to the current layer");
    }

    /// Puts the selection on top of (`front`) or under every other entity of the sketch (CADCraft DRAWORDER).
    pub fn draw_order(&mut self, front: bool) {
        let orders = self.doc.entities_in(self.sketch).filter(|e| !self.selection.contains(&e.id)).map(|e| e.order);
        let edge = if front { orders.max().map_or(0, |o| o + 1) } else { orders.min().map_or(0, |o| o - 1) };
        let cmds: Vec<Command> = self.selection.iter().map(|id| Command::SetOrder { id: *id, order: edge }).collect();
        if cmds.is_empty() {
            self.status = "Draw order: select something first".into();
            return;
        }
        self.exec(cmds);
        self.status = if front { "Brought to front".into() } else { "Sent to back".into() };
    }

    /// Writes the length and area of the selection, each and in total, to the status line.
    pub fn measure_selection(&mut self) {
        let s = *self.doc.settings();
        let (mut len, mut area, mut n) = (0.0, 0.0, 0);
        for e in self.selection.iter().filter_map(|id| self.doc.get(*id)) {
            let (l, a) = measure(&e.shape);
            if l.is_some() || a.is_some() {
                n += 1;
            }
            len += l.unwrap_or(0.0);
            area += a.unwrap_or(0.0);
        }
        let u = s.units.suffix();
        let k = s.units.mm_per_unit();
        self.status = if n == 0 {
            "Measure: select lines, curves or closed shapes".into()
        } else {
            format!("Measure ({n}): length {} {u}, area {:.*} {u}\u{b2}", s.format_length(len), s.precision as usize, area / (k * k))
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explodes_rect_and_closed_polyline() {
        let r = explode(&Shape::rect(DVec2::ZERO, DVec2::new(2.0, 1.0))).unwrap();
        assert_eq!(r.len(), 4);
        assert_eq!(r[1], Shape::Line { a: DVec2::new(2.0, 0.0), b: DVec2::new(2.0, 1.0) });
        let p = Shape::Polyline { points: vec![DVec2::ZERO, DVec2::X, DVec2::Y], closed: true };
        assert_eq!(explode(&p).unwrap().len(), 3);
        assert!(explode(&Shape::Circle { center: DVec2::ZERO, radius: 1.0 }).is_none());
    }

    #[test]
    fn measures_lengths_and_areas() {
        let (l, a) = measure(&Shape::rect(DVec2::ZERO, DVec2::new(3.0, 2.0)));
        assert_eq!((l, a), (Some(10.0), Some(6.0)));
        let tri = Shape::Polyline { points: vec![DVec2::ZERO, DVec2::new(4.0, 0.0), DVec2::new(0.0, 3.0)], closed: true };
        assert_eq!(measure(&tri), (Some(12.0), Some(6.0)));
        let (l, _) = measure(&Shape::Ellipse { center: DVec2::ZERO, rx: 2.0, ry: 2.0, angle: 0.0 });
        assert!((l.unwrap() - 4.0 * std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn finds_later_duplicates_only() {
        let e = |id, x| Entity {
            id,
            name: String::new(),
            shape: Shape::Line { a: DVec2::ZERO, b: DVec2::new(x, 0.0) },
            layer: 0,
            sketch: 0,
            construction: false,
            group: None,
            meta: Default::default(),
            order: 0,
            width: 0.0,
        };
        let v = [e(1, 1.0), e(2, 2.0), e(3, 1.0), e(4, 1.0)];
        assert_eq!(duplicates(&v), vec![3, 4]);
    }
}
