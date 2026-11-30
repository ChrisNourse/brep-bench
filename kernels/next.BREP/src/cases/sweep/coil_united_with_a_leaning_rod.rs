//! A coil united with a leaning rod. The coil is the kernel's screw of a profile in a half-plane
//! through the axis (`screw_profile_brep`): the disk of radius 0.5 about (7, 0, 0.75) in the plane
//! y = 0, turned right-handed about the z axis through two whole turns while it rises 2.5 a turn.
//! The rod is the cylinder of radius 2 whose axis starts at (2.5, −6.5, 0.5) and runs 15 along
//! (−1, 2.5, 1).
use crate::solids::boolean::union;
use crate::solids::p;
use crate::solids::sweep::circle;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, screw_profile_brep, BrepSolid};
use std::f64::consts::TAU;

pub fn build() -> Result<BrepSolid, Refusal> {
    let disk = circle(p(7.0, 0.0, 0.75), p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 0.5)?;
    let coil = screw_profile_brep(&disk, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 2.5 / TAU, 2.0 * TAU)?;
    let along = p(-1.0, 2.5, 1.0).normalized()?;
    let rod = make_cylinder_brep(p(2.5, -6.5, 0.5), along, 2.0, 15.0)?;
    Ok(union(&coil, &rod)?)
}
