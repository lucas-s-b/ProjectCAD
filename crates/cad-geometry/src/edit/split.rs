use super::param::{domain, not_curve, param_of, point_at, sub};
use crate::shape::{GeomError, Shape};
use glam::DVec2;

const AT_END: GeomError = GeomError::Degenerate("split point is at an end");

/// Cuts a curve in two at the point of it nearest to `p`. Closed curves (circle, closed polyline, rect) are opened there and stay one shape.
pub fn split(shape: &Shape, p: DVec2) -> Result<Vec<Shape>, GeomError> {
    let Some((end, closed)) = domain(shape) else {
        return Err(not_curve(shape));
    };
    let u = param_of(shape, p);
    if closed {
        return sub(shape, u, u + end).map(|s| vec![s]).ok_or(AT_END);
    }
    let near_end = |at: f64| point_at(shape, u).distance(point_at(shape, at)) <= 1e-9;
    if near_end(0.0) || near_end(end) {
        return Err(AT_END);
    }
    match (sub(shape, 0.0, u), sub(shape, u, end)) {
        (Some(a), Some(b)) => Ok(vec![a, b]),
        _ => Err(AT_END),
    }
}

/// Removes the piece of a curve between the points nearest to `p` and `q` (CADCraft BREAK). An open curve keeps its
/// two ends (one when a point is at an end); a closed curve keeps the piece from `q` round to `p`, counter-clockwise
/// for circles, so the piece removed runs from `p` to `q` in the curve's direction.
pub fn break_between(shape: &Shape, p: DVec2, q: DVec2) -> Result<Vec<Shape>, GeomError> {
    let Some((end, closed)) = domain(shape) else {
        return Err(not_curve(shape));
    };
    let (mut u, mut v) = (param_of(shape, p), param_of(shape, q));
    let gap = GeomError::Degenerate("break points are the same");
    if closed {
        if v < u {
            v += end;
        }
        if point_at(shape, u).distance(point_at(shape, v)) <= 1e-9 {
            return Err(gap);
        }
        return sub(shape, v, u + end).map(|s| vec![s]).ok_or(gap);
    }
    if v < u {
        std::mem::swap(&mut u, &mut v);
    }
    let length = |a: f64, b: f64| point_at(shape, a).distance(point_at(shape, b));
    if length(u, v) <= 1e-9 {
        return Err(gap);
    }
    let pieces: Vec<Shape> = [(0.0, u), (v, end)].into_iter().filter(|&(a, b)| length(a, b) > 1e-9).filter_map(|(a, b)| sub(shape, a, b)).collect();
    if pieces.is_empty() { Err(GeomError::Degenerate("the break removes the whole curve")) } else { Ok(pieces) }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
