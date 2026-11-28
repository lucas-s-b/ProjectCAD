use super::*;
use cad_geometry::profile::Profile;
use cad_modeler::{Plane3, extrude};

/// A 40 x 20 x 10 box from the origin (x 0..40, y 0..20, z 0..10).
fn block() -> Body {
    let r = Shape::rect(DVec2::ZERO, DVec2::new(40.0, 20.0));
    let profile = Profile::from_shapes(&[&r]).unwrap();
    Body::from_brep(&extrude(&profile, &Plane3::XY, 10.0).unwrap(), 0.01).unwrap()
}

fn total(lines: &[[DVec2; 2]]) -> f64 {
    lines.iter().map(|[a, b]| a.distance(*b)).sum()
}

fn view(dir: ViewDir) -> ModelView {
    ModelView { dir, section: None, hidden: true, dims: false }
}

#[test]
fn front_view_of_a_box_is_its_outline_with_the_back_edges_hidden() {
    let b = block();
    let g = project(&[&b], &view(ViewDir::Front), 1.0);
    // Front face outline: 2 x 40 + 2 x 10; the back face projects onto it, hidden.
    assert!((total(&g.visible) - 100.0).abs() < 1e-6, "{}", total(&g.visible));
    assert!((total(&g.hidden) - 100.0).abs() < 1e-6, "{}", total(&g.hidden));
    // Front looks along +Y: x stays right, z is up.
    let xs: Vec<f64> = g.visible.iter().flatten().map(|p| p.x).collect();
    assert!(xs.iter().all(|x| (-1e-9..=40.0 + 1e-9).contains(x)));
    let without = project(&[&b], &ModelView { hidden: false, ..view(ViewDir::Front) }, 1.0);
    assert!(without.hidden.is_empty());
}

#[test]
fn top_view_size_and_dimensions() {
    let b = block();
    let g = project(&[&b], &ModelView { dims: true, ..view(ViewDir::Top) }, 0.5);
    assert!((total(&g.visible) - 120.0).abs() < 1e-6, "{}", total(&g.visible));
    let lengths: Vec<f64> = g.dims.iter().map(|d| match d {
        Shape::Dimension { a, b, text_height, .. } => {
            assert!((text_height - 7.0).abs() < 1e-12, "3.5 mm on paper at 1:2");
            a.distance(*b)
        }
        _ => panic!("{d:?}"),
    }).collect();
    assert_eq!(lengths.len(), 2);
    assert!((lengths[0] - 40.0).abs() < 1e-9 && (lengths[1] - 20.0).abs() < 1e-9, "{lengths:?}");
}

#[test]
fn section_shows_a_hatched_cut_and_hides_what_lies_behind_it() {
    let b = block();
    // Front section at y = 10: the cut is the 40 x 10 rectangle at the plane.
    let g = project(&[&b], &ModelView { section: Some(10.0), ..view(ViewDir::Front) }, 1.0);
    let area: f64 = g.cut.iter().map(|[a, b, c]| 0.5 * (*b - *a).perp_dot(*c - *a).abs()).sum();
    assert!((area - 400.0).abs() < 1e-6, "{area}");
    assert!(!g.hatch.is_empty());
    // The cut outline is visible; the back face's edges behind the cut are hidden.
    assert!((total(&g.visible) - 100.0).abs() < 1e-6, "{}", total(&g.visible));
    assert!((total(&g.hidden) - 100.0).abs() < 1e-6, "{}", total(&g.hidden));
}

#[test]
fn iso_basis_is_right_handed_and_shows_three_faces() {
    let (u, v, w) = ViewDir::Iso.basis();
    assert!((u.cross(v) - w).length() < 1e-12);
    let g = project(&[&block()], &view(ViewDir::Iso), 1.0);
    // Nine edges are visible from the front-right-top, three are hidden.
    assert!(g.visible.len() >= 9 && !g.hidden.is_empty(), "{} {}", g.visible.len(), g.hidden.len());
}

#[test]
fn a_cylinder_seen_from_the_side_has_visible_outlines() {
    let c = Shape::Circle { center: DVec2::ZERO, radius: 10.0 };
    let profile = Profile::from_shapes(&[&c]).unwrap();
    let b = Body::from_brep(&extrude(&profile, &Plane3::XY, 20.0).unwrap(), 0.01).unwrap();
    for dir in [ViewDir::Front, ViewDir::Right] {
        let g = project(&[&b], &view(dir), 1.0);
        // Two outlines 20 long at about +-10, the top and bottom circles as 20 long lines.
        let vertical: f64 = g.visible.iter().filter(|[p, q]| (p.x - q.x).abs() < 1e-6).map(|[p, q]| p.distance(*q)).sum();
        assert!(vertical >= 40.0 - 1e-6, "{dir:?}: visible vertical {vertical}");
        assert!(g.hidden.iter().all(|[p, q]| (p.x - q.x).abs() > 1e-6 || p.x.abs() < 9.0), "{dir:?}: an outline is hidden");
    }
}

#[test]
fn section_hatch_stays_inside_the_cut() {
    let r = Shape::rect(DVec2::ZERO, DVec2::new(60.0, 40.0));
    let c = Shape::Circle { center: DVec2::new(30.0, 20.0), radius: 10.0 };
    let profile = Profile::from_shapes(&[&r, &c]).unwrap();
    let b = Body::from_brep(&extrude(&profile, &Plane3::XY, 20.0).unwrap(), 0.01).unwrap();
    let g = project(&[&b], &ModelView { section: Some(20.0), ..view(ViewDir::Front) }, 1.0);
    let (lo, hi) = g.cut.iter().flatten().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
    assert!(lo.distance(DVec2::ZERO) < 1e-6 && hi.distance(DVec2::new(60.0, 20.0)) < 1e-6, "{lo} {hi}");
    for [p, q] in g.hatch.iter().chain(&g.visible).chain(&g.hidden) {
        for x in [p, q] {
            assert!(x.cmpge(lo - DVec2::splat(1e-6)).all() && x.cmple(hi + DVec2::splat(1e-6)).all(), "line {p} {q} leaves the part");
        }
    }
}
