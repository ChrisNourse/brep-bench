//! An M6 screw's shank 16 long on the z axis with its external thread (pitch 1, right-handed, the
//! metric basic profile), run out over a cone and pointed.
//!
//! The shank is turned about the z axis from the outline through (0, 0), (3, 0), (3, 0.5),
//! (r₁, 3), (r₁, 15.8), (r₁ − 0.2, 16) and (0, 16) in the half-plane y = 0, r₁ = 3 − 5√3/16 the
//! minor radius. The ridge is the kernel's screw of a profile in a half-plane through the axis
//! (`screw_profile_brep`): the trapezoid of the half-plane y = 0 (x the radius) from r₁, where it
//! is 3/4 wide, out to 3, where it is 1/8 wide, centered on z = −1/2, turned right-handed about z
//! through seventeen whole turns while it rises 1 a turn (to centered on z = 16.5). It is cut
//! square at z = 0.5 and off at the point by its common with the frustum about z from radius
//! r₁ − 0.2 + 15.5 at z = 0.5 to r₁ − 0.2 at z = 16 (the point's 45° cone), then united with the
//! shank.
use crate::solids::boolean::{common, union};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{make_cone_brep, revolve_profile_brep, screw_profile_brep, BrepSolid};
use std::f64::consts::TAU;

const MAJOR: f64 = 3.0;
const END: f64 = 16.0;

pub fn build() -> Result<BrepSolid, Refusal> {
    let minor = MAJOR - 5.0 * 3f64.sqrt() / 16.0;
    let tip = minor - 0.2;
    let outline = polygon(&[
        p(0.0, 0.0, 0.0),
        p(MAJOR, 0.0, 0.0),
        p(MAJOR, 0.0, 0.5),
        p(minor, 0.0, 3.0),
        p(minor, 0.0, END - 0.2),
        p(tip, 0.0, END),
        p(0.0, 0.0, END),
    ])?;
    let shank = revolve_profile_brep(&outline, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), TAU)?;

    let (crest, root) = (1.0 / 16.0, 3.0 / 8.0);
    let centre = -0.5;
    let section = polygon(&[
        p(minor, 0.0, centre - root),
        p(MAJOR, 0.0, centre - crest),
        p(MAJOR, 0.0, centre + crest),
        p(minor, 0.0, centre + root),
    ])?;
    let ridge = screw_profile_brep(&section, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 1.0 / TAU, 17.0 * TAU)?;
    let span = END - 0.5;
    let point = make_cone_brep(p(0.0, 0.0, 0.5), p(0.0, 0.0, 1.0), tip + span, tip, span)?;
    Ok(union(&shank, &common(&ridge, &point)?)?)
}
