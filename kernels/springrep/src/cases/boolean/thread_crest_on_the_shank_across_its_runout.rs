//! An M8 shank, plain at radius 4 to z = 7.5, its core running out to the minor radius r₁ by
//! z = 10.625 and on to z = 18.125, united with its external thread of pitch 1.25 (the metric basic
//! profile, right-handed) from z = 6.25 to 15.625: over the turn below the runout the thread's
//! crest lies on the shank's wall.
use std::f64::consts::{PI, TAU};

use springrep::boolean::{intersection, union};
use springrep::math::{Point3, Vec3};
use springrep::primitive::cylinder;
use springrep::sweep::{Helix, helix, revolve};
use springrep::topo::Brep;

use crate::shared::parts::{polygon, xz};
use crate::shared::{at, e};

const PITCH: f64 = 1.25;
const MAJOR: f64 = 4.;
const FROM: f64 = 6.25;
const TO: f64 = 15.625;

pub fn build() -> Result<Brep, String> {
    let minor = MAJOR - 5. / 16. * 3f64.sqrt() * PITCH;
    let outline = polygon(&[(0., 0.), (MAJOR, 0.), (MAJOR, 7.5), (minor, 10.625), (minor, 18.125), (0., 18.125)], "shank");
    let shank = revolve(&outline, &xz(0.)?, Vec3::ZERO, Vec3::Z, TAU, "shank").map_err(e)?;
    // the ridge's trapezoid in the half-plane y = 0, centred on z = 5, reaching 0.1 pitch inside
    // the core, screwed from a turn below the thread's start to a turn past its end
    let w = |r: f64| PITCH / 8. + (MAJOR - r) * 2. / 3f64.sqrt();
    let (base, z) = (minor - 0.1 * PITCH, FROM - PITCH);
    let section = polygon(&[(base, z - w(base) / 2.), (MAJOR, z - w(MAJOR) / 2.),
                            (MAJOR, z + w(MAJOR) / 2.), (base, z + w(base) / 2.)], "flank");
    let screw = Helix { origin: Point3::ZERO, axis: Vec3::Z, rise: PITCH / (2. * PI), sign: 1. };
    let turns = (TO - FROM + 2. * PITCH) / PITCH;
    let ridge = helix(&section, &xz(0.)?, &screw, TAU * turns, "ridge").map_err(e)?;
    // cut square at the thread's ends
    let between = cylinder(&at([0., 0., FROM]), MAJOR + 1., TO - FROM, "between").map_err(e)?;
    let ridge = intersection(&ridge, &between).map_err(e)?;
    union(&shank, &ridge).map_err(e)
}
