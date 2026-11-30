//! The elliptic cylinder x²/100 + y²/4 ≤ 1, the ellipse at z = 0 extruded up to z = 10, grown by 1:
//! every point within 1 of it. The side moves out to the curve at distance 1 outside the ellipse,
//! smooth though the ellipse's tightest radius of curvature, 0.4, is less than 1, and each rim
//! becomes a quarter of a tube of radius 1 about the rim's ellipse.
use crate::bench::v;
use crate::shared::geometry::flat;
use kentron::geometry::curve::{Curve, Ellipse};
use kentron::math::Frame;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};
use kentron::{make, sweep};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let rim = make::edge_from_curve(m, Curve::Ellipse(Ellipse::new(Frame::WORLD, 10.0, 2.0)))?;
    let end = flat(m, &[rim])?;
    let cylinder = sweep::extrude(m, end, v(0.0, 0.0, 10.0))?.shape;
    offset::shape(m, cylinder, 1.0, Join::Arc)
}
