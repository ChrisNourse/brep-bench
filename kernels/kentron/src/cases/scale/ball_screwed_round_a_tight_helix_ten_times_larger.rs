//! The solid of `swept/ball-screwed-round-a-tight-helix`, ten times larger: a ball of radius 20
//! whose centre runs from (15, 0, 0) along the helix of radius 15 about the z axis, right-handed,
//! rising 30 a turn, for two whole turns. The helix's radius of curvature, about 16.5, is under the
//! ball's, so the tube about it folds through itself.
//!
//! The ball carried along the screw about the z axis keeps its centre on the helix; its sweep is
//! kentron's sweep of a solid (`sweep::solid`, one screw).
use crate::bench::{frame, p};
use kentron::math::{Axis, Direction};
use kentron::primitives::Sphere;
use kentron::sweep::{self, RigidMotion};
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let ball = Sphere::new(20.0).with_frame(frame(p(15.0, 0.0, 0.0), Direction::Z)).build(m)?;
    sweep::solid(m, ball, &RigidMotion::Screw { axis: Axis::Z, lead: 30.0, from: 0.0, to: 2.0 * TAU })
}
