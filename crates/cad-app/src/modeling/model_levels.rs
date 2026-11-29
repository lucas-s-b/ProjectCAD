//! Levels: the list, Add level, and the elevation and height of the active level.
use crate::app::{CadApp, LevelView};
use crate::ui::widgets as w;
use cad_document::{BasePlane, Command, EntityId, Level, PlaneDef, Sketch, SketchId};
use cad_geometry::{Room, Shape};
use eframe::egui::{self, TextEdit};

pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    ui.separator();
    if !w::section(ui, "Levels") {
        rooms(app, ui);
        return;
    }
    let rows: Vec<(SketchId, String, String)> = app
        .doc
        .sketches()
        .filter_map(|s| match (&s.level, &s.plane) {
            (Some(l), PlaneDef::Principal { offset, .. }) => Some((s.id, s.name.clone(), format!("at {offset}, height {}", l.height))),
            _ => None,
        })
        .collect();
    for (id, name, text) in rows {
        ui.horizontal(|ui| {
            if w::selectable(ui, app.sketch == id, &name).clicked() {
                app.set_sketch(id);
            }
            ui.small(text);
        });
    }
    // Wrapped: three labelled buttons in one row are wider than the panel.
    ui.horizontal_wrapped(|ui| {
        ui.label(crate::ui::i18n::tr("Show"));
        for (v, label) in [(LevelView::Active, "Active level"), (LevelView::Below, "Level below"), (LevelView::All, "All levels")] {
            w::selectable_value(ui, &mut app.level_view, v, label);
        }
    });
    ui.horizontal(|ui| {
        ui.label(crate::ui::i18n::tr("Elevation"));
        w::add(ui, "Level elevation", TextEdit::singleline(&mut app.level_elevation).desired_width(70.0));
    });
    ui.horizontal(|ui| {
        ui.label(crate::ui::i18n::tr("Height"));
        w::add(ui, "Level height", TextEdit::singleline(&mut app.level_height).desired_width(70.0));
    });
    let plane = PlaneDef::Principal { base: BasePlane::XY, offset: app.level_elevation.clone() };
    let level = Some(Level { height: app.level_height.clone() });
    ui.horizontal(|ui| {
        if w::button(ui, "Add level").clicked() {
            let id = app.doc.alloc_sketch_id();
            let n = app.doc.sketches().filter(|s| s.level.is_some()).count() + 1;
            app.exec(vec![Command::AddSketch(Sketch { id, name: format!("Level {n}"), plane: plane.clone(), level: level.clone() })]);
            if app.doc.sketch(id).is_some() {
                app.set_sketch(id);
            }
        }
        let active = app.doc.sketch(app.sketch).filter(|s| s.level.is_some()).cloned();
        if w::add_enabled(ui, active.is_some(), "Apply to level", egui::Button::new("Apply to level")).clicked()
            && let Some(s) = active
        {
            let cmds = app.doc.level_change(Sketch { plane, level, ..s });
            app.exec(cmds);
        }
    });
    rooms(app, ui);
}

/// The rooms of the active level: number and name edited in place (one undo step per field while typing), net area
/// from the last rebuild.
fn rooms(app: &mut CadApp, ui: &mut egui::Ui) {
    let rows: Vec<(EntityId, Room)> = app
        .doc
        .entities_in(app.sketch)
        .filter_map(|x| match &x.shape {
            Shape::Room(r) => Some((x.id, r.clone())),
            _ => None,
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    ui.separator();
    if !w::section(ui, "Rooms") {
        return;
    }
    for (id, room) in rows {
        let area = app.model.as_ref().and_then(|(_, m)| m.rooms.iter().find(|g| g.0 == id)).map(|g| g.1.area);
        ui.horizontal(|ui| {
            let mut number = room.number.clone();
            if w::add(ui, "Room number", TextEdit::singleline(&mut number).desired_width(40.0)).changed() {
                app.exec_merged(vec![Command::SetShape { id, shape: Shape::Room(Room { number, ..room.clone() }) }], (id << 8) | 16);
            }
            let mut name = room.name.clone();
            if w::add(ui, "Room name", TextEdit::singleline(&mut name).desired_width(100.0)).changed() {
                app.exec_merged(vec![Command::SetShape { id, shape: Shape::Room(Room { name, ..room.clone() }) }], (id << 8) | 17);
            }
            ui.small(area.map_or("not enclosed".to_string(), |a| app.doc.settings().format_area(a)));
        });
    }
}
