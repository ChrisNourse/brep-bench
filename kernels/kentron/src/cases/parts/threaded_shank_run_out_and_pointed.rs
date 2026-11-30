//! An M6 screw's shank on the z axis from z = 0 to its point at z = 16, turned from the outline
//! (0, 0), (3, 0), (3, 0.5), (r₁, 3), (r₁, 15.8), (r₁ − 0.2, 16), (0, 16), r₁ = 3 − 5√3/16 the minor
//! radius: plain to z = 0.5, its core running out in a cone to r₁ by z = 3, and a 45° point. Its
//! external thread of pitch 1, right-handed, of the metric basic profile, w(ρ) = 1/8 + (3 − ρ)·2/√3
//! along the axis at the radius ρ, centred on z = k + 1/2 + φ/2π, runs from z = 0.5 to the point,
//! where the point's cone cuts it off; the shank and the ridge united.
//!
//! The ridge is kentron's screw extrusion (`sweep::screw_extrude`) of the trapezoid from a turn
//! below the runout to a turn past the end, its root reaching 0.1 into the core (where it adds
//! nothing). It is kept from z = 0.5 up within the point's cone by the frustum of that cone, from
//! z = 0.5 to the end face, and united with the shank.
use crate::bench::{frame, p};
use crate::shared::parts::{ridge, turned};
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::Cone;
use kentron::topology::{Model, Shape};

const PITCH: f64 = 1.0;
const LENGTH: f64 = 16.0;
const MAJOR: f64 = 3.0;
const TOP: f64 = 0.5;
const RUNOUT: f64 = 2.5;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let minor = MAJOR - 5.0 / 16.0 * 3f64.sqrt() * PITCH;
    let tip = minor - 0.2;
    let shank = turned(m, &[(0.0, 0.0), (MAJOR, 0.0), (MAJOR, TOP), (minor, TOP + RUNOUT),
        (minor, LENGTH - (minor - tip)), (tip, LENGTH), (0.0, LENGTH)])?;
    let width = |r: f64| PITCH / 8.0 + (MAJOR - r) * 2.0 / 3f64.sqrt();
    let screwed = ridge(m, minor - 0.1 * PITCH, MAJOR, width, TOP - PITCH, PITCH, LENGTH - TOP + 2.0 * PITCH)?;
    // the 45° cone through (r₁ − 0.2, 16), from z = 0.5 to the end face
    let point = Cone::new(tip + (LENGTH - TOP), tip, LENGTH - TOP).with_frame(frame(p(0.0, 0.0, TOP), Direction::Z)).build(m)?;
    let thread = boolean::intersection(m, screwed, point)?;
    boolean::union(m, shank, thread)
}
