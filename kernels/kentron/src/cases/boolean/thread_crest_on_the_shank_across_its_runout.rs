//! An M8 shank and its thread of pitch 1.25, right-handed, of the metric basic profile, united.
//! The shank is turned from the outline (0, 0), (4, 0), (4, 7.5), (r₁, 10.625), (r₁, 18.125),
//! (0, 18.125), r₁ = 4 − 5√3·1.25/16 the minor radius: plain at the major radius 4, then its core
//! running out in a cone to r₁. The ridge's trapezoid, w(ρ) = 1.25/8 + (4 − ρ)·2/√3 along the axis
//! at the radius ρ, centred on z = 1.25(k + φ/2π), its crest on the radius 4, runs from z = 6.25
//! to 15.625, cut square at both; below z = 7.5 its crest lies on the shank's wall.
//!
//! The ridge is kentron's screw extrusion (`sweep::screw_extrude`) of the trapezoid from a turn
//! below its start to a turn past its end, its root reaching 0.1 pitch into the core (where it
//! adds nothing), kept between its ends by a cylinder, and united with the shank.
use crate::bench::{frame, p};
use crate::shared::parts::{ridge, turned};
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};

const PITCH: f64 = 1.25;
const MAJOR: f64 = 4.0;
const FROM: f64 = 6.25;
const TO: f64 = 15.625;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let minor = MAJOR - 5.0 / 16.0 * 3f64.sqrt() * PITCH;
    let shank = turned(m, &[(0.0, 0.0), (MAJOR, 0.0), (MAJOR, 7.5), (minor, 10.625), (minor, 18.125), (0.0, 18.125)])?;
    let width = |r: f64| PITCH / 8.0 + (MAJOR - r) * 2.0 / 3f64.sqrt();
    let screwed = ridge(m, minor - 0.1 * PITCH, MAJOR, width, FROM - PITCH, PITCH, TO - FROM + 2.0 * PITCH)?;
    let between = Cylinder::new(MAJOR + 1.0, TO - FROM).with_frame(frame(p(0.0, 0.0, FROM), Direction::Z)).build(m)?;
    let thread = boolean::intersection(m, screwed, between)?;
    boolean::union(m, shank, thread)
}
