//! The solid a cone fills as it is spun 150° about the z axis, which crosses its axis inside it.
//!
//! Through the kernel's whole sweep of a solid (`sweep_solid`): the cone, a solid of revolution
//! about its axis through the origin along w = (cos 30°, 0, sin 30°), its meridian the triangle
//! from its point at −2 out to its base's rim at 5 (radius 7 tan 25°) and back along the axis;
//! turned about the z axis from 0° to 150°. The turn's axis meets the cone's at the origin, inside
//! it, so the kernel fills the cone out to the sphere through its rim about that point (a cap it
//! sweeps anyway) and bounds the sweep by that filled cone where the turn starts and stops and
//! by its section through both axes turned.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{sweep_solid, BrepSolid, OutlinePiece, ScrewStep, SolidMotion, SolidTool};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (s30, c30) = 30f64.to_radians().sin_cos();
    let rim = 7.0 * 25f64.to_radians().tan();
    let cone = SolidTool::Revolved {
        axis_origin: p(0.0, 0.0, 0.0),
        axis_direction: p(c30, 0.0, s30),
        radial: p(-s30, 0.0, c30),
        meridian: vec![
            OutlinePiece::Line { from: [0.0, -2.0], to: [rim, 5.0] },
            OutlinePiece::Line { from: [rim, 5.0], to: [0.0, 5.0] },
            OutlinePiece::Line { from: [0.0, 5.0], to: [0.0, -2.0] },
        ],
    };
    let motion = SolidMotion {
        steps: vec![ScrewStep { axis_origin: p(0.0, 0.0, 0.0), axis_direction: p(0.0, 0.0, 1.0), turn: 1.0, advance: 0.0 }],
        from: 0.0,
        to: 150f64.to_radians(),
    };
    Ok(sweep_solid(&cone, &motion)?)
}
