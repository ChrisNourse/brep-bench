//! An M8 coarse thread (pitch 1.25, right-handed, the metric basic profile) united with its shank.
//!
//! The shank is turned about the z axis from the outline through (0, 0), (4, 0), (4, 7.5),
//! (r₁, 10.625), (r₁, 18.125) and (0, 18.125) in the half-plane y = 0, r₁ = 4 − 5√3·1.25/16 the
//! minor radius. The ridge is the kernel's screw of a profile in a half-plane through the axis
//! (`screw_profile_brep`): the trapezoid of the half-plane y = 0 (x the radius) from r₁ to 4, its
//! crest 1.25/8 wide on the radius 4 and its root 3·1.25/4 wide on r₁, centered on z = 5, turned
//! right-handed about z through nine whole turns while it rises 1.25 a turn (to centered on
//! z = 16.25), so that it starts wholly below z = 6.25 and ends wholly above 15.625. It is cut
//! square at both by its common with the cylinder of radius 5 about z from z = 6.25 to 15.625, then
//! united with the shank.
use crate::solids::boolean::{common, union};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, revolve_profile_brep, screw_profile_brep, BrepSolid};
use std::f64::consts::TAU;

const PITCH: f64 = 1.25;
const MAJOR: f64 = 4.0;

pub fn build() -> Result<BrepSolid, Refusal> {
    let minor = MAJOR - 5.0 * 3f64.sqrt() * PITCH / 16.0;
    let shank_outline = polygon(&[
        p(0.0, 0.0, 0.0),
        p(MAJOR, 0.0, 0.0),
        p(MAJOR, 0.0, 7.5),
        p(minor, 0.0, 10.625),
        p(minor, 0.0, 18.125),
        p(0.0, 0.0, 18.125),
    ])?;
    let shank = revolve_profile_brep(&shank_outline, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), TAU)?;

    // w(ρ) = P/8 + (4 − ρ)·2/√3: P/8 on the crest, 3P/4 on the root.
    let (crest, root) = (PITCH / 16.0, 3.0 * PITCH / 8.0);
    let centre = 5.0;
    let section = polygon(&[
        p(minor, 0.0, centre - root),
        p(MAJOR, 0.0, centre - crest),
        p(MAJOR, 0.0, centre + crest),
        p(minor, 0.0, centre + root),
    ])?;
    let turns = 9.0;
    let ridge = screw_profile_brep(&section, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), PITCH / TAU, turns * TAU)?;
    let span = make_cylinder_brep(p(0.0, 0.0, 6.25), p(0.0, 0.0, 1.0), 5.0, 15.625 - 6.25)?;
    let ridge = common(&ridge, &span)?;
    Ok(union(&shank, &ridge)?)
}
