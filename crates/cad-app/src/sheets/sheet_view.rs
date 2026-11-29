//! The Spreadsheet tab (FreeCAD Spreadsheet): a formula bar for the selected cell (content and alias) over a grid of
//! cells showing their values. Aliased cells are model parameters.
use crate::app::CadApp;
use crate::ui::i18n::tr;
use crate::ui::widgets as w;
use cad_document::sheet::{COLS, ROWS, addr, parse_addr};
use cad_document::{Cell, CellValue};
use eframe::egui::{self, Align2, Color32, FontId, Sense, Stroke, StrokeKind};

const CELL_W: f32 = 96.0;
const CELL_H: f32 = 22.0;
const HEAD_W: f32 = 40.0;

/// What a cell shows in the grid and in CSV: a value with its unit, text, or the error.
pub fn shown(app: &CadApp, at: &str) -> String {
    match app.doc.cell_value(at) {
        CellValue::Empty => String::new(),
        CellValue::Number(v) => crate::modeling::model_panel::value_text(app, v),
        CellValue::Text(t) => t,
        CellValue::Error(e) => format!("#ERR {e}"),
    }
}

/// Selects a cell and loads its content and alias into the formula bar.
fn select(app: &mut CadApp, at: String) {
    let c = app.doc.cell(&at).cloned().unwrap_or_default();
    app.sheet_edit = (c.content, c.alias.unwrap_or_default());
    app.sheet_sel = at;
}

/// Writes the formula bar into the selected cell, with its alias parameters, as one undo step.
fn commit(app: &mut CadApp) {
    let (content, alias) = app.sheet_edit.clone();
    let alias = Some(alias.trim().to_string()).filter(|a| !a.is_empty());
    let cell = Cell { content, alias };
    if app.doc.cell(&app.sheet_sel).cloned().unwrap_or_default() == cell {
        return;
    }
    match app.doc.set_cells(vec![(app.sheet_sel.clone(), Some(cell))]) {
        Ok(cmds) => app.exec(cmds),
        Err(e) => app.status = e,
    }
}

pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    if parse_addr(&app.sheet_sel).is_none() {
        select(app, "A1".into());
    }
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(&app.sheet_sel).strong().monospace());
        ui.separator();
        let r1 = w::add(ui, "Cell content", egui::TextEdit::singleline(&mut app.sheet_edit.0).hint_text(tr("40 mm, =A1*2 or text")).desired_width(280.0));
        ui.label(tr("Alias"));
        let r2 = w::add(ui, "Cell alias", egui::TextEdit::singleline(&mut app.sheet_edit.1).hint_text(tr("parameter name")).desired_width(110.0));
        if r1.lost_focus() || r2.lost_focus() {
            commit(app);
        }
        if w::button(ui, "Clear cell").clicked() {
            app.sheet_edit = Default::default();
            commit(app);
        }
        ui.separator();
        if w::button(ui, "Export CSV...").clicked() {
            app.export_dialog("csv");
        }
    });
    ui.separator();
    egui::ScrollArea::both().id_salt("sheet_grid").auto_shrink([false; 2]).show_rows(ui, CELL_H, ROWS as usize + 1, |ui, rows| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        for r in rows {
            ui.horizontal(|ui| {
                if r == 0 {
                    header(ui, HEAD_W, "");
                    for c in 0..COLS {
                        header(ui, CELL_W, &((b'A' + c) as char).to_string());
                    }
                    return;
                }
                header(ui, HEAD_W, &r.to_string());
                for c in 0..COLS {
                    let at = addr(c, r as u32);
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(CELL_W, CELL_H), Sense::click());
                    let resp = w::tag(ui, &format!("Cell {at}"), resp);
                    if resp.clicked() {
                        commit(app);
                        select(app, at.clone());
                    }
                    paint_cell(app, ui, rect, &at);
                }
            });
        }
    });
}

fn header(ui: &mut egui::Ui, width: f32, text: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, CELL_H), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, ui.visuals().widgets.noninteractive.bg_fill);
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(0.5, Color32::from_gray(70)), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(12.0), ui.visuals().weak_text_color());
}

fn paint_cell(app: &CadApp, ui: &egui::Ui, rect: egui::Rect, at: &str) {
    let p = ui.painter();
    p.rect_stroke(rect, 0.0, Stroke::new(0.5, Color32::from_gray(60)), StrokeKind::Inside);
    if app.sheet_sel == at {
        p.rect_stroke(rect, 0.0, Stroke::new(2.0, ui.visuals().selection.stroke.color), StrokeKind::Inside);
    }
    let value = app.doc.cell_value(at);
    if value == CellValue::Empty {
        return;
    }
    let text = shown(app, at);
    let (align, pos, color) = match value {
        CellValue::Number(_) => (Align2::RIGHT_CENTER, rect.right_center() - egui::vec2(4.0, 0.0), ui.visuals().text_color()),
        CellValue::Error(_) => (Align2::LEFT_CENTER, rect.left_center() + egui::vec2(4.0, 0.0), Color32::from_rgb(230, 90, 90)),
        _ => (Align2::LEFT_CENTER, rect.left_center() + egui::vec2(4.0, 0.0), ui.visuals().text_color()),
    };
    p.with_clip_rect(rect.shrink(1.0)).text(pos, align, text, FontId::proportional(12.0), color);
    // An aliased cell (a model parameter) has a corner mark.
    if app.doc.cell(at).is_some_and(|c| c.alias.is_some()) {
        let tr = rect.right_top();
        p.add(egui::Shape::convex_polygon(vec![tr, tr + egui::vec2(-7.0, 0.0), tr + egui::vec2(0.0, 7.0)], Color32::from_rgb(80, 170, 255), Stroke::NONE));
    }
}

/// The used part of the sheet as CSV (values as shown), from A1 to the last used row and column.
pub fn csv(app: &CadApp) -> String {
    let used: Vec<(u8, u32)> = app.doc.cells().filter_map(|(a, _)| parse_addr(a)).collect();
    let (cols, rows) = used.iter().fold((0, 0), |(c, r), (x, y)| (c.max(*x + 1), r.max(*y)));
    let field = |s: String| if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s };
    (1..=rows).map(|r| (0..cols).map(|c| field(shown(app, &addr(c, r)))).collect::<Vec<_>>().join(",") + "\n").collect()
}
