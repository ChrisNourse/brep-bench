//! A block, the box from the origin to (20, 10, 10). Blend the edge where its top, z = 10, meets
//! its end, x = 20, curvature-continuously: by a blend that meets the top and the end each 3 from
//! the edge, tangent to each and with no curvature where it meets them, so that it joins both faces
//! with continuous curvature (G2), not only tangent as a circular round does.
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(s: &mut Scene) -> Built {
    let solid = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    // The corner outside the quartic, in (x, z), carried along the edge
    // a little past both ends, and cut away.
    // (Across the path, its x runs the other way: the path along +y,
    // its up along +z.)
    let p = |x: f64, z: f64| Point2::new(-x, z);
    let mut corner = hand::Sided::default();
    corner.bezier(&[p(17.0, 10.0), p(18.5, 10.0), p(20.0, 10.0), p(20.0, 8.5), p(20.0, 7.0)]);
    corner.line(p(20.0, 7.0), p(21.0, 7.0));
    corner.line(p(21.0, 7.0), p(21.0, 11.0));
    corner.line(p(21.0, 11.0), p(17.0, 11.0));
    corner.line(p(17.0, 11.0), p(17.0, 10.0));
    let points = corner.points;
    let tool = carried(
        &corner.sides,
        &|_| points.clone(),
        Point3::new(0.0, -1.0, 0.0),
        Point3::new(0.0, 11.0, 0.0),
        Point3::Z,
        30.0,
    )?;
    apply(Op::Cut, &solid, &tool)
}
