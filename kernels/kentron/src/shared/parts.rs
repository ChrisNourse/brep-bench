//! What the parts implementations share: the plane their outlines in the xz plane are drawn on,
//! a section in it turned about the z axis, and a thread's ridge screwed about it.
use crate::bench::p;
use kentron::math::{Axis, Direction, Frame};
use kentron::sketch::{self, Outcome, Step};
use kentron::sweep;
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

/// The plane parallel to the xz plane at `y`, its u along x and its v along z (its normal −y).
pub fn xz_plane(y: f64) -> Frame {
    Frame::new(p(0.0, y, 0.0), Direction::NEG_Y, Direction::X)
}

/// The face the closed polygon through `corners`, (r, z) in the half-plane y = 0, bounds, drawn
/// with kentron's profile pen.
pub fn section(m: &mut Model, corners: &[(f64, f64)]) -> kentron::Result<Shape> {
    let mut steps = vec![Step::Start(corners[0].0, corners[0].1)];
    steps.extend(corners[1..].iter().map(|&(r, z)| Step::To(r, z)));
    sketch::profile(m, xz_plane(0.0), &steps, Outcome::Face)
}

/// The solid the outline through `corners`, (r, z) in the half-plane y = 0, fills as it turns a
/// whole turn about the z axis.
pub fn turned(m: &mut Model, corners: &[(f64, f64)]) -> kentron::Result<Shape> {
    let face = section(m, corners)?;
    Ok(sweep::revolve(m, face, Axis::Z, TAU)?.shape)
}

/// A thread's ridge, right-handed about the z axis, rising `pitch` a turn: its trapezoid in the
/// half-plane y = 0 from the radius `base` to the radius `crest`, `width(ρ)` along the axis at
/// the radius ρ and centred on the height `z`, screwed up `height` along the axis (kentron's
/// screw extrusion, `sweep::screw_extrude`).
pub fn ridge(m: &mut Model, base: f64, crest: f64, width: impl Fn(f64) -> f64, z: f64, pitch: f64, height: f64)
    -> kentron::Result<Shape> {
    let (wb, wc) = (width(base) / 2.0, width(crest) / 2.0);
    let trapezoid = section(m, &[(base, z - wb), (crest, z - wc), (crest, z + wc), (base, z + wb)])?;
    Ok(sweep::screw_extrude(m, trapezoid, Axis::Z, pitch, height)?.shape)
}
