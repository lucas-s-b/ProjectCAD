//! The part generators in the Model tab: kind buttons and "Add part" (a part feature on the active sketch), and the
//! fields of a selected part feature.
use crate::app::CadApp;
use crate::ui::widgets as w;
use cad_document::{BodyOp, FeatureKind, HoleType, PartDef, Target};
use eframe::egui;

/// Kind buttons and "Add part": a part with the default values at (0, 0) of the active sketch, as a new body; it
/// becomes the selected feature, so its fields show in the editor.
pub fn controls(app: &mut CadApp, ui: &mut egui::Ui) {
    let defaults = PartDef::defaults();
    ui.horizontal_wrapped(|ui| {
        for (i, d) in defaults.iter().enumerate() {
            w::selectable_value(ui, &mut app.part_choice, i, d.label());
        }
    });
    if w::button(ui, "Add part").clicked() {
        add(app, defaults[app.part_choice].clone());
    }
}

/// Adds `def` with its default values at (0, 0) of the active sketch and selects it: a hole cuts the bodies, any
/// other part is a new body.
pub fn add(app: &mut CadApp, def: PartDef) {
    let label = def.label();
    let op = if matches!(def, PartDef::Hole { .. }) { BodyOp::Cut } else { BodyOp::New };
    let kind = FeatureKind::Part { def, sketch: app.sketch, x: "0".into(), y: "0".into(), op, target: Target::Auto };
    let id = crate::modeling::model_features::add_feature(app, label, kind);
    if app.doc.feature(id).is_some() {
        app.feature_sel = Some(id);
    }
}

/// The parameter fields of a part (text fields commit through `field`); true when "Add step", "Remove step" or
/// "Modelled thread" changed the part.
pub fn fields(ui: &mut egui::Ui, def: &mut PartDef, field: &mut dyn FnMut(&mut egui::Ui, &str, &mut String)) -> bool {
    match def {
        PartDef::Gear { module, teeth, pressure, width, bore } => {
            [("Gear module", module), ("Gear teeth", teeth), ("Pressure angle", pressure), ("Face width", width), ("Gear bore", bore)]
                .into_iter()
                .for_each(|(l, t)| field(ui, l, t));
            false
        }
        PartDef::Shaft { steps, chamfer } => {
            for (i, [d, l]) in steps.iter_mut().enumerate() {
                field(ui, &format!("Step {} diameter", i + 1), d);
                field(ui, &format!("Step {} length", i + 1), l);
            }
            field(ui, "Shaft chamfer", chamfer);
            let mut changed = false;
            ui.horizontal(|ui| {
                if w::button(ui, "Add step").clicked() {
                    let last = steps.last().cloned().unwrap_or_else(|| ["10 mm".into(), "10 mm".into()]);
                    steps.push(last);
                    changed = true;
                }
                if w::add_enabled(ui, steps.len() > 1, "Remove step", egui::Button::new("Remove step")).clicked() {
                    steps.pop();
                    changed = true;
                }
            });
            changed
        }
        PartDef::Spring { wire, mean, pitch, turns } => {
            [("Wire diameter", wire), ("Mean diameter", mean), ("Spring pitch", pitch), ("Spring turns", turns)]
                .into_iter()
                .for_each(|(l, t)| field(ui, l, t));
            false
        }
        PartDef::Bolt { size, length, modelled } => {
            field(ui, "Thread size", size);
            field(ui, "Bolt length", length);
            w::checkbox(ui, modelled, "Modelled thread").changed()
        }
        PartDef::Nut { size, modelled } => {
            field(ui, "Thread size", size);
            w::checkbox(ui, modelled, "Modelled thread").changed()
        }
        PartDef::Bearing { size } => {
            field(ui, "Bearing size", size);
            false
        }
        PartDef::Cone { bottom, top, height } => {
            [("Bottom diameter", bottom), ("Top diameter", top), ("Cone height", height)].into_iter().for_each(|(l, t)| field(ui, l, t));
            false
        }
        PartDef::Torus { ring, tube } => {
            field(ui, "Ring diameter", ring);
            field(ui, "Tube diameter", tube);
            false
        }
        PartDef::Wedge { length, width, height, top } => {
            [("Wedge length", length), ("Wedge width", width), ("Wedge height", height), ("Top length", top)]
                .into_iter()
                .for_each(|(l, t)| field(ui, l, t));
            false
        }
        PartDef::Prism { sides, diameter, height } => {
            [("Prism sides", sides), ("Prism diameter", diameter), ("Prism height", height)].into_iter().for_each(|(l, t)| field(ui, l, t));
            false
        }
        PartDef::Hole { diameter, depth, head, head_diameter, head_depth, angle, point } => {
            field(ui, "Hole diameter", diameter);
            field(ui, "Hole depth", depth);
            let before = *head;
            w::combo(ui, "Hole type", egui::ComboBox::from_id_salt("hole_type").selected_text(crate::ui::i18n::tr(hole_name(*head))), |ui| {
                for t in [HoleType::Plain, HoleType::Counterbore, HoleType::Countersink] {
                    w::selectable_value(ui, head, t, hole_name(t));
                }
            });
            match head {
                HoleType::Plain => {}
                HoleType::Counterbore => {
                    field(ui, "Head diameter", head_diameter);
                    field(ui, "Counterbore depth", head_depth);
                }
                HoleType::Countersink => {
                    field(ui, "Head diameter", head_diameter);
                    field(ui, "Countersink angle", angle);
                }
            }
            w::checkbox(ui, point, "Drill point").changed() || *head != before
        }
    }
}

fn hole_name(t: HoleType) -> &'static str {
    match t {
        HoleType::Plain => "Plain",
        HoleType::Counterbore => "Counterbore",
        HoleType::Countersink => "Countersink",
    }
}
