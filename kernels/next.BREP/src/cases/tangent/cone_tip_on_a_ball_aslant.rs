//! A solid cone, its apex at the origin and its base the disk of radius 5 at 8 along its axis
//! (1, −0.3, 6), united with the ball of radius 2 about (0, 0, −2), whose top is the apex.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cone_brep, make_sphere_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let axis = p(1.0, -0.3, 6.0).normalized()?;
    // pointed at its base point, the apex, opening along the axis
    let cone = make_cone_brep(p(0.0, 0.0, 0.0), axis, 0.0, 5.0, 8.0)?;
    let ball = make_sphere_brep(p(0.0, 0.0, -2.0), 2.0, p(0.0, 0.0, 1.0))?;
    Ok(union(&cone, &ball)?)
}
