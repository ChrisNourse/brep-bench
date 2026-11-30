//! The solid of `swept/ball-screwed-round-a-tight-helix` turned rigidly about the origin so that its
//! axis is w = (1, 2, 2)/3: a ball of radius 2 whose centre runs from 1.5u along the helix of radius
//! 1.5 about the line through the origin along w, right-handed about w (from u toward v), rising 3
//! along w a turn, for two whole turns, u = (2, −2, 1)/3 and v = (2, 1, −2)/3. The helix's radius
//! of curvature, about 1.65, is under the ball's, so the tube about it folds through itself.
//!
//! The ball carried along the screw about that line keeps its centre on the helix; its sweep is
//! kentron's sweep of a solid (`sweep::solid`, one screw).
use crate::bench::frame;
use crate::shared::swept::{tilted, tilted_direction};
use kentron::math::Axis;
use kentron::primitives::Sphere;
use kentron::sweep::{self, RigidMotion};
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let w = tilted_direction(0.0, 0.0, 1.0);
    let ball = Sphere::new(2.0).with_frame(frame(tilted(1.5, 0.0, 0.0), w)).build(m)?;
    let axis = Axis::new(tilted(0.0, 0.0, 0.0), w);
    sweep::solid(m, ball, &RigidMotion::Screw { axis, lead: 3.0, from: 0.0, to: 2.0 * TAU })
}
