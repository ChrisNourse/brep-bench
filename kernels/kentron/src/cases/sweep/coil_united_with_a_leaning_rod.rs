//! A coil, the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0 carried along the screw
//! about the z axis, right-handed, rising 2.5 a turn, through two whole turns; united with a rod,
//! the solid cylinder of radius 2 whose axis starts at (2.5, −6.5, 0.5) and runs 15 along
//! (−1, 2.5, 1), leaning across the coil and through its turns.
//!
//! The coil is kentron's screw extrusion of the disk (`sweep::screw_extrude`), which keeps it in
//! the half-plane through the axis it starts in.
use crate::bench::{d, frame, p};
use crate::shared::sweep::disc;
use kentron::boolean;
use kentron::math::{Axis, Direction};
use kentron::primitives::Cylinder;
use kentron::sweep;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let section = disc(m, p(7.0, 0.0, 0.75), Direction::Y, 0.5)?;
    let coil = sweep::screw_extrude(m, section, Axis::Z, 2.5, 5.0)?.shape;
    let rod = Cylinder::new(2.0, 15.0).with_frame(frame(p(2.5, -6.5, 0.5), d(-1.0, 2.5, 1.0))).build(m)?;
    boolean::union(m, coil, rod)
}
