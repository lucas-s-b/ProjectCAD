//! Paper-space layouts (CADCraft layouts / FreeCAD sheets): a sheet of paper with viewports that each show a sketch
//! at a scale, printed with PLOT (`cad_import_export::layout_to_pdf`).
use crate::document::{Command, Document};
use crate::drafting::sketch::SketchId;
use cad_geometry::DVec2;
use serde::{Deserialize, Serialize};

pub type LayoutId = u32;

/// A window on the sheet that shows sketch `sketch`: its lower-left corner `at` and `size` on the paper (mm), the
/// model point at its centre, and `scale`, paper millimetres per model millimetre (1:50 is 0.02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Viewport {
    pub at: DVec2,
    pub size: DVec2,
    pub center: DVec2,
    pub scale: f64,
    pub sketch: SketchId,
    /// A view of the 3D model instead of the sketch (FreeCAD TechDraw); `center` is then in view millimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<crate::sheets::drawing::ModelView>,
}

impl Viewport {
    /// The paper point (mm) of a model point.
    pub fn to_paper(&self, p: DVec2) -> DVec2 {
        self.at + self.size / 2.0 + (p - self.center) * self.scale
    }

    /// True when a paper point lies inside the viewport.
    pub fn contains(&self, p: DVec2) -> bool {
        p.cmpge(self.at).all() && p.cmple(self.at + self.size).all()
    }
}

/// A sheet: name, paper size (width, height in mm) and viewports. Version 30.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub id: LayoutId,
    pub name: String,
    pub paper: DVec2,
    pub viewports: Vec<Viewport>,
    /// The title block in the lower-right corner, when shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<TitleBlock>,
}

/// The fields of a title block; the scale and the sheet name come from the layout.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleBlock {
    pub title: String,
    pub drawn_by: String,
    pub date: String,
}

/// Width and height of the title block, mm.
pub const TITLE_SIZE: DVec2 = DVec2::new(180.0, 32.0);

/// The scale of a viewport as text: "1:50", "2:1".
pub fn scale_text(s: f64) -> String {
    SCALES.iter().find(|(_, v)| (v - s).abs() < 1e-12).map_or_else(|| if s >= 1.0 { format!("{s:.3}:1") } else { format!("1:{:.3}", 1.0 / s) }, |(n, _)| n.to_string())
}

/// Paper sizes offered in the app: ISO A4 to A0, landscape (mm).
pub const PAPERS: [(&str, DVec2); 5] = [
    ("A4", DVec2::new(297.0, 210.0)),
    ("A3", DVec2::new(420.0, 297.0)),
    ("A2", DVec2::new(594.0, 420.0)),
    ("A1", DVec2::new(841.0, 594.0)),
    ("A0", DVec2::new(1189.0, 841.0)),
];

/// Scales offered for viewports, as (label, paper mm per model mm).
pub const SCALES: [(&str, f64); 9] = [
    ("2:1", 2.0),
    ("1:1", 1.0),
    ("1:2", 0.5),
    ("1:5", 0.2),
    ("1:10", 0.1),
    ("1:20", 0.05),
    ("1:50", 0.02),
    ("1:100", 0.01),
    ("1:200", 0.005),
];

/// Margin between the paper edge and a new viewport, mm.
pub const MARGIN: f64 = 10.0;

impl Layout {
    /// The title block as paper shapes (frame, rows and texts), its lower-right corner on the margin; none when off.
    pub fn title_shapes(&self) -> Vec<cad_geometry::Shape> {
        use cad_geometry::Shape;
        let Some(t) = &self.title else { return Vec::new() };
        let hi = DVec2::new(self.paper.x - MARGIN, MARGIN);
        let lo = hi - DVec2::new(TITLE_SIZE.x, 0.0);
        let top = lo.y + TITLE_SIZE.y;
        let mut out = vec![Shape::rect(lo, DVec2::new(hi.x, top))];
        // The title across the top half; drawn by, date, scale and sheet in four cells below.
        let mid = lo.y + TITLE_SIZE.y / 2.0;
        out.push(Shape::Line { a: DVec2::new(lo.x, mid), b: DVec2::new(hi.x, mid) });
        let cell = TITLE_SIZE.x / 4.0;
        for k in 1..4 {
            let x = lo.x + cell * f64::from(k);
            out.push(Shape::Line { a: DVec2::new(x, lo.y), b: DVec2::new(x, mid) });
        }
        let text = |pos: DVec2, height: f64, s: &str| (!s.trim().is_empty()).then(|| Shape::Text { pos, height, angle: 0.0, text: s.to_string() });
        let scale = self.viewports.first().map_or(String::new(), |v| scale_text(v.scale));
        out.extend(text(DVec2::new(lo.x + 3.0, mid + 5.0), 7.0, &t.title));
        for (k, (label, value)) in [("Drawn", t.drawn_by.as_str()), ("Date", t.date.as_str()), ("Scale", scale.as_str()), ("Sheet", self.name.as_str())].iter().enumerate() {
            let x = lo.x + cell * k as f64 + 2.0;
            out.extend(text(DVec2::new(x, mid - 5.0), 2.0, label));
            out.extend(text(DVec2::new(x, lo.y + 3.5), 3.5, value));
        }
        out
    }

    /// A new layout on A3 with one viewport over the sheet less the margin, showing `sketch` round its extents (or
    /// the origin) at the largest offered scale that fits.
    pub fn new(id: LayoutId, doc: &Document, sketch: SketchId) -> Layout {
        let paper = PAPERS[1].1;
        let mut lay = Layout { id, name: format!("Layout {id}"), paper, viewports: Vec::new(), title: None };
        lay.viewports.push(lay.fitted_viewport(doc, sketch));
        lay
    }

    /// A viewport over the sheet less the margin, fitted to the extents of `sketch`.
    pub fn fitted_viewport(&self, doc: &Document, sketch: SketchId) -> Viewport {
        let size = self.paper - DVec2::splat(2.0 * MARGIN);
        let ext = doc
            .entities_in(sketch)
            .filter(|e| !e.shape.is_solid())
            .map(|e| e.shape.bbox())
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        let (center, extent) = ext.map_or((DVec2::ZERO, DVec2::ZERO), |(lo, hi)| (((lo + hi) / 2.0).truncate(), (hi - lo).truncate()));
        let scale = SCALES.iter().map(|s| s.1).find(|s| (extent * *s).cmple(size).all()).unwrap_or(SCALES[SCALES.len() - 1].1);
        Viewport { at: DVec2::splat(MARGIN), size, center, scale, sketch, model: None }
    }
}

impl Document {
    pub fn layouts(&self) -> impl Iterator<Item = &Layout> {
        self.layouts.values()
    }

    pub fn layout(&self, id: LayoutId) -> Option<&Layout> {
        self.layouts.get(&id)
    }

    pub fn next_layout_id(&self) -> LayoutId {
        self.layouts.keys().next_back().map_or(1, |k| k + 1)
    }

    pub(crate) fn check_layout(&self, l: &Layout) -> Result<(), &'static str> {
        if l.name.trim().is_empty() {
            return Err("the name is empty");
        }
        if !(l.paper.is_finite() && l.paper.cmpgt(DVec2::ZERO).all()) {
            return Err("the paper size must be positive");
        }
        for v in &l.viewports {
            if !(v.at.is_finite() && v.size.is_finite() && v.center.is_finite() && v.size.cmpgt(DVec2::ZERO).all()) {
                return Err("a viewport needs a positive size");
            }
            if !(v.scale.is_finite() && v.scale > 0.0) {
                return Err("a viewport scale must be positive");
            }
            if !self.sketches.contains_key(&v.sketch) {
                return Err("a viewport shows a sketch that does not exist");
            }
        }
        Ok(())
    }
}

/// The command that stores `layout`: added when new, else replaced.
pub fn store(doc: &Document, layout: Layout) -> Command {
    if doc.layout(layout.id).is_some() { Command::SetLayout(layout) } else { Command::AddLayout(layout) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_maps_model_to_paper_and_fits() {
        let v = Viewport { at: DVec2::new(10.0, 10.0), size: DVec2::new(100.0, 50.0), center: DVec2::new(1000.0, 0.0), scale: 0.02, sketch: 0, model: None };
        assert!(v.to_paper(DVec2::new(1000.0, 0.0)).distance(DVec2::new(60.0, 35.0)) < 1e-12);
        assert!(v.to_paper(DVec2::new(2000.0, 0.0)).distance(DVec2::new(80.0, 35.0)) < 1e-12);
        assert!(v.contains(DVec2::new(10.0, 60.0)) && !v.contains(DVec2::new(9.0, 20.0)));
        let mut d = Document::new("p");
        d.apply(Command::Add(crate::Entity {
            id: 1,
            name: "l".into(),
            shape: cad_geometry::Shape::Line { a: DVec2::ZERO, b: DVec2::new(5000.0, 0.0) },
            layer: 0,
            sketch: 0,
            construction: false,
            group: None,
            meta: Default::default(),
            order: 0,
            width: 0.0,
        }))
        .unwrap();
        // 5 m on an A3 sheet less 20 mm: 1:20 is the largest offered scale that fits 400 mm.
        let l = Layout::new(1, &d, 0);
        assert_eq!(l.viewports[0].scale, 0.05);
        assert_eq!(d.apply(store(&d, l.clone())).unwrap(), Command::RemoveLayout(1));
        assert!(d.apply(Command::AddLayout(Layout { id: 2, paper: DVec2::ZERO, ..l })).is_err());
    }
}
