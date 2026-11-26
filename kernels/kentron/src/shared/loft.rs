//! What the loft implementations share: polygons, the flat faces they bound, and the region
//! between a guide seen side-on and its mirror image, slid across.
use crate::bench::p;
use crate::shared::geometry::solid_of;
use crate::Refusal;
use kentron::geometry::curve::{BezierCurve, Circle, Curve};
use kentron::loft::{self, LoftOptions};
use kentron::make;
use kentron::math::{Direction, Frame, Point, Vector};
use kentron::sweep;
use kentron::topology::{Model, NodeKind, Shape};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The closed polygon through `corners`, in order.
pub fn polygon(m: &mut Model, corners: &[Point]) -> kentron::Result<Shape> {
    let mut edges = Vec::with_capacity(corners.len());
    for (k, &a) in corners.iter().enumerate() {
        edges.push(make::edge_between(m, a, corners[(k + 1) % corners.len()])?);
    }
    make::wire(m, &edges)
}

/// The flat face bounded by the polygon through `corners`.
pub fn flat(m: &mut Model, corners: &[Point]) -> kentron::Result<Shape> {
    let wire = polygon(m, corners)?;
    make::planar_face(m, wire)
}

/// The Bézier curve on `poles`, as an edge.
pub fn bezier(m: &mut Model, poles: &[Point]) -> kentron::Result<Shape> {
    make::edge_from_curve(m, Curve::Bezier(BezierCurve::new(poles.to_vec())))
}

/// Everything within the guide `curve` (a Bézier curve in a plane through the z axis, rising)
/// of the z axis, across that plane: the region between the curve and its mirror image in the
/// z axis (`mirror` maps a point to it), closed by a segment at the foot and another at the
/// top (unless the curves meet there), extruded along `across` from −`across` to +`across`.
pub fn between(m: &mut Model, curve: &[Point], mirror: impl Fn(Point) -> Point, across: Vector) -> kentron::Result<Shape> {
    let image: Vec<Point> = curve.iter().rev().map(|&q| mirror(q)).collect();
    let (top, foot) = (*curve.last().expect("a curve"), curve[0]);
    let mut edges = vec![bezier(m, curve)?];
    if top.distance(mirror(top)) > 1e-9 {
        edges.push(make::edge_between(m, top, mirror(top))?);
    }
    edges.push(bezier(m, &image)?);
    edges.push(make::edge_between(m, mirror(foot), foot)?);
    let wire = make::wire(m, &edges)?;
    let face = make::planar_face(m, wire)?;
    let face = face.moved(&kentron::math::Transform::translation(-across));
    Ok(sweep::extrude(m, face, across * 2.0)?.shape)
}

/// The square-to-round transition of `loft/square-to-round`: the square −`half` ≤ x, y ≤ `half`
/// at z = 0 joined to the circle of `radius` about the z axis at z = `height`, each side of the
/// square by a flat triangle to the point of the circle nearest it, each corner by a piece of an
/// oblique cone (its apex the corner) to the quarter of the circle between the points beside it:
/// the convex hull of the square and the circle.
///
/// kentron's loft joins its sections edge to edge, so one loft of the square to the circle
/// cannot pair each side with a point and each corner with an arc: each cone is a ruled loft
/// from its corner (a vertex section) to its quarter circle, each triangle is flat, and the
/// hull is sewn from them, the floor and the disc.
pub fn square_to_round(m: &mut Model, half: f64, radius: f64, height: f64) -> Result<Shape, Refusal> {
    let rim = Circle::new(Frame::new(p(0.0, 0.0, height), Direction::Z, Direction::X), radius);
    // The piece of the cone from `apex` to the quarter of the circle starting at the angle
    // `start` and turning a quarter turn counter-clockwise: a ruled loft from the point to the
    // arc, each point of the arc joined to the apex by a straight line.
    let cone = |m: &mut Model, apex: Point, start: f64| -> Result<Shape, Refusal> {
        let arc = make::edge_from_curve_range(m, Curve::Circle(rim.clone()), start, start + FRAC_PI_2)?;
        let arc = make::wire(m, &[arc])?;
        let apex = make::vertex(m, apex);
        let options = LoftOptions { ruled: true, ..LoftOptions::default() };
        let shell = loft::loft(m, &[apex, arc], &options)?.shape;
        match &m.unique_subshapes(shell, NodeKind::Face)[..] {
            [face] => Ok(*face),
            faces => Err(format!("the loft of a corner to its quarter circle made {} faces", faces.len()).into()),
        }
    };
    let h = half;
    let corners = [p(h, -h, 0.0), p(h, h, 0.0), p(-h, h, 0.0), p(-h, -h, 0.0)]; // counter-clockwise
    let floor: Vec<Point> = corners.iter().rev().copied().collect();
    let mut faces = vec![flat(m, &floor)?];
    let top = make::edge_from_curve(m, Curve::Circle(rim.clone()))?;
    let top = make::wire(m, &[top])?;
    faces.push(make::planar_face(m, top)?);
    for (k, &corner) in corners.iter().enumerate() {
        // the corner at angle −45° + 90°k sees the quarter circle from −90° + 90°k
        let start = (-FRAC_PI_2 + k as f64 * FRAC_PI_2).rem_euclid(TAU);
        faces.push(cone(m, corner, start)?);
        // the triangle from the side before this corner to the circle's point nearest that side
        let near = p(radius * start.cos(), radius * start.sin(), height);
        faces.push(flat(m, &[corners[(k + 3) % 4], corner, near])?);
    }
    solid_of(m, &faces)
}
