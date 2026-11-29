//! An M6 screw's shank, 16 long on the z axis: plain at radius 3 to z = 0.5, its core running out
//! to the minor radius r₁ by z = 3, a 45° point at the end; its external thread of pitch 1 (the
//! metric basic profile, right-handed) from z = 0.5, cut off by the point's cone, joined to it.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{kept, revolve, screwed};
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

const PITCH: f64 = 1.;
const LENGTH: f64 = 16.;
const MAJOR: f64 = 3.;
/// Where the runout starts, and how long it is.
const TOP: f64 = 0.5;
const RUNOUT: f64 = 2.5;

pub fn build() -> Result<Brep, String> {
    let minor = MAJOR - 5. / 16. * 3f64.sqrt() * PITCH;
    let tip = minor - 0.2;
    let turned = |outline: &[[f64; 2]]| {
        let points: Vec<_> = outline.iter().map(|&[r, z]| [r, 0., z]).collect();
        revolve(&polygon(&points), [0.; 3], [0., 0., 1.], TAU)
    };
    let shank = turned(&[[0., 0.], [MAJOR, 0.], [MAJOR, TOP], [minor, TOP + RUNOUT],
                         [minor, LENGTH - (minor - tip)], [tip, LENGTH], [0., LENGTH]])?;
    // the ridge: its trapezoid in the half-plane y = 0, centred on z = −0.5 (the heights
    // k + 1/2 + φ/2π there), reaching 0.1 inside the core so the join does not meet it face to
    // face, screwed from a turn below the runout to a turn past the end
    let w = |r: f64| PITCH / 8. + (MAJOR - r) * 2. / 3f64.sqrt();
    let (base, z) = (minor - 0.1 * PITCH, TOP - PITCH);
    let section = polygon(&[[base, 0., z - w(base) / 2.], [MAJOR, 0., z - w(MAJOR) / 2.],
                            [MAJOR, 0., z + w(MAJOR) / 2.], [base, 0., z + w(base) / 2.]]);
    let turns = (LENGTH - TOP + 2. * PITCH) / PITCH;
    let ridge = screwed(&section, [0.; 3], [0., 0., 1.], TAU * turns, PITCH * turns)?;
    let ridge = kept(&ridge, [0., 0., TOP], [0., 0., 1.], 0.)?;
    // cut off by the point's cone, the 45° cone through (r₁ − 0.2, 16)
    let point = turned(&[[0., TOP - 1.], [MAJOR + 1., TOP - 1.], [MAJOR + 1., LENGTH - (MAJOR + 1. - tip)],
                         [tip, LENGTH], [0., LENGTH]])?;
    let ridge = combined(&ridge, &point, Op::Common, 0.)?;
    Ok(combined(&shank, &ridge, Op::Union, 0.)?)
}
