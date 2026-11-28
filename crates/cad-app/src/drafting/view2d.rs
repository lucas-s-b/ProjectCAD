use crate::app::{CadApp, PickFace, Tool};
use crate::drafting::{view2d_edit, view2d_tools};
use cad_document::{Command, Entity, EntityId, LineType};
use cad_geometry::snap::{grid_snap, object_snap};
use cad_geometry::{DVec2, DVec3, Shape, distance_2d};
use eframe::egui::{self, Color32, PointerButton, Stroke};

const PICK_PIXELS: f64 = 6.0;
const SNAP_PIXELS: f64 = 10.0;
pub(crate) const SELECTED: Color32 = Color32::from_rgb(255, 160, 0);
/// Colour and screen dash pattern (dash, gap) of construction geometry, whatever its layer.
pub const CONSTRUCTION_RGB: [u8; 3] = [120, 120, 160];
const CONSTRUCTION_DASH: [f32; 2] = [6.0, 4.0];

pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    app.view_rect = rect;
    app.snap = None;

    // A running Grab / Rotate / Scale takes the pointer and keys; the view only draws.
    let modal = crate::scene::transform::update(app, ui, rect);
    if !modal {
        crate::scene::navigation::input_2d(app, ui, &resp, rect);
    }
    if let Some(p) = resp.hover_pos() {
        app.cursor_world = app.cam2d.screen_to_world(rect, p);
    }
    let mut cursor = app.cursor_world;
    if !modal {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.points.clear();
            app.op_target = None;
            app.grip = None;
            app.pick_face = PickFace::Off;
            app.tool = Tool::Select;
        }
        match app.tool {
            Tool::Select => select(app, ui, &resp, rect),
            Tool::Trim | Tool::Extend | Tool::Offset | Tool::Fillet | Tool::Chamfer | Tool::Split | Tool::Break | Tool::MatchLayer => {
                view2d_edit::edit_tool(app, ui, &resp, rect)
            }
            _ => cursor = view2d_tools::draw_tool(app, ui, &resp, rect),
        }
    }
    let hovering = !modal && app.settings.ui.hover_highlight && app.drag.is_none() && matches!(app.tool, Tool::Select | Tool::Trim | Tool::Extend | Tool::Offset | Tool::Fillet | Tool::Chamfer | Tool::Split | Tool::Break | Tool::MatchLayer);
    app.hover = if hovering { resp.hover_pos().and_then(|p| pick(app, rect, p)) } else { None };

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(24));
    draw_grid(app, &painter, rect);
    draw_reference(app, &painter, rect);
    crate::drafting::view2d_walls::draw_others(app, &painter, rect);
    crate::drafting::view2d_walls::draw(app, &painter, rect);
    crate::drafting::view2d_walls::draw_rooms(app, &painter, rect);
    let mut drawn: Vec<&Entity> = app.doc.entities_in(app.sketch).filter(|e| app.visible(e)).collect();
    drawn.sort_by_key(|e| (e.order, e.id));
    for e in drawn {
        if matches!(e.shape, Shape::Wall(_) | Shape::Opening(_)) && !e.construction {
            continue;
        }
        let [r, g, b] = if e.construction { CONSTRUCTION_RGB } else { app.color(e) };
        let marked = app.selection.contains(&e.id) || app.op_target.is_some_and(|(id, _)| id == e.id);
        let hovered = !marked && app.hover == Some(e.id);
        let color = if marked {
            SELECTED
        } else if hovered {
            // Half way to white: brighter on any layer colour.
            Color32::from_rgb(r / 2 + 128, g / 2 + 128, b / 2 + 128)
        } else {
            Color32::from_rgb(r, g, b)
        };
        let stroke = Stroke::new(stroke_width(app, e, marked) + if hovered { 1.0 } else { 0.0 }, color);
        let dash = if e.construction { CONSTRUCTION_DASH.to_vec() } else { dash_pixels(app, e) };
        draw_styled(app, &painter, rect, &app.display_shape(e), stroke, &dash);
    }
    if app.show_glyphs {
        crate::drafting::glyphs::draw(app, &painter, rect);
    }
    if app.tool == Tool::Select {
        crate::drafting::grips::draw(app, &painter, rect, cursor);
    }
    view2d_tools::draw_preview(app, &painter, rect, cursor);
    view2d_tools::draw_marker(app, &painter, rect);
    view2d_edit::draw_hint(app, &painter, rect);
    crate::scene::transform::paint(app, &painter, rect);
    let name = app.doc.sketch(app.sketch).map_or("?", |s| s.name.as_str());
    painter.text(
        rect.right_top() + egui::vec2(-8.0, 8.0),
        egui::Align2::RIGHT_TOP,
        format!("Sketch: {name}"),
        egui::FontId::proportional(12.0),
        Color32::from_gray(150),
    );
}

/// Body edges projected onto the active sketch plane; not pickable, not snappable.
// shortcut: edges are recomputed every frame, cache them per document revision when models get large
fn draw_reference(app: &CadApp, painter: &egui::Painter, rect: egui::Rect) {
    let (Ok(plane), Some((_, model))) = (app.sketch_plane(app.sketch), app.model.as_ref()) else { return };
    let project = |p: DVec3| {
        let d = p - plane.origin;
        app.cam2d.world_to_screen(rect, DVec2::new(d.dot(plane.x), d.dot(plane.y)))
    };
    let stroke = Stroke::new(1.0, Color32::from_rgb(70, 70, 80));
    for (_, body) in &model.bodies {
        for [a, b] in body.feature_edges() {
            painter.line_segment([project(a), project(b)], stroke);
        }
    }
}

/// World spacing of the visible grid: a power of 10 with at least 20 px on screen.
pub fn grid_step(zoom: f64) -> f64 {
    10f64.powf((20.0 / zoom).log10().ceil())
}

/// Cursor position in world space after object snap, then grid snap. Sets `app.snap`.
pub fn snapped(app: &mut CadApp, rect: egui::Rect, pos: egui::Pos2, exclude_selection: bool, from: Option<DVec2>) -> DVec2 {
    let zoom = app.cam2d.zoom;
    let world = app.cam2d.screen_to_world(rect, pos);
    let radius = SNAP_PIXELS / zoom;
    let (hit, edge) = {
        let shapes = || app.doc.entities_in(app.sketch).filter(|e| app.visible(e) && !(exclude_selection && app.selection.contains(&e.id))).map(|e| &e.shape);
        let hit = if app.osnap { object_snap(world, radius, from, shapes()) } else { None };
        let edge = if app.osnap && from.is_some() { cad_geometry::snap::edge_direction(world, radius, shapes()) } else { None };
        (hit, edge)
    };
    // Parallel snap: hovering a straight edge while drawing from a point acquires its direction; later, a cursor
    // within SNAP_PIXELS of the parallel through the last point snaps onto it (not while on an edge itself).
    if from.is_none() || !app.osnap {
        app.parallel_ref = None;
    } else if hit.is_none() && edge.is_some() {
        app.parallel_ref = edge;
    }
    let parallel = match (hit, edge, from, app.parallel_ref) {
        (None, None, Some(f), Some(d)) => {
            let len = world.distance(f) * zoom;
            let max_angle = (SNAP_PIXELS / len.max(SNAP_PIXELS)).asin();
            cad_geometry::xline::parallel(f, world, d, max_angle)
                .filter(|_| len > 2.0 * SNAP_PIXELS)
                .map(|point| cad_geometry::snap::Snap { point, kind: cad_geometry::snap::SnapKind::Parallel })
        }
        _ => None,
    };
    app.snap = hit.or(parallel).or_else(|| app.grid_snap.then(|| grid_snap(world, grid_step(zoom))));
    app.snap.map_or(world, |s| s.point)
}

pub fn pick(app: &CadApp, rect: egui::Rect, pos: egui::Pos2) -> Option<EntityId> {
    let w = app.cam2d.screen_to_world(rect, pos);
    app.doc
        .entities_in(app.sketch)
        .filter(|e| app.pickable(e))
        .map(|e| (e.id, (distance_2d(&e.shape, w) - e.width / 2.0).max(0.0) * app.cam2d.zoom, matches!(e.shape, Shape::Opening(_))))
        .filter(|(_, d, _)| *d <= PICK_PIXELS)
        // On a tie an opening wins over the wall it sits in.
        .min_by(|a, b| a.1.total_cmp(&b.1).then(b.2.cmp(&a.2)))
        .map(|(id, ..)| id)
}

fn select(app: &mut CadApp, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect) {
    let shift = ui.input(|i| i.modifiers.shift);
    if app.grip.is_some() || app.selection.is_empty() {
        app.grip = app.grip.filter(|_| !app.selection.is_empty());
    }
    // A hot grip: Space picks the next edit, a click (or the end of a drag that started on it) applies it.
    if let Some(grip) = app.grip {
        if ui.input(|i| i.key_pressed(egui::Key::Space)) && !ui.ctx().egui_wants_keyboard_input() {
            app.grip = Some(crate::drafting::grips::HotGrip { mode: grip.mode.next(), ..grip });
        }
        let release = if resp.clicked_by(PointerButton::Primary) || resp.drag_stopped_by(PointerButton::Primary) {
            resp.interact_pointer_pos()
        } else {
            None
        };
        if let Some(pos) = release {
            let target = snapped(app, rect, pos, false, Some(grip.base));
            crate::drafting::grips::apply(app, target);
        }
        return;
    }
    // Ctrl picks a grip, so a plain click or drag on a selected entity still selects or moves it.
    let ctrl = ui.input(|i| i.modifiers.command);
    if ctrl
        && resp.drag_started_by(PointerButton::Primary)
        && let Some(press) = ui.input(|i| i.pointer.press_origin())
        && let Some(base) = crate::drafting::grips::at(app, rect, press)
    {
        app.grip = Some(crate::drafting::grips::HotGrip { base, mode: crate::drafting::grips::GripMode::Stretch });
        return;
    }
    if ctrl
        && resp.clicked_by(PointerButton::Primary)
        && let Some(pos) = resp.interact_pointer_pos()
        && let Some(base) = crate::drafting::grips::at(app, rect, pos)
    {
        app.grip = Some(crate::drafting::grips::HotGrip { base, mode: crate::drafting::grips::GripMode::Stretch });
        return;
    }
    if resp.drag_started_by(PointerButton::Primary) {
        let press = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos());
        if let Some(press) = press
            && let Some(id) = pick(app, rect, press)
        {
            if !app.selection.contains(&id) {
                app.click_select(Some(id), false);
            }
            let w = snapped(app, rect, press, false, None);
            app.drag = Some((w, w));
        }
    }
    if resp.dragged_by(PointerButton::Primary)
        && let Some(pos) = resp.interact_pointer_pos()
        && let Some((start, _)) = app.drag
    {
        let now = snapped(app, rect, pos, true, None);
        app.drag = Some((start, now));
    }
    if resp.drag_stopped_by(PointerButton::Primary) {
        if let Some((start, now)) = app.drag.take()
            && now != start
        {
            let delta = (now - start).extend(0.0);
            let cmds: Vec<Command> = app
                .selection
                .iter()
                .filter_map(|id| app.doc.get(*id))
                .map(|e| {
                    let mut shape = e.shape.clone();
                    shape.translate(delta);
                    Command::SetShape { id: e.id, shape }
                })
                .collect();
            let pinned = app.selection.clone();
            app.exec_pinned(cmds, &pinned);
        }
    } else if resp.clicked_by(PointerButton::Primary)
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let hit = pick(app, rect, pos);
        app.click_select(hit, shift);
    }
}

/// Strokes a screen path, dashed when `dash_px` (dash, gap, dash, gap...) is not empty.
pub fn stroke_path(painter: &egui::Painter, pts: Vec<egui::Pos2>, stroke: Stroke, dash_px: &[f32]) {
    if dash_px.is_empty() {
        painter.add(egui::Shape::line(pts, stroke));
        return;
    }
    let dashes: Vec<f32> = dash_px.iter().step_by(2).copied().collect();
    let gaps: Vec<f32> = dash_px.iter().skip(1).step_by(2).copied().collect();
    painter.extend(egui::Shape::dashed_line_with_offset(&pts, stroke, &dashes, &gaps, 0.0));
}

/// Screen dash pattern of a layer's line type: 3 pixels per paper millimetre.
pub fn dash_pixels(app: &CadApp, e: &Entity) -> Vec<f32> {
    let lt = app.doc.layer(e.layer).map_or(LineType::Continuous, |l| l.line_type);
    lt.pattern_mm().iter().map(|v| (v * 3.0) as f32).collect()
}

/// Stroke width in pixels for a layer line weight; selected entities keep at least 1.5.
pub fn stroke_width(app: &CadApp, e: &Entity, selected: bool) -> f32 {
    let w = app.doc.layer(e.layer).map_or(0.25, |l| l.line_weight);
    let px = (w / 0.25).clamp(1.0, 6.0) as f32;
    // A model-space width scales with the zoom, like the paper it stands for.
    let px = if e.width > 0.0 { px.max((e.width * app.cam2d.zoom) as f32) } else { px };
    if selected { px.max(1.5) } else { px }
}

pub fn draw_shape(app: &CadApp, painter: &egui::Painter, rect: egui::Rect, shape: &Shape, stroke: Stroke) {
    draw_styled(app, painter, rect, shape, stroke, &[]);
}

pub fn draw_styled(app: &CadApp, painter: &egui::Painter, rect: egui::Rect, shape: &Shape, stroke: Stroke, dash_px: &[f32]) {
    crate::drafting::view2d_annot::draw(app, painter, rect, shape, stroke, dash_px);
}

fn draw_grid(app: &CadApp, painter: &egui::Painter, rect: egui::Rect) {
    let cam = &app.cam2d;
    let step = grid_step(cam.zoom);
    let lo = cam.screen_to_world(rect, rect.left_bottom());
    let hi = cam.screen_to_world(rect, rect.right_top());
    let grid = Stroke::new(1.0, Color32::from_gray(48));
    // Off: no lines, the loops start past their end; the axes stay.
    let on = app.settings.ui.grid_2d;
    let mut x = if on { (lo.x / step).floor() * step } else { f64::INFINITY };
    while x <= hi.x {
        let (a, b) = (cam.world_to_screen(rect, DVec2::new(x, lo.y)), cam.world_to_screen(rect, DVec2::new(x, hi.y)));
        painter.line_segment([a, b], grid);
        x += step;
    }
    let mut y = if on { (lo.y / step).floor() * step } else { f64::INFINITY };
    while y <= hi.y {
        let (a, b) = (cam.world_to_screen(rect, DVec2::new(lo.x, y)), cam.world_to_screen(rect, DVec2::new(hi.x, y)));
        painter.line_segment([a, b], grid);
        y += step;
    }
    let (o, red, green) = (DVec2::ZERO, Color32::from_rgb(200, 60, 60), Color32::from_rgb(60, 180, 60));
    painter.line_segment(
        [cam.world_to_screen(rect, DVec2::new(lo.x, o.y)), cam.world_to_screen(rect, DVec2::new(hi.x, o.y))],
        Stroke::new(1.5, red),
    );
    painter.line_segment(
        [cam.world_to_screen(rect, DVec2::new(o.x, lo.y)), cam.world_to_screen(rect, DVec2::new(o.x, hi.y))],
        Stroke::new(1.5, green),
    );
}
