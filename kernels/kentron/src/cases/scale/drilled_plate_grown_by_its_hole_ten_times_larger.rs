//! The drilled plate of `offset/drilled-plate-grown-by-its-hole`, ten times larger: the plate from
//! (−100, −100, 0) to (100, 100, 40) with a hole of radius 30 drilled through it along the z axis,
//! grown by 30, exactly the hole's radius: the hole closes onto the axis, and over each of its ends
//! the grown face dips in a horn torus about the rim, down to a cusp on the axis.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::{self, Join};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let plate = Cuboid::from_corners(p(-100.0, -100.0, 0.0), p(100.0, 100.0, 40.0)).build(m)?;
    // the drill running 10 past both faces
    let drill = Cylinder::new(30.0, 60.0).with_frame(frame(p(0.0, 0.0, -10.0), Direction::Z)).build(m)?;
    let drilled = boolean::difference(m, plate, drill)?;
    offset::shape(m, drilled, 30.0, Join::Arc)
}
