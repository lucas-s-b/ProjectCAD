//! The Model tab's "Validation report": runs the analytic benchmarks (`cad_document::benchmarks`) on demand and lists
//! them. Only these fixed cases are ever labelled "validated against <case>"; studies keep their approximate label.
use crate::analysis::analysis_worker::{JobKind, JobOutput};
use crate::app::CadApp;
use crate::ui::widgets as w;
use eframe::egui::{self, Color32, RichText};
use std::time::Instant;

pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    ui.separator();
    if !w::section(ui, "Validation report") {
        return;
    }
    ui.small("Studies you run stay approximate. These fixed cases run the same mesher, solver, mass properties and loop solver against analytic results; a case within its tolerance is validated against it.");
    if w::add_enabled(ui, app.jobs.running().is_none(), "Run benchmarks", egui::Button::new("Run benchmarks")).clicked() {
        app.jobs.start(ui.ctx(), JobKind::Validation, None, || {
            let start = Instant::now();
            let rows = cad_document::benchmarks();
            JobOutput::Validation(start.elapsed().as_secs_f64() * 1000.0, rows)
        });
    }
    let Some((ms, result)) = &app.validation else {
        ui.small("Runs in the background in about a second; docs/VALIDATION.md is the same report (cargo run --release -p cad-bench -- validate).");
        return;
    };
    let rows = match result {
        Ok(rows) => rows,
        Err(err) => {
            ui.label(RichText::new(format!("benchmarks: {err}")).color(Color32::RED));
            return;
        }
    };
    let summary = format!("{} of {} cases within tolerance ({ms:.0} ms)", rows.iter().filter(|b| b.passed()).count(), rows.len());
    let resp = ui.label(&summary);
    w::tag(ui, &summary, resp);
    for b in rows {
        ui.label(format!(
            "{}, {}: {:.6} against {:.6} ({}); error {:+.2e}, tolerance {:.0e}; {}",
            b.case, b.quantity, b.result, b.reference, b.formula, b.error(), b.tolerance, b.mesh
        ));
        let label = b.accuracy().to_string();
        let color = if b.passed() { Color32::from_rgb(80, 180, 80) } else { Color32::RED };
        let resp = ui.small(RichText::new(&label).color(color));
        w::tag(ui, &label, resp);
    }
}
