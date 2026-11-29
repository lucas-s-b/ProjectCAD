use super::*;

const TOL: f64 = 0.01;

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs().max(1.0), "{a} vs {b}");
}

#[test]
fn cone_volume_and_bounds() {
    let c = Cone { bottom: 20.0, top: 10.0, height: 30.0 };
    let b = c.body(&Plane3::XY, TOL).unwrap();
    // Frustum: pi h (R^2 + R r + r^2) / 3.
    close(b.volume(), PI * 30.0 * (100.0 + 50.0 + 25.0) / 3.0, 2e-3);
    let sharp = Cone { bottom: 20.0, top: 0.0, height: 30.0 }.body(&Plane3::XY, TOL).unwrap();
    close(sharp.volume(), PI * 100.0 * 30.0 / 3.0, 2e-3);
    assert!(Cone { bottom: 0.0, top: 0.0, height: 1.0 }.body(&Plane3::XY, TOL).is_err());
}

#[test]
fn torus_volume() {
    let t = Torus { ring: 40.0, tube: 10.0 };
    // 2 pi^2 R r^2.
    close(t.body(&Plane3::XY, TOL).unwrap().volume(), 2.0 * PI * PI * 20.0 * 25.0, 1e-2);
    assert!(Torus { ring: 10.0, tube: 10.0 }.body(&Plane3::XY, TOL).is_err());
}

#[test]
fn wedge_and_ramp_volumes() {
    let w = Wedge { length: 40.0, width: 20.0, height: 10.0, top: 10.0 };
    // Trapezoid (40 + 10) / 2 * 10, times 20.
    close(w.body(&Plane3::XY, TOL).unwrap().volume(), 5000.0, 1e-9);
    let ramp = Wedge { top: 0.0, ..w };
    close(ramp.body(&Plane3::XY, TOL).unwrap().volume(), 4000.0, 1e-9);
    assert!(Wedge { top: 50.0, ..w }.body(&Plane3::XY, TOL).is_err());
}

#[test]
fn prism_volume() {
    let p = Prism { sides: 6, diameter: 20.0, height: 10.0 };
    // Hexagon with circumradius 10: 3 sqrt 3 / 2 * 100.
    close(p.body(&Plane3::XY, TOL).unwrap().volume(), 1.5 * 3f64.sqrt() * 100.0 * 10.0, 1e-9);
    assert!(Prism { sides: 2, ..p }.body(&Plane3::XY, TOL).is_err());
}

#[test]
fn hole_runs_against_the_normal() {
    let h = Hole { diameter: 6.0, depth: 10.0, head: HoleHead::Plain, point: false };
    let b = h.body(&Plane3::XY, TOL).unwrap();
    close(b.volume(), PI * 9.0 * (10.0 + LEAD), 1e-2);
    let (lo, hi) = b.bbox();
    assert!(hi.z <= LEAD + 1e-9 && lo.z <= -10.0 + 1e-9, "{lo} {hi}");
}

#[test]
fn hole_heads_and_point() {
    let cb = Hole { diameter: 6.0, depth: 10.0, head: HoleHead::Counterbore(11.0, 6.0), point: true };
    let o = cb.outline().unwrap();
    assert_eq!(o[1], DVec2::new(5.5, -LEAD));
    assert_eq!(o[3], DVec2::new(3.0, 6.0));
    close(o.last().unwrap().y, 10.0 + 3.0 / DRILL_HALF_ANGLE.tan(), 1e-12);
    let cs = Hole { diameter: 6.0, depth: 10.0, head: HoleHead::Countersink(12.0, PI / 2.0), point: false };
    let o = cs.outline().unwrap();
    // A 90 degree sink from radius 6 to radius 3 is 3 deep.
    close(o[2].y, 3.0, 1e-12);
    assert!(Hole { head: HoleHead::Counterbore(5.0, 2.0), ..cb.clone() }.outline().is_err());
    assert!(cs.body(&Plane3::XY, TOL).is_ok());
}
