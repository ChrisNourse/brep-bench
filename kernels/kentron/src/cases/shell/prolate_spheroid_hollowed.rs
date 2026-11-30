//! The solid prolate spheroid (x² + y²)/9 + z²/36 ≤ 1, the half of the ellipse x²/9 + z²/36 = 1 of
//! the xz plane with x ≥ 0, closed by the axis, turned a whole turn about z, hollowed to a closed
//! wall 1 thick with no opening: its surface the outside, and inside a cavity bounded by that
//! surface moved 1 inward along its normals, which is no ellipsoid.
use crate::Refusal;
use crate::bench::p;
use crate::shared::geometry::{arc, flat, segment, turned};
use crate::shared::shell;
use kentron::geometry::curve::{Curve, Ellipse};
use kentron::math::{Direction, Frame};
use kentron::topology::{Model, Shape};
use std::f64::consts::PI;

const EQUATOR: f64 = 3.0;
const POLE: f64 = 6.0;

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    // (POLE cos t, EQUATOR sin t) along the frame's x and y: +z, and +x when its normal is +y
    let frame = Frame::new(p(0.0, 0.0, 0.0), Direction::Y, Direction::Z);
    let ellipse = Curve::Ellipse(Ellipse::new(frame, POLE, EQUATOR));
    let half = arc(m, ellipse, 0.0, PI)?;
    let axis = segment(m, p(0.0, 0.0, -POLE), p(0.0, 0.0, POLE))?;
    let section = flat(m, &[half, axis])?;
    let spheroid = turned(m, section)?;
    shell::hollowed(m, spheroid, 1.0)
}
