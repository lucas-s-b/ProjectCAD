//! Paper space (CADCraft layouts / FreeCAD sheets and TechDraw): the open layout drawn as a sheet with its viewports
//! (sketches or projected views of the 3D model), its title block, a row of layout controls over it, and plots.
use crate::app::CadApp;
use crate::ui::i18n::tr;
use crate::ui::widgets as w;
use cad_document::paper::{self, Layout, PAPERS, SCALES};
use cad_document::{Command, LayoutId, ModelView, TitleBlock, ViewDir, ViewGeometry, Viewport};
use cad_geometry::{DVec2, DVec3};
use eframe::egui::{self, Color32, Stroke, StrokeKind};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Margin round the sheet in the view, pixels.
const VIEW_MARGIN: f32 = 16.0;

/// Light screen colours would vanish on white paper.
fn on_paper([r, g, b]: [u8; 3]) -> Color32 {
    if r >= 200 && g >= 200 && b >= 200 { Color32::BLACK } else { Color32::from_rgb(r, g, b) }
}

/// Opens a new layout of the active sketch, as one undo step.
pub fn add_layout(app: &mut CadApp) {
    // The active sketch, or when it is empty the sketch with the most entities (a house's levels, say).
    let count = |id: u32| app.doc.entities_in(id).count();
    let sketch = if count(app.sketch) > 0 { app.sketch } else { app.doc.sketches().map(|s| s.id).max_by_key(|id| count(*id)).unwrap_or(app.sketch) };
    let layout = Layout::new(app.doc.next_layout_id(), &app.doc, sketch);
    let id = layout.id;
    app.exec(vec![Command::AddLayout(layout)]);
    if app.doc.layout(id).is_some() {
        app.paper = Some(id);
        app.paper_vp = Some(0);
    }
}

/// Stores an edited layout; a run of name or title edits is one undo step.
fn store(app: &mut CadApp, layout: Layout, typing: bool) {
    let cmd = paper::store(&app.doc, layout);
    if typing {
        app.exec_merged(vec![cmd], u64::MAX - 4);
    } else {
        app.exec(vec![cmd]);
    }
}

/// The bodies a model view shows: shown bodies and placed components.
fn bodies(app: &CadApp) -> Vec<Arc<cad_document::Body>> {
    app.shown_bodies().map(|(_, b)| b.clone()).chain(app.placed_components().map(|(_, b)| b.clone())).collect()
}

/// The projected extents of the bodies in a view direction: (centre, size) in view millimetres.
fn view_extent(app: &CadApp, dir: ViewDir) -> Option<(DVec2, DVec2)> {
    let (u, v, _) = dir.basis();
    let pts: Vec<DVec3> = bodies(app)
        .iter()
        .flat_map(|b| {
            let (lo, hi) = b.bbox();
            (0..8).map(move |k| DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z }))
        })
        .collect();
    let (lo, hi) = pts.iter().map(|p| DVec2::new(p.dot(u), p.dot(v))).fold(None, |acc: Option<(DVec2, DVec2)>, p| Some(acc.map_or((p, p), |(a, b)| (a.min(p), b.max(p)))))?;
    Some(((lo + hi) / 2.0, hi - lo))
}

/// The largest offered scale at which `size` fits in `room` (paper mm), with room for dimensions.
fn fit_scale(size: DVec2, room: DVec2) -> f64 {
    SCALES.iter().map(|s| s.1).find(|s| (size * *s).cmple(room * 0.8).all()).unwrap_or(SCALES[SCALES.len() - 1].1)
}

/// The geometry of model viewport `i` of `layout`, from the cache while the model and the viewport are unchanged.
pub fn view_geometry(app: &mut CadApp, layout: &Layout, i: usize) -> Option<Arc<ViewGeometry>> {
    let v = layout.viewports.get(i)?;
    let mv = v.model.as_ref()?;
    let bodies = bodies(app);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{mv:?} {}", v.scale).hash(&mut h);
    for b in &bodies {
        (Arc::as_ptr(b) as usize).hash(&mut h);
    }
    let key = h.finish();
    if let Some((k, g)) = app.view_cache.get(&(layout.id, i))
        && *k == key
    {
        return Some(g.clone());
    }
    let refs: Vec<&cad_document::Body> = bodies.iter().map(|b| b.as_ref()).collect();
    let g = Arc::new(cad_document::drawing::project(&refs, mv, v.scale));
    app.view_cache.insert((layout.id, i), (key, g.clone()));
    Some(g)
}

/// Every viewport's model view geometry (None for sketch viewports), for a plot.
pub fn all_views(app: &mut CadApp, layout: &Layout) -> Vec<Option<ViewGeometry>> {
    (0..layout.viewports.len()).map(|i| view_geometry(app, layout, i).map(|g| (*g).clone())).collect()
}

/// Sheet to screen: (pixels per paper mm, screen point of the paper origin) fitting the sheet in `rect`.
fn fit(rect: egui::Rect, paper: DVec2) -> (f32, egui::Pos2) {
    let pz = ((rect.width() - 2.0 * VIEW_MARGIN) / paper.x as f32).min((rect.height() - 2.0 * VIEW_MARGIN) / paper.y as f32).max(0.01);
    let origin = rect.center() + egui::vec2(-(paper.x as f32) * pz / 2.0, paper.y as f32 * pz / 2.0);
    (pz, origin)
}

fn to_screen(pz: f32, origin: egui::Pos2, p: DVec2) -> egui::Pos2 {
    origin + egui::vec2(p.x as f32 * pz, -(p.y as f32) * pz)
}

/// Points the 2D camera so that the 2D drawing code maps viewport `v`'s coordinates onto the sheet on screen.
fn aim(app: &mut CadApp, v: &Viewport, paper: DVec2, rect: egui::Rect, sheet: egui::Rect, pz: f32) {
    app.cam2d.zoom = v.scale * f64::from(pz);
    // The view rect's centre and the sheet's centre on screen differ by `offset` paper millimetres.
    let offset = DVec2::new(f64::from(sheet.center().x - rect.center().x), f64::from(rect.center().y - sheet.center().y)) / f64::from(pz);
    app.cam2d.center = v.center - (v.at + v.size / 2.0 - paper / 2.0 + offset) / v.scale;
}

pub fn show(app: &mut CadApp, ui: &mut egui::Ui, id: LayoutId) {
    let Some(layout) = app.doc.layout(id).cloned() else {
        app.paper = None;
        return;
    };
    controls(app, ui, &layout);
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(70));
    let (pz, origin) = fit(rect, layout.paper);
    let sheet = egui::Rect::from_two_pos(origin, to_screen(pz, origin, layout.paper));
    painter.rect_filled(sheet.translate(egui::vec2(4.0, 4.0)), 0.0, Color32::from_black_alpha(90));
    painter.rect_filled(sheet, 0.0, Color32::WHITE);
    let saved = app.cam2d;
    for (i, v) in layout.viewports.iter().enumerate() {
        let vr = egui::Rect::from_two_pos(to_screen(pz, origin, v.at), to_screen(pz, origin, v.at + v.size));
        let clip = painter.with_clip_rect(vr.intersect(rect));
        let geometry = view_geometry(app, &layout, i);
        aim(app, v, layout.paper, rect, sheet, pz);
        match &geometry {
            Some(g) => draw_view(app, &clip, rect, g),
            None if v.model.is_some() => {}
            None => {
                for e in app.doc.entities_in(v.sketch).filter(|e| app.visible(e) && !e.construction && !e.shape.is_solid()) {
                    let stroke = Stroke::new(crate::drafting::view2d::stroke_width(app, e, false), on_paper(app.color(e)));
                    crate::drafting::view2d::draw_styled(app, &clip, rect, &e.shape, stroke, &crate::drafting::view2d::dash_pixels(app, e));
                }
            }
        }
        let picked = app.paper_vp == Some(i);
        let frame = if picked { Stroke::new(2.0, Color32::from_rgb(40, 120, 230)) } else { Stroke::new(1.0, Color32::from_gray(90)) };
        painter.rect_stroke(vr, 0.0, frame, StrokeKind::Middle);
    }
    // The title block in paper millimetres: a viewport at 1:1 over the whole sheet.
    let whole = Viewport { at: DVec2::ZERO, size: layout.paper, center: layout.paper / 2.0, scale: 1.0, sketch: 0, model: None };
    aim(app, &whole, layout.paper, rect, sheet, pz);
    for s in layout.title_shapes() {
        crate::drafting::view2d::draw_shape(app, &painter, rect, &s, Stroke::new(1.0, Color32::BLACK));
    }
    app.cam2d = saved;
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let p = DVec2::new(f64::from((pos.x - origin.x) / pz), f64::from((origin.y - pos.y) / pz));
        app.paper_vp = layout.viewports.iter().rposition(|v| v.contains(p));
    }
    painter.text(
        sheet.left_bottom() + egui::vec2(0.0, 4.0),
        egui::Align2::LEFT_TOP,
        format!("{}  {} x {} mm", layout.name, layout.paper.x, layout.paper.y),
        egui::FontId::proportional(12.0),
        Color32::from_gray(220),
    );
}

/// A model view through the aimed camera: cut grey and hatched, hidden edges dashed, visible edges, dimensions.
fn draw_view(app: &CadApp, painter: &egui::Painter, rect: egui::Rect, g: &ViewGeometry) {
    let s = |p: DVec2| app.cam2d.world_to_screen(rect, p);
    // One mesh without feathering: anti-aliased sliver triangles would draw long spikes.
    let mut mesh = egui::Mesh::default();
    for p in g.cut.iter().flatten() {
        mesh.colored_vertex(s(*p), Color32::from_gray(215));
    }
    mesh.indices = (0..mesh.vertices.len() as u32).collect();
    painter.add(egui::Shape::mesh(mesh));
    for [a, b] in &g.hatch {
        painter.line_segment([s(*a), s(*b)], Stroke::new(0.6, Color32::from_gray(60)));
    }
    for [a, b] in &g.hidden {
        painter.extend(egui::Shape::dashed_line(&[s(*a), s(*b)], Stroke::new(0.8, Color32::from_gray(110)), 5.0, 3.0));
    }
    for [a, b] in &g.visible {
        painter.line_segment([s(*a), s(*b)], Stroke::new(1.4, Color32::BLACK));
    }
    for d in &g.dims {
        crate::drafting::view2d::draw_shape(app, painter, rect, d, Stroke::new(1.0, Color32::BLACK));
    }
}

/// Front, Top, Right and Iso views of the model in the four quarters of the sheet (FreeCAD's projection group), at
/// one scale that fits them all, in place of the layout's viewports.
fn standard_views(app: &CadApp, layout: &mut Layout) {
    let room = (layout.paper - DVec2::splat(2.0 * paper::MARGIN)) / 2.0;
    let dirs = [(ViewDir::Top, 0.0, 1.0), (ViewDir::Iso, 1.0, 1.0), (ViewDir::Front, 0.0, 0.0), (ViewDir::Right, 1.0, 0.0)];
    let ext: Vec<Option<(DVec2, DVec2)>> = dirs.iter().map(|d| view_extent(app, d.0)).collect();
    let scale = ext.iter().flatten().map(|(_, size)| fit_scale(*size, room)).fold(f64::INFINITY, f64::min);
    let scale = if scale.is_finite() { scale } else { 1.0 };
    layout.viewports = dirs
        .iter()
        .zip(ext)
        .map(|(&(dir, cx, cy), e)| Viewport {
            at: DVec2::splat(paper::MARGIN) + room * DVec2::new(cx, cy),
            size: room,
            center: e.map_or(DVec2::ZERO, |e| e.0),
            scale,
            sketch: 0,
            model: Some(ModelView { dir, section: None, hidden: dir != ViewDir::Iso, dims: dir != ViewDir::Iso }),
        })
        .collect();
}

/// The layout's controls: name, paper, the picked viewport (what it shows, scale, centre), viewports, title block,
/// plots, delete.
fn controls(app: &mut CadApp, ui: &mut egui::Ui, layout: &Layout) {
    let mut edited = layout.clone();
    let mut typing = false;
    ui.horizontal_wrapped(|ui| {
        typing |= w::add(ui, "Layout name", egui::TextEdit::singleline(&mut edited.name).desired_width(100.0)).changed();
        let paper_name = PAPERS.iter().find(|p| p.1 == layout.paper).map_or("Custom", |p| p.0);
        w::combo(ui, "Paper", egui::ComboBox::from_id_salt("paper_size").selected_text(paper_name).width(60.0), |ui| {
            for (name, size) in PAPERS {
                w::selectable_value(ui, &mut edited.paper, size, name);
            }
        });
        ui.separator();
        if let Some(i) = app.paper_vp.filter(|i| *i < edited.viewports.len()) {
            viewport_controls(app, ui, &mut edited.viewports[i]);
            if w::button(ui, "Delete viewport").clicked() {
                edited.viewports.remove(i);
                app.paper_vp = None;
            }
        }
        if w::button(ui, "Add viewport").clicked() {
            // A new viewport over the lower-right quarter of the sheet, showing what the first one shows.
            let sketch = edited.viewports.first().map_or(app.sketch, |v| v.sketch);
            let mut v = edited.fitted_viewport(&app.doc, sketch);
            v.size /= 2.0;
            v.at = edited.paper / 2.0 - DVec2::splat(paper::MARGIN / 2.0);
            v.at.y = paper::MARGIN;
            edited.viewports.push(v);
            app.paper_vp = Some(edited.viewports.len() - 1);
        }
        if w::button(ui, "Standard views").clicked() {
            standard_views(app, &mut edited);
            app.paper_vp = Some(0);
        }
        ui.separator();
        let mut on = edited.title.is_some();
        if w::checkbox(ui, &mut on, "Title block").changed() {
            edited.title = on.then(|| TitleBlock { title: app.doc.name.clone(), ..Default::default() });
        }
        if let Some(t) = &mut edited.title {
            for (name, field) in [("Title", &mut t.title), ("Drawn by", &mut t.drawn_by), ("Date", &mut t.date)] {
                ui.label(tr(name));
                typing |= w::add(ui, &format!("Title block {name}"), egui::TextEdit::singleline(field).desired_width(80.0)).changed();
            }
        }
        ui.separator();
        if w::button(ui, "Plot to PDF...").clicked() {
            app.export_dialog("pdf");
        }
        if w::button(ui, "Plot to SVG...").clicked() {
            app.export_dialog("svg");
        }
        if w::button(ui, "Delete layout").clicked() {
            app.exec(vec![Command::RemoveLayout(layout.id)]);
            app.paper = None;
        }
    });
    if edited != *layout && app.doc.layout(layout.id).is_some() && !edited.name.trim().is_empty() {
        store(app, edited, typing);
    }
    ui.separator();
}

/// What the picked viewport shows (a sketch or a model view), its scale and centre, and the model view's options.
fn viewport_controls(app: &CadApp, ui: &mut egui::Ui, v: &mut Viewport) {
    let shown = v.model.as_ref().map_or("Sketch", |m| m.dir.name());
    let before = v.model.as_ref().map(|m| m.dir);
    let mut choice = before;
    w::combo(ui, "Viewport view", egui::ComboBox::from_id_salt("vp_view").selected_text(tr(shown)).width(70.0), |ui| {
        w::selectable_value(ui, &mut choice, None, "Sketch");
        for d in ViewDir::ALL {
            w::selectable_value(ui, &mut choice, Some(d), d.name());
        }
    });
    if choice != before {
        v.model = choice.map(|dir| ModelView { dir, section: None, hidden: true, dims: false });
        // Centre on what the viewport now shows.
        v.center = match choice {
            Some(dir) => view_extent(app, dir).map_or(DVec2::ZERO, |e| e.0),
            None => app
                .doc
                .entities_in(v.sketch)
                .map(|e| e.shape.bbox())
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
                .map_or(DVec2::ZERO, |(lo, hi)| ((lo + hi) / 2.0).truncate()),
        };
    }
    let scale = SCALES.iter().find(|s| (s.1 - v.scale).abs() < 1e-12).map_or("Custom", |s| s.0);
    w::combo(ui, "Viewport scale", egui::ComboBox::from_id_salt("vp_scale").selected_text(scale).width(60.0), |ui| {
        for (name, s) in SCALES {
            w::selectable_value(ui, &mut v.scale, s, name);
        }
    });
    match &mut v.model {
        None => {
            let sketch_name = app.doc.sketch(v.sketch).map_or("?".to_string(), |s| s.name.clone());
            let sketches: Vec<(u32, String)> = app.doc.sketches().map(|s| (s.id, s.name.clone())).collect();
            w::combo(ui, "Viewport sketch", egui::ComboBox::from_id_salt("vp_sketch").selected_text(sketch_name).width(90.0), |ui| {
                for (id, name) in sketches {
                    w::selectable_value(ui, &mut v.sketch, id, &name);
                }
            });
        }
        Some(m) => {
            if let Some(axis) = m.dir.axis() {
                let mut on = m.section.is_some();
                if w::checkbox(ui, &mut on, "Section").changed() {
                    // A new section cuts through the middle of the model along the view's axis.
                    let middle = bodies(app).iter().map(|b| b.bbox()).reduce(|x, y| (x.0.min(y.0), x.1.max(y.1))).map(|(lo, hi)| (lo[axis] + hi[axis]) / 2.0);
                    m.section = on.then(|| middle.unwrap_or(0.0));
                }
                if let Some(o) = &mut m.section {
                    w::add(ui, "Section offset", egui::DragValue::new(o).speed(1.0));
                }
            }
            w::checkbox(ui, &mut m.hidden, "Hidden lines");
            w::checkbox(ui, &mut m.dims, "Dimensions");
        }
    }
    ui.label(tr("Centre"));
    w::add(ui, "Viewport x", egui::DragValue::new(&mut v.center.x).speed(1.0));
    w::add(ui, "Viewport y", egui::DragValue::new(&mut v.center.y).speed(1.0));
}
