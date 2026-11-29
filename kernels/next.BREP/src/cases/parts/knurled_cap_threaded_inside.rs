//! A bottle cap on the z axis, its panel on top: knurled outside and threaded inside.
//!
//! The shell is turned about the z axis from the outline through (0, 10.4), (13.85, 10.4),
//! (13.85, 0), (14.75, 0), (14.75, 11.6) and (0, 11.6) in the half-plane y = 0: the panel and the
//! skirt. The knurl is 90 teeth, each its quadrilateral (radius 14.75 at (n + 1/2)·4°, 15.05 at
//! (n + 5/8)·4°, 15.05 at (n + 7/8)·4°, 14.75 at (n + 1)·4°) extruded from z = 1 to 10.2. The
//! thread's ridge is the kernel's screw of a profile in a half-plane through the axis
//! (`screw_profile_brep`): the trapezoid of the half-plane y = 0 (x the radius) from the crest at
//! 12.8, 0.675 wide, out to the wall at 13.85, 0.675 + 1.05·2/√3 wide, centered on z = −0.7,
//! turned right-handed about z through four whole turns while it rises 2.7 a turn (to centered on
//! z = 10.1). It is cut square by its common with the cylinder of radius 14.3 from z = 2 to 8.8.
//! The shell, the teeth and the ridge are united in one operation.
use crate::solids::boolean::common;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{
    boolean_operation_nary, extrude_profile_brep, make_cylinder_brep, revolve_profile_brep, screw_profile_brep,
    BooleanOperation, BrepSolid,
};
use std::f64::consts::TAU;

pub fn build() -> Result<BrepSolid, Refusal> {
    let outline = polygon(&[
        p(0.0, 0.0, 10.4),
        p(13.85, 0.0, 10.4),
        p(13.85, 0.0, 0.0),
        p(14.75, 0.0, 0.0),
        p(14.75, 0.0, 11.6),
        p(0.0, 0.0, 11.6),
    ])?;
    let mut operands = vec![revolve_profile_brep(&outline, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), TAU)?];

    let pitch = 4f64.to_radians();
    let at = |r: f64, a: f64| p(r * a.cos(), r * a.sin(), 1.0);
    for n in 0..90 {
        let n = n as f64;
        let tooth = polygon(&[
            at(14.75, (n + 0.5) * pitch),
            at(15.05, (n + 0.625) * pitch),
            at(15.05, (n + 0.875) * pitch),
            at(14.75, (n + 1.0) * pitch),
        ])?;
        operands.push(extrude_profile_brep(&tooth, p(0.0, 0.0, 1.0), 9.2)?);
    }

    let (crest, wall) = (12.8, 13.85);
    let half_crest = 0.675 / 2.0;
    let half_root = (0.675 + (wall - crest) * 2.0 / 3f64.sqrt()) / 2.0;
    let centre = -0.7;
    let section = polygon(&[
        p(crest, 0.0, centre - half_crest),
        p(wall, 0.0, centre - half_root),
        p(wall, 0.0, centre + half_root),
        p(crest, 0.0, centre + half_crest),
    ])?;
    let ridge = screw_profile_brep(&section, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 2.7 / TAU, 4.0 * TAU)?;
    let span = make_cylinder_brep(p(0.0, 0.0, 2.0), p(0.0, 0.0, 1.0), 14.3, 6.8)?;
    operands.push(common(&ridge, &span)?);
    Ok(boolean_operation_nary(&operands, BooleanOperation::Union)?)
}
