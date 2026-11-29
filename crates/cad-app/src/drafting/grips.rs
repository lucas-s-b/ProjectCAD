//! Hot grips (CADCraft / AutoCAD): the Select tool shows grips at the snap points of the selected entities. Ctrl+click
//! on a grip makes it hot (a plain click or drag keeps selecting and moving, as before grips); Space cycles Stretch, Move, Rotate, Scale and Mirror; the next click applies the edit to the
//! whole selection with the hot grip as the base point. Esc cancels. Ctrl+dragging a grip stretches at once.
use crate::app::CadApp;
use cad_document::{Command, EntityId};
use cad_geometry::snap::{SnapKind, snap_points};
use cad_geometry::xform::{mirror_across, rotation_about, scale_about};
use cad_geometry::{DVec2, Shape};
use eframe::egui::{self, Color32, Stroke, StrokeKind};

/// Pixels from a grip that still pick it.
const GRIP_PICK: f32 = 6.0;
/// Most grips drawn and picked, so a large selection stays fast.
const MAX_GRIPS: usize = 400;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum GripMode {
    #[default]
    Stretch,
    Move,
    Rotate,
    Scale,
    Mirror,
}

impl GripMode {
    pub fn next(self) -> GripMode {
        match self {
            GripMode::Stretch => GripMode::Move,
            GripMode::Move => GripMode::Rotate,
            GripMode::Rotate => GripMode::Scale,
            GripMode::Scale => GripMode::Mirror,
            GripMode::Mirror => GripMode::Stretch,
        }
    }
}

/// The hot grip: its point and the edit it makes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct HotGrip {
    pub base: DVec2,
    pub mode: GripMode,
}

/// The grip points of the selection: endpoints, midpoints and centres of each selected entity.
pub fn points(app: &CadApp) -> Vec<DVec2> {
    let mut out: Vec<DVec2> = Vec::new();
    for e in app.selection.iter().filter_map(|id| app.doc.get(*id)) {
        for s in snap_points(&e.shape) {
            if matches!(s.kind, SnapKind::Endpoint | SnapKind::Midpoint | SnapKind::Center) && !out.contains(&s.point) {
                out.push(s.point);
            }
        }
        if out.len() >= MAX_GRIPS {
            out.truncate(MAX_GRIPS);
            break;
        }
    }
    out
}

/// The grip under the screen position, if any.
pub fn at(app: &CadApp, rect: egui::Rect, pos: egui::Pos2) -> Option<DVec2> {
    points(app)
        .into_iter()
        .map(|p| (p, app.cam2d.world_to_screen(rect, p).distance(pos)))
        .filter(|(_, d)| *d <= GRIP_PICK)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
}

/// Each selected entity as the grip edit would leave it with the cursor at `target`; the error text of the first
/// shape the edit cannot take.
pub fn edited(app: &CadApp, grip: HotGrip, target: DVec2) -> Result<Vec<(EntityId, Shape)>, String> {
    let d = target - grip.base;
    let m = match grip.mode {
        GripMode::Stretch => None,
        GripMode::Move => Some(cad_geometry::DAffine2::from_translation(d)),
        GripMode::Rotate => Some(rotation_about(grip.base, d.to_angle())),
        // As AutoCAD: the scale factor is the distance from the base point, in drawing units.
        GripMode::Scale if d.length() > 1e-9 => Some(scale_about(grip.base, d.length())),
        GripMode::Mirror if d.length() > 1e-9 => Some(mirror_across(grip.base, d.normalize())),
        GripMode::Scale | GripMode::Mirror => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for e in app.selection.iter().filter_map(|id| app.doc.get(*id)) {
        let shape = match &m {
            // Only the points at the grip move: a tiny window round it. A midpoint or centre grip is no vertex, so
            // the entity it belongs to moves whole, as in AutoCAD.
            None => cad_geometry::edit::stretch(&e.shape, |p| p.distance(grip.base) <= 1e-6, d).or_else(|| {
                snap_points(&e.shape).iter().any(|s| s.point.distance(grip.base) <= 1e-6).then(|| {
                    let mut s = e.shape.clone();
                    s.translate(d.extend(0.0));
                    s
                })
            }),
            Some(m) => match e.shape.transformed(m) {
                Ok(s) => Some(s),
                Err(err) => return Err(format!("{}: {err}", e.name)),
            },
        };
        if let Some(shape) = shape {
            out.push((e.id, shape));
        }
    }
    Ok(out)
}

/// Applies the hot grip with the cursor at `target`, as one undo step, and cools the grip.
pub fn apply(app: &mut CadApp, target: DVec2) {
    let Some(grip) = app.grip.take() else { return };
    match edited(app, grip, target) {
        Ok(shapes) => {
            let cmds: Vec<Command> = shapes.into_iter().map(|(id, shape)| Command::SetShape { id, shape }).collect();
            let pinned = app.selection.clone();
            app.exec_pinned(cmds, &pinned);
            if app.status.is_empty() {
                app.status = format!("Grip {:?}", grip.mode);
            }
        }
        Err(e) => app.status = e,
    }
}

/// Grips of the selection, the hot one filled red with its mode, and a ghost of the edit at the cursor.
pub fn draw(app: &CadApp, painter: &egui::Painter, rect: egui::Rect, cursor: DVec2) {
    let blue = Color32::from_rgb(80, 140, 255);
    for p in points(app) {
        let r = egui::Rect::from_center_size(app.cam2d.world_to_screen(rect, p), egui::vec2(7.0, 7.0));
        if app.grip.is_some_and(|g| g.base == p) {
            painter.rect_filled(r, 0.0, Color32::from_rgb(230, 60, 60));
        } else {
            painter.rect_stroke(r, 0.0, Stroke::new(1.5, blue), StrokeKind::Middle);
        }
    }
    let Some(grip) = app.grip else { return };
    if let Ok(shapes) = edited(app, grip, cursor) {
        for (_, s) in &shapes {
            crate::drafting::view2d::draw_shape(app, painter, rect, s, Stroke::new(1.0, Color32::from_rgb(120, 200, 255)));
        }
    }
    let at = app.cam2d.world_to_screen(rect, grip.base);
    let text = format!("{:?}  (Space: next, click: apply, Esc: cancel)", grip.mode);
    painter.text(at + egui::vec2(10.0, 10.0), egui::Align2::LEFT_TOP, text, egui::FontId::proportional(12.0), Color32::from_rgb(230, 90, 90));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_cycle_back_to_stretch() {
        let mut m = GripMode::Stretch;
        for _ in 0..5 {
            m = m.next();
        }
        assert_eq!(m, GripMode::Stretch);
        assert_eq!(GripMode::Stretch.next(), GripMode::Move);
    }
}
