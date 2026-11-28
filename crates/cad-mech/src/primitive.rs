//! Solid primitives and drilled holes, as in FreeCAD's Part and PartDesign workbenches: cone, torus, wedge, regular
//! prism and a hole tool (plain, counterbore or countersink, with an optional 118 degree drill point). Each sits on a
//! plane like the other parts; a hole runs against the plane normal, into the face the plane lies on.
use crate::{num, polygon};
use cad_geometry::DVec2;
use cad_geometry::profile::Profile;
use cad_modeler::{Body, ModelError, Plane3, extrude, lathe};
use std::f64::consts::{PI, TAU};

/// Facets per turn so that a circle of radius `r` is at most `tol` from its polygon; at least 16.
fn segments(r: f64, tol: f64) -> usize {
    ((PI / (1.0 - tol / r).clamp(-1.0, 1.0).acos()).ceil() as usize).clamp(16, 1024)
}

fn positive(values: &[f64], msg: &'static str) -> Result<(), ModelError> {
    if values.iter().all(|v| v.is_finite() && *v > 0.0) { Ok(()) } else { Err(ModelError::Invalid(msg)) }
}

/// A truncated cone (or a cone when one diameter is 0) along the plane normal, from the plane up to `height`.
#[derive(Debug, Clone, PartialEq)]
pub struct Cone {
    pub bottom: f64,
    pub top: f64,
    pub height: f64,
}

impl Cone {
    pub fn designation(&self) -> String {
        format!("Cone \u{d8}{}/\u{d8}{}x{}", num(self.bottom), num(self.top), num(self.height))
    }

    pub fn body(&self, plane: &Plane3, tol: f64) -> Result<Body, ModelError> {
        positive(&[self.height, self.bottom.max(self.top)], "cone height and the larger diameter must be positive")?;
        if !(self.bottom >= 0.0 && self.top >= 0.0) {
            return Err(ModelError::Invalid("cone diameters must be at least 0"));
        }
        let (r0, r1) = (self.bottom / 2.0, self.top / 2.0);
        let mut outline = vec![DVec2::ZERO];
        outline.extend([DVec2::new(r0, 0.0), DVec2::new(r1, self.height)].into_iter().filter(|p| p.x > 1e-9));
        outline.push(DVec2::new(0.0, self.height));
        lathe(&outline, plane, segments(r0.max(r1), tol))
    }
}

/// A ring torus about the plane normal, centred on the plane: `ring` is the diameter of the tube's centre circle,
/// `tube` the tube's diameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Torus {
    pub ring: f64,
    pub tube: f64,
}

impl Torus {
    pub fn designation(&self) -> String {
        format!("Torus \u{d8}{}x\u{d8}{}", num(self.ring), num(self.tube))
    }

    /// A closed mesh: `segments` around the ring, as many as the tube's own tolerance needs around the tube.
    pub fn body(&self, plane: &Plane3, tol: f64) -> Result<Body, ModelError> {
        positive(&[self.ring, self.tube], "torus diameters must be positive")?;
        if self.tube >= self.ring {
            return Err(ModelError::Invalid("torus tube diameter must be smaller than the ring diameter"));
        }
        let (big, small) = (self.ring / 2.0, self.tube / 2.0);
        let (n, m) = (segments(big + small, tol), segments(small, tol));
        let axis = plane.normal();
        let mut positions = Vec::with_capacity(n * m);
        for i in 0..n {
            let a = TAU * i as f64 / n as f64;
            let out = plane.x * a.cos() + plane.y * a.sin();
            for j in 0..m {
                let b = TAU * j as f64 / m as f64;
                positions.push(plane.origin + out * (big + small * b.cos()) + axis * (small * b.sin()));
            }
        }
        let id = |i: usize, j: usize| ((i % n) * m + j % m) as u32;
        let mut tris = Vec::with_capacity(2 * n * m);
        for i in 0..n {
            for j in 0..m {
                // Counter-clockwise seen from outside: around the ring, then around the tube.
                let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1));
                tris.push([a, b, c]);
                tris.push([a, c, d]);
            }
        }
        Body::from_mesh(positions, &tris)
    }
}

/// A wedge: a box `length` (along plane x) by `width` (along plane y) whose top face, at `height`, is `top` long and
/// flush with the box's -x end; `top` 0 makes a ramp. Centred on the plane origin in x and y.
#[derive(Debug, Clone, PartialEq)]
pub struct Wedge {
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub top: f64,
}

impl Wedge {
    pub fn designation(&self) -> String {
        format!("Wedge {}x{}x{}", num(self.length), num(self.width), num(self.height))
    }

    pub fn body(&self, plane: &Plane3, tol: f64) -> Result<Body, ModelError> {
        positive(&[self.length, self.width, self.height], "wedge length, width and height must be positive")?;
        if !(self.top >= 0.0 && self.top <= self.length) {
            return Err(ModelError::Invalid("wedge top length must be between 0 and the length"));
        }
        let (l, h) = (self.length / 2.0, self.height);
        let mut side = vec![DVec2::new(-l, 0.0), DVec2::new(l, 0.0)];
        if self.top > 1e-9 {
            side.push(DVec2::new(-l + self.top, h));
        }
        side.push(DVec2::new(-l, h));
        // The side profile lies in the plane spanned by x and the normal; extruding along that plane's normal (-y)
        // from y = +width/2 covers the width.
        let n = plane.normal();
        let section = Plane3 { origin: plane.origin + plane.y * (self.width / 2.0), x: plane.x, y: n };
        let brep = extrude(&Profile { outer: polygon(&side), holes: Vec::new() }, &section, self.width)?;
        Body::from_brep(&brep, tol)
    }
}

/// A regular prism along the plane normal: `sides` corners on a circle of diameter `diameter`, the first on plane x.
#[derive(Debug, Clone, PartialEq)]
pub struct Prism {
    pub sides: u32,
    pub diameter: f64,
    pub height: f64,
}

impl Prism {
    pub fn designation(&self) -> String {
        format!("Prism {}x\u{d8}{}x{}", self.sides, num(self.diameter), num(self.height))
    }

    pub fn body(&self, plane: &Plane3, tol: f64) -> Result<Body, ModelError> {
        positive(&[self.diameter, self.height], "prism diameter and height must be positive")?;
        if !(3..=256).contains(&self.sides) {
            return Err(ModelError::Invalid("prism needs 3 to 256 sides"));
        }
        let r = self.diameter / 2.0;
        let corners: Vec<DVec2> = (0..self.sides).map(|k| DVec2::from_angle(TAU * k as f64 / self.sides as f64) * r).collect();
        Body::from_brep(&extrude(&Profile { outer: polygon(&corners), holes: Vec::new() }, plane, self.height)?, tol)
    }
}

/// The head of a hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HoleHead {
    Plain,
    /// A cylindrical recess: diameter, depth.
    Counterbore(f64, f64),
    /// A conical recess: diameter at the face, included angle (radians).
    Countersink(f64, f64),
}

/// A drilled hole tool: cut it from a body. It starts on the plane and runs `depth` against the plane normal
/// (the full-diameter depth); `point` adds the 118 degree drill point below it.
#[derive(Debug, Clone, PartialEq)]
pub struct Hole {
    pub diameter: f64,
    pub depth: f64,
    pub head: HoleHead,
    pub point: bool,
}

/// How far above the face the tool starts, so the cut does not share the face's plane.
const LEAD: f64 = 0.01;
/// Half the 118 degree drill point angle.
const DRILL_HALF_ANGLE: f64 = 59.0 * PI / 180.0;

impl Hole {
    pub fn designation(&self) -> String {
        let head = match self.head {
            HoleHead::Plain => String::new(),
            HoleHead::Counterbore(d, t) => format!(" counterbore \u{d8}{}x{}", num(d), num(t)),
            HoleHead::Countersink(d, a) => format!(" countersink \u{d8}{}x{}\u{b0}", num(d), num(a.to_degrees())),
        };
        format!("Hole \u{d8}{}x{}{head}", num(self.diameter), num(self.depth))
    }

    /// The half section as (radius, depth below the face), from the axis above the face to the axis at the bottom.
    pub fn outline(&self) -> Result<Vec<DVec2>, ModelError> {
        positive(&[self.diameter, self.depth], "hole diameter and depth must be positive")?;
        let r = self.diameter / 2.0;
        let mut p = vec![DVec2::new(0.0, -LEAD)];
        match self.head {
            HoleHead::Plain => p.push(DVec2::new(r, -LEAD)),
            HoleHead::Counterbore(d, t) => {
                if !(d > self.diameter && t > 0.0 && t < self.depth && d.is_finite()) {
                    return Err(ModelError::Invalid("counterbore must be wider than the hole and shallower than it"));
                }
                p.extend([DVec2::new(d / 2.0, -LEAD), DVec2::new(d / 2.0, t), DVec2::new(r, t)]);
            }
            HoleHead::Countersink(d, a) => {
                if !(d > self.diameter && d.is_finite() && a > 0.0 && a < PI) {
                    return Err(ModelError::Invalid("countersink must be wider than the hole, its angle between 0 and 180 degrees"));
                }
                let slope = (a / 2.0).tan();
                let sink = (d / 2.0 - r) / slope;
                if sink >= self.depth {
                    return Err(ModelError::Invalid("countersink is deeper than the hole"));
                }
                p.extend([DVec2::new(d / 2.0 + LEAD * slope, -LEAD), DVec2::new(r, sink)]);
            }
        }
        p.push(DVec2::new(r, self.depth));
        let tip = if self.point { r / DRILL_HALF_ANGLE.tan() } else { 0.0 };
        p.push(DVec2::new(0.0, self.depth + tip));
        Ok(p)
    }

    pub fn body(&self, plane: &Plane3, tol: f64) -> Result<Body, ModelError> {
        let outline = self.outline()?;
        // The same plane with its normal turned over: heights in the outline run into the face.
        let into = Plane3 { origin: plane.origin, x: plane.x, y: -plane.y };
        let widest = outline.iter().fold(0.0f64, |m, q| m.max(q.x));
        lathe(&outline, &into, segments(widest, tol))
    }
}

#[cfg(test)]
#[path = "primitive_tests.rs"]
mod tests;
