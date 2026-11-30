//! The half of the cylinder of radius 5 about the z axis from z = 0 to z = 10 where y ≥ 0, every
//! one of its eight edges rounded to radius 1: the two half-circle rims, the two straight edges
//! where the round face meets the flat one, and the four where the flat face meets the ends. Three
//! rounds meet at each of its four corners, closed by a ball.
use crate::bench::edges;
use crate::Refusal;
use kentron::blend;
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};
use std::f64::consts::PI;

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    // the cylinder turned only a half turn, from +x through +y to −x
    let half = Cylinder::new(5.0, 10.0).with_angle(PI).build(m)?;
    let all = edges(m, half);
    Ok(blend::fillet(m, half, &all, 1.0)?)
}
