//! A square of side 2 swept along 350° of the arc of radius 10 about the z axis in the xy plane,
//! anticlockwise from (10, 0, 0), the section square to the path and the ends flat: the square
//! from (9, 0, −1) to (11, 0, 1) in the xz plane, piped along the arc. The ends face each other
//! across a gap of 10°.
use crate::bench::p;
use crate::shared::offset::polygon_face;
use kentron::geometry::curve::{Circle, Curve};
use kentron::make;
use kentron::math::{Direction, Frame};
use kentron::sweep;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    // The arc: the circle about the z axis, angle 0 on +x, from 0 to 350°.
    let circle = Circle::new(Frame::new(p(0.0, 0.0, 0.0), Direction::Z, Direction::X), 10.0);
    let arc = make::edge_from_curve_range(m, Curve::Circle(circle), 0.0, 350f64.to_radians())?;
    // The section where the arc starts, square to it in the xz plane.
    let section = polygon_face(m, &[p(9.0, 0.0, -1.0), p(11.0, 0.0, -1.0), p(11.0, 0.0, 1.0), p(9.0, 0.0, 1.0)])?;
    Ok(sweep::pipe(m, section, arc)?.shape)
}
