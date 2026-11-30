//! An M6 hex nut on the z axis: the regular hexagon 10 across its flats, its corners on the x axis
//! and every 60°, extruded from z = 0 to 5.2 and bored through at radius 3; an internal thread of
//! pitch 1, right-handed, of the metric basic profile, joined to the bore's wall, its ridge from
//! the wall in to the minor radius r₁ = 3 − 5√3/16, w(ρ) = 1/4 + (ρ − r₁)·2/√3 along the axis at
//! the radius ρ, centred on z = k + φ/2π, filling the bore between the faces; and both ends of the
//! bore countersunk at 120° to the radius 3.24 at the face.
//!
//! The ridge is kentron's screw extrusion (`sweep::screw_extrude`) of the trapezoid from a turn
//! below the nut to a turn above it, its root reaching 0.1 into the wall (where it adds nothing),
//! kept between the faces by a cylinder and united with the nut. Each countersink is a cone from
//! its apex on the axis reaching 1 past its face, cut.
use crate::bench::{frame, p, v};
use crate::shared::fillet::prism;
use crate::shared::parts::ridge;
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::{Cone, Cylinder};
use kentron::topology::{Model, Shape};

const HEIGHT: f64 = 5.2;
const PITCH: f64 = 1.0;
const BORE: f64 = 3.0;
const SINK: f64 = 3.24;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let corner = 10.0 / 3f64.sqrt();
    let hexagon: Vec<_> = (0..6).map(|k| {
        let angle = std::f64::consts::PI / 3.0 * f64::from(k);
        p(corner * angle.cos(), corner * angle.sin(), 0.0)
    }).collect();
    let body = prism(m, &hexagon, v(0.0, 0.0, HEIGHT))?;
    let drill = Cylinder::new(BORE, HEIGHT + 2.0).with_frame(frame(p(0.0, 0.0, -1.0), Direction::Z)).build(m)?;
    let mut nut = boolean::difference(m, body, drill)?;

    let minor = BORE - 5.0 / 16.0 * 3f64.sqrt() * PITCH;
    let base = BORE + 0.1 * PITCH;
    let width = |r: f64| PITCH / 4.0 + (r - minor) * 2.0 / 3f64.sqrt();
    let screwed = ridge(m, base, minor, width, -PITCH, PITCH, HEIGHT + 2.0 * PITCH)?;
    let between = Cylinder::new(base + 1.0, HEIGHT).build(m)?;
    let thread = boolean::intersection(m, screwed, between)?;
    nut = boolean::union(m, nut, thread)?;

    // half-angle 60°: SINK across at the face, its apex SINK/√3 inside
    let (slope, depth) = (3f64.sqrt(), SINK / 3f64.sqrt());
    for (face, out) in [(HEIGHT, 1.0), (0.0, -1.0)] {
        let apex = frame(p(0.0, 0.0, face - out * depth), Direction::new(0.0, 0.0, out));
        let sink = Cone::new(0.0, SINK + slope, depth + 1.0).with_frame(apex).build(m)?;
        nut = boolean::difference(m, nut, sink)?;
    }
    Ok(nut)
}
