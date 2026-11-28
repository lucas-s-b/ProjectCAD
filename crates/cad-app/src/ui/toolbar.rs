//! The ribbon: a row of tabs under the menu bar and, under them, the current tab's tools as large icon buttons in
//! captioned groups, laid out like a game-engine editor. The current tool's settings sit in the ribbon too.
use crate::app::{CadApp, SideTab, Tool};
use crate::ui::i18n::tr;
use crate::config::keymap::Action;
use crate::ui::widgets as w;
use cad_geometry::{DVec3, Shape, WallAlign};
use eframe::egui::{self, Align2, Color32, FontId, Sense};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RibbonTab {
    #[default]
    Home,
    Sketch,
    Annotate,
    Architecture,
    Modify,
    Model,
    Assembly,
}

impl RibbonTab {
    pub const ALL: [RibbonTab; 7] = [
        RibbonTab::Home,
        RibbonTab::Sketch,
        RibbonTab::Annotate,
        RibbonTab::Architecture,
        RibbonTab::Modify,
        RibbonTab::Model,
        RibbonTab::Assembly,
    ];

    pub fn name(self) -> &'static str {
        match self {
            RibbonTab::Home => "Home",
            RibbonTab::Sketch => "Sketch",
            RibbonTab::Annotate => "Annotate",
            RibbonTab::Architecture => "Architecture",
            RibbonTab::Modify => "Modify",
            RibbonTab::Model => "Model",
            RibbonTab::Assembly => "Assembly",
        }
    }

    /// The side panel a tab brings up; None leaves the side panel as it is.
    fn side(self) -> Option<SideTab> {
        match self {
            RibbonTab::Sketch => Some(SideTab::Sketch),
            RibbonTab::Model => Some(SideTab::Model),
            RibbonTab::Assembly => Some(SideTab::Assembly),
            _ => None,
        }
    }
}

type Tools = &'static [(Tool, &'static str, &'static str)];

/// (caption, icon colour, tools as (tool, label, icon glyph)).
const DRAW: (&str, Color32, Tools) = ("Draw", Color32::from_rgb(90, 170, 255), &[
    (Tool::Select, "Select", "\u{2196}"),
    (Tool::Line, "Line", "\u{2571}"),
    (Tool::XLine, "XLine", "\u{2194}"),
    (Tool::Ray, "Ray", "\u{2192}"),
    (Tool::Circle, "Circle", "\u{25ef}"),
    (Tool::Rect, "Rect", "\u{25ad}"),
    (Tool::Arc, "Arc", "\u{2312}"),
    (Tool::Polyline, "Polyline", "\u{3030}"),
    (Tool::Ellipse, "Ellipse", "\u{2b2d}"),
    (Tool::Spline, "Spline", "\u{223f}"),
    (Tool::Polygon, "Polygon", "\u{2b21}"),
    (Tool::Point, "Point", "\u{2022}"),
    (Tool::Donut, "Donut", "\u{25c9}"),
]);
const ANNOTATE: (&str, Color32, Tools) = ("Annotate", Color32::from_rgb(240, 190, 80), &[
    (Tool::Text, "Text", "A"),
    (Tool::Dimension, "Dimension", "\u{21a6}"),
    (Tool::Leader, "Leader", "\u{2198}"),
    (Tool::RadiusDim, "Radius dim", "R"),
    (Tool::AngleDim, "Angle dim", "\u{2220}"),
    (Tool::Table, "Table", "\u{25a6}"),
]);
const ARCH: (&str, Color32, Tools) = ("Architecture", Color32::from_rgb(230, 140, 70), &[
    (Tool::Wall, "Wall", "\u{2588}"),
    (Tool::Door, "Door", "\u{25a5}"),
    (Tool::Window, "Window", "\u{229e}"),
    (Tool::Room, "Room", "\u{2b1a}"),
    (Tool::Stair, "Stair", "\u{2263}"),
]);
const MODIFY: (&str, Color32, Tools) = ("Modify", Color32::from_rgb(120, 210, 140), &[
    (Tool::Trim, "Trim", "\u{2702}"),
    (Tool::Extend, "Extend", "\u{21e5}"),
    (Tool::Offset, "Offset", "\u{29c9}"),
    (Tool::Fillet, "Fillet", "\u{256d}"),
    (Tool::Chamfer, "Chamfer", "\u{25e4}"),
    (Tool::Split, "Split", "\u{2a33}"),
    (Tool::Break, "Break", "\u{2307}"),
]);
const TRANSFORM: (&str, Color32, Tools) = ("Transform", Color32::from_rgb(200, 140, 240), &[
    (Tool::Select, "Select", "\u{2196}"),
    (Tool::Move, "Move", "\u{2725}"),
    (Tool::Copy, "Copy", "\u{2398}"),
    (Tool::RotateRef, "Rotate…", "\u{27f3}"),
    (Tool::ScaleRef, "Scale…", "\u{2922}"),
    (Tool::Mirror, "Mirror…", "\u{25e7}"),
    (Tool::Stretch, "Stretch", "\u{21d4}"),
]);

/// The tool groups each tab shows.
fn tool_groups(tab: RibbonTab) -> &'static [(&'static str, Color32, Tools)] {
    match tab {
        RibbonTab::Home => &[TRANSFORM],
        RibbonTab::Sketch => &[DRAW],
        RibbonTab::Annotate => &[ANNOTATE],
        RibbonTab::Architecture => &[ARCH],
        RibbonTab::Modify => &[MODIFY, TRANSFORM],
        RibbonTab::Model | RibbonTab::Assembly => &[],
    }
}

/// Widget names drawn only on some tabs, besides the tools: the MCP mode switches to the tab before clicking them.
const EXTRA: [(&str, RibbonTab); 22] = [
    ("Create block", RibbonTab::Home),
    ("Insert block", RibbonTab::Home),
    ("Layer previous", RibbonTab::Modify),
    ("Bring to front", RibbonTab::Modify),
    ("Send to back", RibbonTab::Modify),
    ("To current layer", RibbonTab::Modify),
    ("Match layer", RibbonTab::Modify),
    ("Add cone", RibbonTab::Model),
    ("Add torus", RibbonTab::Model),
    ("Add wedge", RibbonTab::Model),
    ("Add prism", RibbonTab::Model),
    ("Add hole", RibbonTab::Model),
    ("Explode", RibbonTab::Modify),
    ("Overkill", RibbonTab::Modify),
    ("Measure", RibbonTab::Modify),
    ("Isolate layers", RibbonTab::Modify),
    ("Restore layers", RibbonTab::Modify),
    ("Box", RibbonTab::Home),
    ("Cylinder", RibbonTab::Home),
    ("Sphere", RibbonTab::Home),
    ("Object snap (F3)", RibbonTab::Home),
    ("Grid snap (F9)", RibbonTab::Home),
];

/// The first tab that draws the widget `name`, for a widget not drawn on the current tab.
pub fn tab_of(name: &str) -> Option<RibbonTab> {
    let tools = RibbonTab::ALL.into_iter().find(|&t| tool_groups(t).iter().any(|g| g.2.iter().any(|x| x.1 == name)));
    tools.or_else(|| EXTRA.iter().find(|e| e.0 == name).map(|e| e.1))
}

/// Asks the ribbon to show `tab` at its next frame (the MCP mode, which cannot borrow the app mutably there).
pub fn request_tab(ctx: &egui::Context, tab: RibbonTab) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("ribbon_request"), tab));
}

pub fn toolbar(app: &mut CadApp, ui: &mut egui::Ui) {
    if let Some(tab) = ui.ctx().data_mut(|d| d.remove_temp::<RibbonTab>(egui::Id::unique("ribbon_request"))) {
        app.ribbon = tab;
    }
    let ctx = ui.ctx().clone();
    egui::Panel::top("ribbon_tabs").show(ui, |ui| {
        ui.horizontal(|ui| {
            for (label, action) in [("Quick: Undo", Action::Undo), ("Quick: Redo", Action::Redo), ("Quick: Save", Action::Save)] {
                let glyph = match action {
                    Action::Undo => "\u{2b8c}",
                    Action::Redo => "\u{2b8e}",
                    _ => "\u{1f4be}",
                };
                let r = ui.small_button(glyph);
                if w::tag(ui, label, r).on_hover_text(tr(&label[7..])).clicked() {
                    crate::ui::panels::run(app, &ctx, action);
                }
            }
            ui.separator();
            // The tabs sit in the middle, as in a game-engine editor.
            let width: f32 = RibbonTab::ALL.iter().map(|t| tab_width(ui, t.name())).sum();
            ui.add_space(((ui.available_width() - width) / 2.0 - 60.0).max(0.0));
            for tab in RibbonTab::ALL {
                if ribbon_tab(ui, app.ribbon == tab, tab.name()).clicked() {
                    app.ribbon = tab;
                    if let Some(side) = tab.side() {
                        app.side_tab = side;
                        // Picking a panel shows its slot if it was hidden.
                        app.settings.layout.shown[app.settings.layout.docks[side.index()].index()] = true;
                    }
                }
            }
        });
    });
    egui::Panel::top("ribbon").exact_size(78.0).show(ui, |ui| {
        egui::ScrollArea::horizontal().id_salt("ribbon_scroll").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let before = app.tool;
                for &(caption, color, tools) in tool_groups(app.ribbon) {
                    group(ui, caption, |ui| {
                        for &(tool, label, icon) in tools {
                            if big_button(ui, app.tool == tool, icon, color, label).clicked() {
                                app.tool = tool;
                            }
                        }
                    });
                }
                if app.tool != before {
                    app.points.clear();
                    app.op_target = None;
                }
                match app.ribbon {
                    RibbonTab::Home => home(app, ui, &ctx),
                    RibbonTab::Modify => clean_up(app, ui),
                    RibbonTab::Model => {
                        part_design(app, ui);
                        view_group(app, ui, &ctx);
                    }
                    RibbonTab::Assembly => view_group(app, ui, &ctx),
                    _ => {}
                }
                if has_options(app.tool) && matches!(app.ribbon, RibbonTab::Sketch | RibbonTab::Annotate | RibbonTab::Architecture | RibbonTab::Modify | RibbonTab::Home) {
                    group(ui, "Tool options", |ui| tool_options(app, ui));
                }
                if app.ribbon != RibbonTab::Home && !matches!(app.ribbon, RibbonTab::Model | RibbonTab::Assembly) {
                    snap_group(app, ui);
                }
            });
        });
    });
}

fn home(app: &mut CadApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    let edit = Color32::from_rgb(170, 180, 200);
    group(ui, "Edit", |ui| {
        for (label, icon, action) in [
            ("Edit: Undo", "\u{2b8c}", Action::Undo),
            ("Edit: Redo", "\u{2b8e}", Action::Redo),
            ("Edit: Duplicate", "\u{2398}", Action::Duplicate),
            ("Edit: Delete", "\u{2716}", Action::Delete),
        ] {
            if named_button(ui, false, icon, edit, &label[6..], label).clicked() {
                crate::ui::panels::run(app, ctx, action);
            }
        }
    });
    group(ui, "Blocks", |ui| {
        let c = Color32::from_rgb(110, 200, 170);
        if big_button(ui, false, "\u{29c8}", c, "Create block").clicked() {
            app.create_block();
        }
        if big_button(ui, app.tool == Tool::Insert, "\u{29c9}", c, "Insert block").clicked() {
            app.tool = Tool::Insert;
            app.points.clear();
        }
    });
    group(ui, "Insert", |ui| {
        let c = Color32::from_rgb(240, 160, 60);
        if big_button(ui, false, "\u{25a3}", c, "Box").clicked() {
            app.add_shape(Shape::Box { center: DVec3::new(0.0, 0.0, 10.0), size: DVec3::splat(20.0) });
        }
        if big_button(ui, false, "\u{25ce}", c, "Cylinder").clicked() {
            app.add_shape(Shape::Cylinder { center: DVec3::new(0.0, 0.0, 15.0), radius: 10.0, height: 30.0 });
        }
        if big_button(ui, false, "\u{25cf}", c, "Sphere").clicked() {
            app.add_shape(Shape::Sphere { center: DVec3::new(0.0, 0.0, 10.0), radius: 10.0 });
        }
    });
    snap_group(app, ui);
    view_group(app, ui, ctx);
    group(ui, "Panels", |ui| {
        let c = Color32::from_rgb(150, 200, 255);
        let l = &mut app.settings.layout;
        for (label, icon, on) in [
            ("Explorer", "\u{2630}", &mut l.explorer),
            ("Properties", "\u{2637}", &mut l.shown[l.docks[SideTab::Sketch.index()].index()]),
            ("Output", "\u{25a4}", &mut l.output),
        ] {
            if named_button(ui, *on, icon, c, label, &format!("Panel: {label}")).clicked() {
                *on = !*on;
            }
        }
    });
}

/// Primitives and the hole, as part features on the active sketch (FreeCAD PartDesign's additive primitives and Hole).
fn part_design(app: &mut CadApp, ui: &mut egui::Ui) {
    let c = Color32::from_rgb(240, 160, 60);
    group(ui, "Part design", |ui| {
        for (i, icon) in [(6, "\u{25b2}"), (7, "\u{25ce}"), (8, "\u{25e2}"), (9, "\u{2b22}"), (10, "\u{2299}")] {
            let def = cad_document::PartDef::defaults()[i].clone();
            let label = def.label();
            if named_button(ui, false, icon, c, label, &format!("Add {}", label.to_lowercase())).clicked() {
                crate::modeling::model_parts::add(app, def);
            }
        }
    });
}

fn clean_up(app: &mut CadApp, ui: &mut egui::Ui) {
    let c = Color32::from_rgb(240, 120, 120);
    group(ui, "Clean up", |ui| {
        if big_button(ui, false, "\u{2737}", c, "Explode").clicked() {
            app.explode_selection();
        }
        if big_button(ui, false, "\u{29d6}", c, "Overkill").clicked() {
            app.overkill();
        }
    });
    let c = Color32::from_rgb(140, 200, 255);
    group(ui, "Inquiry", |ui| {
        if big_button(ui, false, "\u{1f4cf}", c, "Measure").clicked() {
            app.measure_selection();
        }
    });
    let c = Color32::from_rgb(170, 190, 230);
    group(ui, "Draw order", |ui| {
        if big_button(ui, false, "\u{2b71}", c, "Bring to front").clicked() {
            app.draw_order(true);
        }
        if big_button(ui, false, "\u{2b73}", c, "Send to back").clicked() {
            app.draw_order(false);
        }
    });
    let c = Color32::from_rgb(230, 210, 120);
    group(ui, "Layers", |ui| {
        if big_button(ui, false, "\u{25c9}", c, "Isolate layers").clicked() {
            app.isolate_layers();
        }
        if big_button(ui, app.layer_iso.is_some(), "\u{25ce}", c, "Restore layers").clicked() {
            app.restore_layers();
        }
        if big_button(ui, false, "\u{21e9}", c, "To current layer").clicked() {
            app.selection_to_current_layer();
        }
        if big_button(ui, false, "\u{21b6}", c, "Layer previous").clicked() {
            app.layer_previous();
        }
        // A tool: the next click picks the entity whose layer the selection takes (CADCraft LAYMCH).
        if big_button(ui, app.tool == Tool::MatchLayer, "\u{21c4}", c, "Match layer").clicked() {
            app.tool = Tool::MatchLayer;
        }
    });
}

fn snap_group(app: &mut CadApp, ui: &mut egui::Ui) {
    group(ui, "Snap", |ui| {
        ui.vertical(|ui| {
            w::checkbox(ui, &mut app.osnap, "Object snap (F3)");
            w::checkbox(ui, &mut app.grid_snap, "Grid snap (F9)");
        });
    });
}

fn view_group(app: &mut CadApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    let c = Color32::from_rgb(120, 200, 230);
    group(ui, "View", |ui| {
        for (label, icon, action) in [
            ("Fit", "\u{26f6}", Action::Fit),
            ("Focus", "\u{2316}", Action::FocusSelection),
            ("Iso", "\u{2b22}", Action::ViewIso),
            ("Top", "\u{2b12}", Action::ViewTop),
            ("Front", "\u{25e8}", Action::ViewFront),
            ("Right", "\u{25e7}", Action::ViewRight),
            (if app.cam3d.ortho { "Persp." } else { "Ortho" }, "\u{25c7}", Action::ToggleOrtho),
        ] {
            if named_button(ui, false, icon, c, label, &format!("View: {label}")).clicked() {
                crate::ui::panels::run(app, ctx, action);
            }
        }
    });
}

/// A captioned group: its contents in a row, the caption under them, a separator after it.
fn group(ui: &mut egui::Ui, caption: &str, contents: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| {
        let row = ui.horizontal(|ui| {
            ui.set_min_height(56.0);
            contents(ui);
        });
        let width = row.response.rect.width();
        ui.allocate_ui(egui::vec2(width, 14.0), |ui| {
            ui.centered_and_justified(|ui| ui.label(egui::RichText::new(tr(caption)).size(10.0).weak()));
        });
    });
    ui.separator();
}

fn tab_width(ui: &egui::Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(tr(label).to_string(), FontId::proportional(13.0), Color32::WHITE).size().x + 24.0
}

/// A ribbon tab: a flat label, drawn as a pill while current.
fn ribbon_tab(ui: &mut egui::Ui, current: bool, label: &str) -> egui::Response {
    let size = egui::vec2(tab_width(ui, label), 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let v = ui.visuals();
    if current {
        ui.painter().rect_filled(rect, 3.0, v.widgets.active.weak_bg_fill);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, v.widgets.hovered.weak_bg_fill);
    }
    let color = if current { v.strong_text_color() } else { v.text_color() };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, tr(label), FontId::proportional(13.0), color);
    w::tag(ui, label, resp)
}

fn big_button(ui: &mut egui::Ui, selected: bool, icon: &str, color: Color32, label: &str) -> egui::Response {
    named_button(ui, selected, icon, color, label, label)
}

/// A large ribbon button: the icon glyph over the label. Registered as `name` for the MCP mode.
fn named_button(ui: &mut egui::Ui, selected: bool, icon: &str, color: Color32, label: &str, name: &str) -> egui::Response {
    let text = ui.painter().layout_no_wrap(tr(label).to_string(), FontId::proportional(11.0), ui.visuals().text_color());
    let size = egui::vec2((text.size().x + 10.0).max(44.0), 54.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let v = ui.visuals();
    if selected {
        ui.painter().rect(rect, 3.0, v.selection.bg_fill.gamma_multiply(0.5), v.selection.stroke, egui::StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, v.widgets.hovered.weak_bg_fill);
    }
    ui.painter().text(rect.center_top() + egui::vec2(0.0, 17.0), Align2::CENTER_CENTER, icon, FontId::proportional(22.0), color);
    ui.painter().galley(egui::pos2(rect.center().x - text.size().x / 2.0, rect.bottom() - 17.0), text, v.text_color());
    w::tag(ui, name, resp)
}

fn has_options(tool: Tool) -> bool {
    use Tool::*;
    matches!(tool, Mirror | Offset | Fillet | Chamfer | Text | Polygon | Leader | Wall | Stair | Door | Window | RadiusDim | Dimension | Donut | Table | Polyline | Insert)
}

/// The settings of the current tool, in a row of label and field pairs.
fn tool_options(app: &mut CadApp, ui: &mut egui::Ui) {
    let field = |ui: &mut egui::Ui, label: &str, name: &str, v: &mut f64, speed: f64, min: f64| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(tr(label)).size(11.0));
            w::add(ui, name, egui::DragValue::new(v).speed(speed).range(min..=f64::MAX));
        });
    };
    match app.tool {
        Tool::Mirror => {
            w::checkbox(ui, &mut app.mirror_keep, "Keep original");
        }
        Tool::Offset => field(ui, "Distance", "Distance", &mut app.offset_dist, 0.1, 0.0),
        Tool::Fillet => field(ui, "Radius", "Radius", &mut app.fillet_radius, 0.1, 0.0),
        Tool::Chamfer => field(ui, "Distance", "Distance", &mut app.chamfer_dist, 0.1, 0.0),
        Tool::Text => {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(tr("Text")).size(11.0));
                // Two rows: Enter starts a new line (multi-line text).
                w::add(ui, "Text input", egui::TextEdit::multiline(&mut app.text_input).desired_rows(2).desired_width(140.0));
            });
            field(ui, "Height", "Height", &mut app.text_height, 0.1, 0.0);
        }
        Tool::Polygon => {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(tr("Sides")).size(11.0));
                w::add(ui, "Sides", egui::DragValue::new(&mut app.polygon_sides).range(3..=64));
            });
        }
        Tool::Leader => {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(tr("Text")).size(11.0));
                w::add(ui, "Text input", egui::TextEdit::singleline(&mut app.text_input).desired_width(110.0));
            });
            field(ui, "Text height", "Text height", &mut app.dim_text_height, 0.1, 0.0);
        }
        Tool::Wall => {
            field(ui, "Thickness", "Wall thickness", &mut app.wall_thickness, 1.0, 1.0);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(tr("Align")).size(11.0));
                let align = app.wall_align;
                w::combo(ui, "Wall align", egui::ComboBox::from_id_salt("wall_align").selected_text(format!("{align:?}")).width(80.0), |ui| {
                    for a in [WallAlign::Center, WallAlign::Left, WallAlign::Right] {
                        w::selectable_value(ui, &mut app.wall_align, a, &format!("{a:?}"));
                    }
                });
            });
        }
        Tool::Stair => {
            field(ui, "Width", "Stair width", &mut app.stair_width, 1.0, 1.0);
            field(ui, "Max riser", "Max riser", &mut app.stair_max_riser, 1.0, 1.0);
            field(ui, "Tread", "Tread", &mut app.stair_tread, 1.0, 1.0);
        }
        Tool::Door | Tool::Window => {
            let o = if app.tool == Tool::Door { &mut app.door } else { &mut app.window };
            field(ui, "Width", "Opening width", &mut o.width, 1.0, 1.0);
            field(ui, "Height", "Opening height", &mut o.height, 1.0, 1.0);
            field(ui, "Sill", "Opening sill", &mut o.sill, 1.0, 0.0);
        }
        Tool::RadiusDim => {
            w::checkbox(ui, &mut app.radial_diameter, "Diameter");
        }
        Tool::Dimension => field(ui, "Text height", "Text height", &mut app.dim_text_height, 0.1, 0.0),
        Tool::Donut => {
            field(ui, "Inside diameter", "Donut inside", &mut app.donut.0, 0.1, 0.0);
            field(ui, "Outside diameter", "Donut outside", &mut app.donut.1, 0.1, 0.0);
        }
        Tool::Polyline => field(ui, "Width", "Polyline width", &mut app.pline_width, 0.1, 0.0),
        Tool::Insert => {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(tr("Block")).size(11.0));
                let current = app.block_choice.and_then(|id| app.doc.block(id)).map_or(tr("(none)").to_string(), |b| b.name.clone());
                let blocks: Vec<(cad_document::BlockId, String)> = app.doc.blocks().map(|b| (b.id, b.name.clone())).collect();
                w::combo(ui, "Block choice", egui::ComboBox::from_id_salt("block_choice").selected_text(current).width(110.0), |ui| {
                    for (id, name) in blocks {
                        w::selectable_value(ui, &mut app.block_choice, Some(id), &name);
                    }
                });
            });
            field(ui, "Scale", "Block scale", &mut app.block_scale, 0.05, 0.001);
        }
        Tool::Table => {
            let max = cad_geometry::shape::TABLE_MAX;
            for (label, name, v) in [("Rows", "Table rows", &mut app.table.0), ("Columns", "Table columns", &mut app.table.1)] {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(tr(label)).size(11.0));
                    w::add(ui, name, egui::DragValue::new(v).range(1..=max));
                });
            }
            field(ui, "Column width", "Table column width", &mut app.table.2, 0.5, 1.0);
            field(ui, "Row height", "Table row height", &mut app.table.3, 0.5, 1.0);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_label_finds_a_tab() {
        assert_eq!(tab_of("Wall"), Some(RibbonTab::Architecture));
        assert_eq!(tab_of("Select"), Some(RibbonTab::Home));
        assert_eq!(tab_of("Trim"), Some(RibbonTab::Modify));
        assert_eq!(tab_of("Grid snap (F9)"), Some(RibbonTab::Home));
        assert_eq!(tab_of("Extrude"), None);
    }
}
