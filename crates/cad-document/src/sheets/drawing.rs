//! Drawing views of the model (FreeCAD TechDraw): orthographic and isometric projections of the bodies with hidden
//! lines found by ray casting, section views on an axis-aligned plane with a hatched cut, and overall dimensions.
use cad_geometry::annot::hatch_lines;
use cad_geometry::{DVec2, DVec3, Shape};
use cad_modeler::{Body, Bvh};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The direction a drawing view looks from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewDir {
    Front,
    Back,
    Right,
    Left,
    Top,
    Bottom,
    Iso,
}

impl ViewDir {
    pub const ALL: [ViewDir; 7] = [ViewDir::Front, ViewDir::Top, ViewDir::Right, ViewDir::Left, ViewDir::Back, ViewDir::Bottom, ViewDir::Iso];

    pub fn name(self) -> &'static str {
        match self {
            ViewDir::Front => "Front",
            ViewDir::Back => "Back",
            ViewDir::Right => "Right",
            ViewDir::Left => "Left",
            ViewDir::Top => "Top",
            ViewDir::Bottom => "Bottom",
            ViewDir::Iso => "Iso",
        }
    }

    /// (right, up, toward the viewer) of the view, unit vectors. Front looks along +Y, as the 3D view's front view.
    pub fn basis(self) -> (DVec3, DVec3, DVec3) {
        let w = match self {
            ViewDir::Front => DVec3::NEG_Y,
            ViewDir::Back => DVec3::Y,
            ViewDir::Right => DVec3::X,
            ViewDir::Left => DVec3::NEG_X,
            ViewDir::Top => return (DVec3::X, DVec3::Y, DVec3::Z),
            ViewDir::Bottom => return (DVec3::X, DVec3::NEG_Y, DVec3::NEG_Z),
            ViewDir::Iso => DVec3::new(1.0, -1.0, 1.0).normalize(),
        };
        let u = DVec3::Z.cross(w).normalize();
        (u, w.cross(u), w)
    }

    /// The axis a section of this view cuts across (0, 1, 2 = X, Y, Z); None for the isometric view.
    pub fn axis(self) -> Option<usize> {
        match self {
            ViewDir::Front | ViewDir::Back => Some(1),
            ViewDir::Right | ViewDir::Left => Some(0),
            ViewDir::Top | ViewDir::Bottom => Some(2),
            ViewDir::Iso => None,
        }
    }
}

/// What a model viewport shows: the view direction, a section plane `section` mm along the view's axis (the part
/// between the plane and the viewer is cut away), hidden lines dashed, and the overall width and height dimensioned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelView {
    pub dir: ViewDir,
    #[serde(default)]
    pub section: Option<f64>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub dims: bool,
}

/// The 2D geometry of a model view, in view millimetres (right, up): visible and hidden edges, the cut surface of a
/// section as triangles and hatch lines, and dimension shapes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewGeometry {
    pub visible: Vec<[DVec2; 2]>,
    pub hidden: Vec<[DVec2; 2]>,
    pub cut: Vec<[DVec2; 3]>,
    pub hatch: Vec<[DVec2; 2]>,
    pub dims: Vec<Shape>,
}

/// A 2D point rounded to the tolerance, for matching cut-triangle edges.
type Key = (i64, i64);

/// Paper millimetres of dimension text and hatch spacing.
const TEXT_MM: f64 = 3.5;
const HATCH_MM: f64 = 2.5;
/// Pieces an edge is cut into at most for the visibility test, and the piece length as a share of the model size.
const MAX_PIECES: usize = 64;
const PIECE: f64 = 1.0 / 300.0;

/// The edges a view draws, each with the unit vector the visibility sample moves along (into the material beside a
/// crease, out of it beside an outline): edges between faces, and edges
/// between triangles of one face that face the viewer and away from it (the outline of a cylinder seen from the side).
fn view_edges(body: &Body, w: DVec3) -> Vec<([DVec3; 2], DVec3)> {
    let pos = &body.mesh.positions;
    let tris = body.mesh.indices.as_chunks::<3>().0;
    let normal = |t: &[u32; 3]| (pos[t[1] as usize] - pos[t[0] as usize]).cross(pos[t[2] as usize] - pos[t[0] as usize]).normalize_or_zero();
    let mut by_edge: HashMap<(u32, u32), usize> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        for k in 0..3 {
            by_edge.insert((t[k], t[(k + 1) % 3]), i);
        }
    }
    let mut out = Vec::new();
    for (i, t) in tris.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let Some(&j) = by_edge.get(&(b, a)).filter(|_| a < b) else { continue };
            let (ni, nj) = (normal(t), normal(&tris[j]));
            let crease = body.tri_face[i] != body.tri_face[j];
            // Facing the viewer, edge-on or away; an edge-on facet's two edges project onto one line.
            let side = |n: DVec3| if n.dot(w).abs() < 1e-9 { 0 } else { n.dot(w).signum() as i32 };
            let inward = -(ni + nj).normalize_or_zero();
            if crease {
                out.push(([pos[a as usize], pos[b as usize]], inward));
            } else if side(ni) != side(nj) {
                // An outline of a curved face: the sample moves out of the material, so its ray does not run along
                // the inside of the face it outlines.
                out.push(([pos[a as usize], pos[b as usize]], -inward));
            }
        }
    }
    out
}

/// The view of `bodies` as `view` shows it, for a viewport at `scale` (paper mm per model mm; it sizes the
/// dimension text and the hatch spacing).
pub fn project(bodies: &[&Body], view: &ModelView, scale: f64) -> ViewGeometry {
    let mut g = ViewGeometry::default();
    let Some((lo, hi)) = bodies.iter().map(|b| b.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) else { return g };
    let (u, v, w) = view.dir.basis();
    let flat = |p: DVec3| DVec2::new(p.dot(u), p.dot(v));
    let size = (hi - lo).length().max(1e-6);
    let eps = size * 1e-6;
    // The section plane: a point and the side kept (away from the viewer).
    let plane = view.section.zip(view.dir.axis()).map(|(o, a)| (a, o));
    let kept = |p: DVec3| plane.is_none_or(|(a, o)| (p[a] - o) * w[a] <= eps);
    let caps: Vec<[DVec3; 3]> = plane.map_or_else(Vec::new, |(a, o)| bodies.iter().flat_map(|b| b.section_cap(a, o)).collect());
    let caps2: Vec<[DVec2; 3]> = caps.iter().map(|t| t.map(flat)).collect();
    let in_tri = |t: &[DVec2; 3], p: DVec2| {
        let s = |a: DVec2, b: DVec2| (b - a).perp_dot(p - a);
        let (d0, d1, d2) = (s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0]));
        (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0)
    };
    let bvhs: Vec<Bvh> = bodies.iter().map(|b| Bvh::build(&b.mesh)).collect();
    // A sample moves a little into the material first, so a ray that would graze a face beside its edge (the
    // back edge of a box seen from the front) enters the solid and meets the faces in front of it.
    let nudge = size * 1e-5;
    let occluded = |p: DVec3| {
        let origin = p;
        let solid = bodies.iter().zip(&bvhs).any(|(b, bvh)| {
            if plane.is_none() {
                return bvh.ray(&b.mesh, origin, w).is_some_and(|(t, _)| t > 3.0 * nudge);
            }
            bvh.hits(&b.mesh, origin, w).into_iter().any(|(t, _)| t > 3.0 * nudge && kept(origin + w * t))
        });
        // Behind the cut face of a section.
        solid || plane.is_some_and(|(a, o)| (p[a] - o).abs() > 3.0 * nudge && caps2.iter().any(|t| in_tri(t, flat(p))))
    };
    let step = size * PIECE;
    for b in bodies {
        for ([mut a, mut c], inward) in view_edges(b, w) {
            if let Some((ax, o)) = plane {
                // Clip to the kept side of the plane.
                let (ka, kc) = (kept(a), kept(c));
                if !ka && !kc {
                    continue;
                }
                if ka != kc {
                    let t = (o - a[ax]) / (c[ax] - a[ax]);
                    let x = a + (c - a) * t;
                    if ka { c = x } else { a = x }
                }
            }
            let n = ((a.distance(c) / step).ceil() as usize).clamp(1, MAX_PIECES);
            let mut run: Option<(bool, DVec3)> = None;
            for k in 0..n {
                let (p0, p1) = (a + (c - a) * (k as f64 / n as f64), a + (c - a) * ((k + 1) as f64 / n as f64));
                let hidden = occluded((p0 + p1) / 2.0 + inward * nudge);
                match run {
                    Some((h, start)) if h != hidden => {
                        let list = if h { &mut g.hidden } else { &mut g.visible };
                        list.push([flat(start), flat(p0)]);
                        run = Some((hidden, p0));
                    }
                    None => run = Some((hidden, p0)),
                    _ => {}
                }
            }
            if let Some((h, start)) = run {
                let list = if h { &mut g.hidden } else { &mut g.visible };
                list.push([flat(start), flat(c)]);
            }
        }
    }
    if !view.hidden {
        g.hidden.clear();
    }
    // The cut: filled, hatched at 45 degrees, and outlined by the triangle edges used once.
    g.cut = caps2;
    let spacing = HATCH_MM / scale.max(1e-9);
    for t in &g.cut {
        g.hatch.extend(hatch_lines(t, std::f64::consts::FRAC_PI_4, spacing));
    }
    let key = |p: DVec2| ((p.x / eps).round() as i64, (p.y / eps).round() as i64);
    let mut count: HashMap<(Key, Key), (usize, [DVec2; 2])> = HashMap::new();
    for t in &g.cut {
        for k in 0..3 {
            let (p, q) = (t[k], t[(k + 1) % 3]);
            let (kp, kq) = (key(p), key(q));
            count.entry(if kp < kq { (kp, kq) } else { (kq, kp) }).or_insert((0, [p, q])).0 += 1;
        }
    }
    let mut outline: Vec<[DVec2; 2]> = count.into_values().filter(|(n, _)| *n == 1).map(|(_, s)| s).collect();
    outline.sort_by(|a, b| a[0].x.total_cmp(&b[0].x).then(a[0].y.total_cmp(&b[0].y)));
    g.visible.extend(outline);
    if view.dims {
        let pts = g.visible.iter().chain(&g.hidden).flatten();
        if let Some((lo, hi)) = pts.fold(None, |acc: Option<(DVec2, DVec2)>, p| Some(acc.map_or((*p, *p), |(a, b)| (a.min(*p), b.max(*p))))) {
            let (h, off) = (TEXT_MM / scale.max(1e-9), 3.0 * TEXT_MM / scale.max(1e-9));
            if hi.x - lo.x > eps {
                g.dims.push(Shape::Dimension { a: lo, b: DVec2::new(hi.x, lo.y), offset: -off, text_height: h });
            }
            if hi.y - lo.y > eps {
                g.dims.push(Shape::Dimension { a: DVec2::new(hi.x, lo.y), b: hi, offset: -off, text_height: h });
            }
        }
    }
    g
}

#[cfg(test)]
#[path = "drawing_tests.rs"]
mod tests;
