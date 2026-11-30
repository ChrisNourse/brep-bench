//! A bottle cap on the z axis, open below: the panel, the disk of radius 14.75 from z = 10.4 to
//! 11.6, over the skirt, the tube from radius 13.85 to 14.75 from z = 0 to 10.4, turned from its
//! section; 90 flat-topped teeth round the skirt from z = 1 to 10.2, the n-th the quadrilateral
//! through (14.75, (n + 1/2)θ), (15.05, (n + 5/8)θ), (15.05, (n + 7/8)θ) and (14.75, (n + 1)θ) in
//! polar coordinates, θ = 4°; and an internal thread of pitch 2.7, right-handed, its ridge from
//! the skirt's wall in to its crest at radius 12.8, w(ρ) = 0.675 + (ρ − 12.8)·2/√3 along the axis
//! at the radius ρ, centred on z = 2 + 2.7(k + φ/2π), from z = 2 to 8.8, cut square at both.
//!
//! The knurl is one prism, on the ring whose outside runs along the skirt's circle and round the
//! teeth and whose inside is the circle 0.15 inside the skirt's outside, united with the shell.
//! The ridge is kentron's screw extrusion (`sweep::screw_extrude`) of the trapezoid from a turn
//! below its start to a turn past its end, its root reaching 0.25 into the skirt (where it adds
//! nothing), kept between its ends by a cylinder and united with the cap.
use crate::bench::{frame, p, v};
use crate::shared::parts::{ridge, turned};
use kentron::boolean;
use kentron::geometry::curve::{Circle, Curve};
use kentron::make;
use kentron::math::{Direction, Frame};
use kentron::primitives::Cylinder;
use kentron::sweep;
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

const INSIDE: f64 = 13.85;
const OUTSIDE: f64 = 14.75;
const HEIGHT: f64 = 11.6;
const PANEL: f64 = 1.2;

/// The knurl: the ring of the 90 teeth on the skirt's circle, less the circle 0.15 inside it,
/// from z = 1 to 10.2.
fn knurl(m: &mut Model) -> kentron::Result<Shape> {
    let (teeth, peak, z0, z1) = (90, OUTSIDE + 0.3, 1.0, 10.2);
    let step = TAU / f64::from(teeth);
    let at = |r: f64, a: f64| p(r * a.cos(), r * a.sin(), z0);
    let circle = Curve::Circle(Circle::new(Frame::new(p(0.0, 0.0, z0), Direction::Z, Direction::X), OUTSIDE));
    let mut sides = Vec::new();
    for k in 0..teeth {
        let a = step * f64::from(k);
        sides.push(make::edge_from_curve_range(m, circle.clone(), a, a + step / 2.0)?);
        let tooth = [at(OUTSIDE, a + 0.5 * step), at(peak, a + 0.625 * step), at(peak, a + 0.875 * step), at(OUTSIDE, a + step)];
        for pair in tooth.windows(2) {
            sides.push(make::edge_between(m, pair[0], pair[1])?);
        }
    }
    let outline = make::wire(m, &sides)?;
    let ring = make::planar_face(m, outline)?;
    let inner = Curve::Circle(Circle::new(frame(p(0.0, 0.0, z0), Direction::NEG_Z), OUTSIDE - 0.15));
    let inner = make::edge_from_curve(m, inner)?;
    let hole = make::wire(m, &[inner])?;
    let ring = make::face_with_holes(m, ring, &[hole])?;
    Ok(sweep::extrude(m, ring, v(0.0, 0.0, z1 - z0))?.shape)
}

/// The thread's ridge, from z = 2 to 8.8.
fn thread(m: &mut Model) -> kentron::Result<Shape> {
    let (pitch, crest, z0, z1) = (2.7, 12.8, 2.0, 8.8);
    let base = INSIDE + 0.25;
    let width = |r: f64| pitch / 4.0 + (r - crest) * 2.0 / 3f64.sqrt();
    let screwed = ridge(m, base, crest, width, z0 - pitch, pitch, z1 - z0 + 2.0 * pitch)?;
    let between = Cylinder::new(base + 1.0, z1 - z0).with_frame(frame(p(0.0, 0.0, z0), Direction::Z)).build(m)?;
    boolean::intersection(m, screwed, between)
}

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let under = HEIGHT - PANEL;
    let shell = turned(m, &[(0.0, under), (INSIDE, under), (INSIDE, 0.0), (OUTSIDE, 0.0), (OUTSIDE, HEIGHT), (0.0, HEIGHT)])?;
    let knurl = knurl(m)?;
    let cap = boolean::union(m, shell, knurl)?;
    let thread = thread(m)?;
    boolean::union(m, cap, thread)
}
