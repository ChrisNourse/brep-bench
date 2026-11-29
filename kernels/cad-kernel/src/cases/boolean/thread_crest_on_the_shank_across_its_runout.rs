//! An M8 shank, plain at radius 4 to z = 7.5, its core running out to the minor radius r₁ by
//! z = 10.625 and on to z = 18.125, united with its external thread of pitch 1.25 (the metric basic
//! profile, right-handed) from z = 6.25 to 15.625: over the turn below the runout the thread's
//! crest lies on the shank's wall.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{kept, revolve, screwed};
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

const PITCH: f64 = 1.25;
const MAJOR: f64 = 4.;
const FROM: f64 = 6.25;
const TO: f64 = 15.625;

pub fn build() -> Result<Brep, String> {
    let minor = MAJOR - 5. / 16. * 3f64.sqrt() * PITCH;
    let outline: Vec<_> = [[0., 0.], [MAJOR, 0.], [MAJOR, 7.5], [minor, 10.625], [minor, 18.125], [0., 18.125]]
        .iter().map(|&[r, z]| [r, 0., z]).collect();
    let shank = revolve(&polygon(&outline), [0.; 3], [0., 0., 1.], TAU)?;
    // the ridge's trapezoid in the half-plane y = 0, centred on z = 5 (the heights 1.25(k + φ/2π)
    // there), reaching 0.1 pitch inside the core so the join does not meet it face to face,
    // screwed from a turn below the thread's start to a turn past its end and cut square to them
    let w = |r: f64| PITCH / 8. + (MAJOR - r) * 2. / 3f64.sqrt();
    let (base, z) = (minor - 0.1 * PITCH, FROM - PITCH);
    let section = polygon(&[[base, 0., z - w(base) / 2.], [MAJOR, 0., z - w(MAJOR) / 2.],
                            [MAJOR, 0., z + w(MAJOR) / 2.], [base, 0., z + w(base) / 2.]]);
    let turns = (TO - FROM + 2. * PITCH) / PITCH;
    let ridge = screwed(&section, [0.; 3], [0., 0., 1.], TAU * turns, PITCH * turns)?;
    let ridge = kept(&ridge, [0., 0., FROM], [0., 0., 1.], 0.)?;
    let ridge = kept(&ridge, [0., 0., TO], [0., 0., -1.], 0.)?;
    Ok(combined(&shank, &ridge, Op::Union, 0.)?)
}
