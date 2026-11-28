//! The game-engine style panels around the view: the Explorer tree on the left, the Output log at the bottom and the
//! document tab strip over the view.
use crate::app::{CadApp, ViewMode};
use crate::ui::i18n::tr;
use crate::ui::widgets as w;
use cad_geometry::Shape;
use eframe::egui::{self, RichText};
use std::sync::OnceLock;

/// Seconds since the app started, for the Output panel's time column.
fn uptime() -> f64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

/// The icon of an entity's kind in the tree.
fn shape_icon(s: &Shape) -> &'static str {
    match s {
        Shape::Line { .. } => "\u{2571}",
        Shape::Circle { .. } => "\u{25ef}",
        Shape::Rect { .. } => "\u{25ad}",
        Shape::Arc { .. } => "\u{2312}",
        Shape::Polyline { .. } => "\u{3030}",
        Shape::Text { .. } => "A",
        Shape::Dimension { .. } | Shape::RadialDim { .. } => "\u{21a6}",
        Shape::Ellipse { .. } => "\u{2b2d}",
        Shape::Spline { .. } => "\u{223f}",
        Shape::Box { .. } | Shape::Cylinder { .. } | Shape::Sphere { .. } => "\u{25a3}",
        Shape::Wall(_) => "\u{2588}",
        Shape::Point { .. } => "\u{2022}",
        Shape::Insert { .. } => "\u{29c9}",
        Shape::Table { .. } => "\u{25a6}",
        Shape::Donut { .. } => "\u{25c9}",
        _ => "\u{25c7}",
    }
}

/// A folding tree node; returns false while folded.
fn node(ui: &mut egui::Ui, id: &str, icon: &str, label: &str, open: bool, body: impl FnOnce(&mut egui::Ui)) {
    egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), egui::Id::unique(("explorer", id)), open)
        .show_header(ui, |ui| ui.label(format!("{icon}  {label}")))
        .body(body);
}

pub fn explorer(app: &mut CadApp, ui: &mut egui::Ui) {
    if !app.settings.layout.explorer {
        return;
    }
    egui::Panel::left(format!("explorer{}", app.layout_gen)).resizable(true).default_size(220.0).size_range(160.0..=500.0).show(ui, |ui| {
        ui.vertical_centered(|ui| ui.label(RichText::new(tr("Explorer")).strong()));
        ui.separator();
        w::add(ui, "Explorer search", egui::TextEdit::singleline(&mut app.explorer_filter).hint_text(tr("Search")).desired_width(f32::INFINITY));
        ui.separator();
        let filter = app.explorer_filter.to_lowercase();
        let shows = |name: &str| filter.is_empty() || name.to_lowercase().contains(&filter);
        egui::ScrollArea::vertical().id_salt("explorer_tree").show(ui, |ui| {
            node(ui, "workspace", "\u{1f30d}", &app.doc.name.clone(), true, |ui| {
                let sketches: Vec<_> = app.doc.sketches().map(|s| (s.id, s.name.clone(), s.level.is_some())).collect();
                node(ui, "sketches", "\u{1f4c1}", tr("Sketches"), true, |ui| {
                    for (id, name, level) in sketches {
                        let active = id == app.sketch;
                        let icon = if level { "\u{2302}" } else { "\u{270f}" };
                        if !active {
                            if shows(&name) && ui.selectable_label(false, format!("{icon}  {name}")).clicked() {
                                app.set_sketch(id);
                            }
                            continue;
                        }
                        // The active sketch's entities, named so the MCP mode can pick them.
                        let items: Vec<_> = app.doc.entities_in(app.sketch).map(|e| (e.id, e.name.clone(), app.pickable(e), shape_icon(&e.shape))).collect();
                        node(ui, &format!("sketch{id}"), icon, &format!("{name}  ({})", items.len()), true, |ui| {
                            for (id, name, pickable, icon) in items {
                                if !shows(&name) {
                                    continue;
                                }
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(icon).weak());
                                    if w::selectable(ui, app.selection.contains(&id), &name).clicked() && pickable {
                                        let shift = ui.input(|i| i.modifiers.shift);
                                        app.click_select(Some(id), shift);
                                    }
                                });
                            }
                        });
                    }
                });
                let features: Vec<_> = app.doc.features().iter().map(|f| (f.id, f.name.clone(), f.suppressed)).collect();
                node(ui, "features", "\u{2699}", tr("Features"), true, |ui| {
                    for (id, name, suppressed) in features.into_iter().filter(|f| shows(&f.1)) {
                        let text = RichText::new(format!("\u{25a3}  {name}"));
                        let text = if suppressed { text.strikethrough().weak() } else { text };
                        if ui.selectable_label(app.feature_sel == Some(id), text).clicked() {
                            app.feature_sel = Some(id);
                        }
                    }
                });
                let comps: Vec<_> = app.doc.components().map(|c| (c.id, c.name.clone())).collect();
                if !comps.is_empty() {
                    node(ui, "components", "\u{2699}", tr("Components"), true, |ui| {
                        for (id, name) in comps.into_iter().filter(|c| shows(&c.1)) {
                            if ui.selectable_label(app.component_sel == Some(id), format!("\u{29c9}  {name}")).clicked() {
                                app.component_sel = Some(id);
                            }
                        }
                    });
                }
            });
            let blocks: Vec<_> = app.doc.blocks().map(|b| (b.id, b.name.clone())).collect();
            if !blocks.is_empty() {
                node(ui, "blocks", "\u{29c9}", tr("Blocks"), true, |ui| {
                    for (id, name) in blocks.into_iter().filter(|b| shows(&b.1)) {
                        // A click picks the block for the Insert block tool.
                        let uses = app.doc.entities().filter(|e| matches!(e.shape, Shape::Insert { block, .. } if block == id)).count();
                        if ui.selectable_label(app.block_choice == Some(id), format!("\u{25a3}  {name}  ({uses})")).clicked() {
                            app.block_choice = Some(id);
                            app.tool = crate::app::Tool::Insert;
                        }
                    }
                });
            }
            let layers: Vec<_> = app.doc.layers().map(|l| (l.name.clone(), l.color, l.visible, l.locked)).collect();
            node(ui, "layers", "\u{1f5c2}", tr("Layers"), false, |ui| {
                for (name, [r, g, b], visible, locked) in layers.into_iter().filter(|l| shows(&l.0)) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("\u{25a0}").color(egui::Color32::from_rgb(r, g, b)));
                        let text = RichText::new(&name);
                        ui.label(if visible { text } else { text.weak() });
                        if locked {
                            ui.label(RichText::new("\u{1f512}").weak());
                        }
                    });
                }
            });
            let params: Vec<_> = app.doc.params().iter().map(|(n, e)| (n.to_string(), e.to_string())).collect();
            node(ui, "params", "\u{2211}", tr("Parameters"), false, |ui| {
                for (n, e) in params.into_iter().filter(|p| shows(&p.0)) {
                    ui.label(format!("{n} = {e}"));
                }
            });
        });
    });
}

/// Logs status changes and shows the log.
pub fn output(app: &mut CadApp, ui: &mut egui::Ui) {
    if !app.status.is_empty() && app.log.last().is_none_or(|l| l.1 != app.status) {
        app.log.push((uptime(), app.status.clone()));
        // shortcut: keeps the last 500 lines, a file log would keep them all.
        if app.log.len() > 500 {
            app.log.remove(0);
        }
    }
    if !app.settings.layout.output {
        return;
    }
    egui::Panel::bottom(format!("output{}", app.layout_gen)).resizable(true).default_size(110.0).size_range(60.0..=400.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Output")).strong());
            ui.separator();
            w::add(ui, "Output filter", egui::TextEdit::singleline(&mut app.log_filter).hint_text(tr("Filter...")).desired_width(180.0));
            if w::button(ui, "Clear output").clicked() {
                app.log.clear();
            }
        });
        ui.separator();
        let filter = app.log_filter.to_lowercase();
        egui::ScrollArea::vertical().id_salt("output_log").stick_to_bottom(true).auto_shrink([false; 2]).show(ui, |ui| {
            for (t, line) in app.log.iter().filter(|l| filter.is_empty() || l.1.to_lowercase().contains(&filter)) {
                let (m, s) = ((*t / 60.0) as u32, *t % 60.0);
                ui.label(RichText::new(format!("{m:02}:{s:06.3}  {line}")).monospace().size(11.0));
            }
        });
    });
}

/// The strip over the view: the document's tab, and the 2D and 3D view tabs on the right.
pub fn doc_tabs(app: &mut CadApp, ui: &mut egui::Ui) {
    egui::Panel::top("doc_tabs").show(ui, |ui| {
        ui.horizontal(|ui| {
            let file = app.path.as_ref().and_then(|p| p.file_name()).map_or(tr("Untitled").to_string(), |n| n.to_string_lossy().into_owned());
            let _ = ui.selectable_label(true, format!("\u{1f4c4} {file}{}", if app.is_dirty() { " *" } else { "" }));
            ui.separator();
            // Model space and the paper-space layouts, as CADCraft's layout tabs.
            if w::selectable(ui, app.paper.is_none() && !app.sheet_open, "Model space").clicked() {
                app.paper = None;
                app.sheet_open = false;
            }
            if w::selectable(ui, app.sheet_open, "Spreadsheet").clicked() {
                app.sheet_open = true;
            }
            let layouts: Vec<(cad_document::LayoutId, String)> = app.doc.layouts().map(|l| (l.id, l.name.clone())).collect();
            for (id, name) in layouts {
                if w::add(ui, &format!("Layout tab {id}"), egui::Button::selectable(app.paper == Some(id) && !app.sheet_open, name)).clicked() {
                    app.paper = Some(id);
                    app.sheet_open = false;
                    app.paper_vp = None;
                }
            }
            if w::button(ui, "+ Layout").clicked() {
                app.sheet_open = false;
                crate::sheets::paper_view::add_layout(app);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Right to left: 3D is drawn first so the pair reads "2D 3D".
                // Either view leaves paper space.
                if w::selectable_value(ui, &mut app.view, ViewMode::ThreeD, "3D").clicked() {
                    app.paper = None;
                    app.sheet_open = false;
                }
                if w::selectable_value(ui, &mut app.view, ViewMode::TwoD, "2D").clicked() {
                    app.paper = None;
                    app.sheet_open = false;
                }
            });
        });
    });
}
