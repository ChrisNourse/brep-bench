//! An M6 hex nut on the z axis, threaded inside and countersunk at both ends.
//!
//! The nut is the regular hexagon 10 across its flats (corners 10/√3 from the axis, the first on
//! +x) extruded from z = 0 to 5.2, less the bore of radius 3. The thread's ridge is the kernel's
//! screw of a profile in a half-plane through the axis (`screw_profile_brep`): the trapezoid of the
//! half-plane y = 0 (x the radius) from the wall at 3, where it is 7/8 wide, in to the minor radius
//! r₁ = 3 − 5√3/16, where it is 1/4 wide, centered on z = −1, turned right-handed about z through
//! seven whole turns while it rises 1 a turn (to centered on z = 6). It is cut off by the nut's
//! faces, its common with the cylinder of radius 3.2 from z = 0 to 5.2, and united with the nut.
//! Each countersink is the cone of half-angle 60° whose radius at the face is 3.24, its apex on the
//! axis 3.24/√3 inside the face, run 1 past the face and removed.
use crate::solids::boolean::{common, cut, union};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_cone_brep, make_cylinder_brep, screw_profile_brep, BrepSolid};
use std::f64::consts::{PI, TAU};

const HEIGHT: f64 = 5.2;
const WALL: f64 = 3.0;

pub fn build() -> Result<BrepSolid, Refusal> {
    let corner = 10.0 / 3f64.sqrt();
    let hexagon: Vec<_> = (0..6).map(|k| {
        let a = k as f64 * PI / 3.0;
        p(corner * a.cos(), corner * a.sin(), 0.0)
    }).collect();
    let prism = extrude_profile_brep(&polygon(&hexagon)?, p(0.0, 0.0, 1.0), HEIGHT)?;
    let bore = make_cylinder_brep(p(0.0, 0.0, -1.0), p(0.0, 0.0, 1.0), WALL, HEIGHT + 2.0)?;
    let nut = cut(&prism, &bore)?;

    let minor = WALL - 5.0 * 3f64.sqrt() / 16.0;
    let (crest, root) = (1.0 / 8.0, 7.0 / 16.0);
    let centre = -1.0;
    let section = polygon(&[
        p(minor, 0.0, centre - crest),
        p(WALL, 0.0, centre - root),
        p(WALL, 0.0, centre + root),
        p(minor, 0.0, centre + crest),
    ])?;
    let ridge = screw_profile_brep(&section, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 1.0 / TAU, 7.0 * TAU)?;
    let span = make_cylinder_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 3.2, HEIGHT)?;
    let mut nut = union(&nut, &common(&ridge, &span)?)?;

    let depth = 3.24 / 3f64.sqrt();
    let reach = depth + 1.0;
    let top = make_cone_brep(p(0.0, 0.0, HEIGHT - depth), p(0.0, 0.0, 1.0), 0.0, reach * 3f64.sqrt(), reach)?;
    let bottom = make_cone_brep(p(0.0, 0.0, depth), p(0.0, 0.0, -1.0), 0.0, reach * 3f64.sqrt(), reach)?;
    for sink in [top, bottom] {
        nut = cut(&nut, &sink)?;
    }
    Ok(nut)
}
