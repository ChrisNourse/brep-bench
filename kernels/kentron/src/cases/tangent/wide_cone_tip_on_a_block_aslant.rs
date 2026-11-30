//! A block from (−10, −10, −4) to (10, 10, 0), united with a solid cone standing on its apex at
//! the origin, the middle of the block's top: its base the disk of radius 3, 3 along its axis,
//! which runs from the origin along (1, 0.3, 3). They touch there and nowhere else.
use crate::bench::{d, frame, p};
use kentron::boolean;
use kentron::primitives::{Cone, Cuboid};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let block = Cuboid::from_corners(p(-10.0, -10.0, -4.0), p(10.0, 10.0, 0.0)).build(m)?;
    // radius 0 at its frame's origin, the apex, and 3 at its top, 3 along the axis
    let cone = Cone::new(0.0, 3.0, 3.0).with_frame(frame(p(0.0, 0.0, 0.0), d(1.0, 0.3, 3.0))).build(m)?;
    boolean::union(m, block, cone)
}
