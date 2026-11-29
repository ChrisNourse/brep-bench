//! An M6 screw's shank, 16 long on the z axis: plain at radius 3 to z = 0.5, its core running out
//! to the minor radius r₁ by z = 3, a 45° point at the end; its external thread of pitch 1 (the
//! metric basic profile, right-handed) from z = 0.5, cut off by the point's cone, joined to it.
use std::f64::consts::{PI, TAU};

use springrep::boolean::{intersection, union};
use springrep::math::{Point3, Vec3};
use springrep::sweep::{Helix, helix, revolve};
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::parts::{polygon, xz};

const PITCH: f64 = 1.;
const LENGTH: f64 = 16.;
const MAJOR: f64 = 3.;
const TOP: f64 = 0.5;
const RUNOUT: f64 = 2.5;

fn turned(outline: &[(f64, f64)], name: &str) -> Result<Brep, String> {
    revolve(&polygon(outline, name), &xz(0.)?, Vec3::ZERO, Vec3::Z, TAU, name).map_err(e)
}

pub fn build() -> Result<Brep, String> {
    let minor = MAJOR - 5. / 16. * 3f64.sqrt() * PITCH;
    let tip = minor - 0.2;
    let shank = turned(&[(0., 0.), (MAJOR, 0.), (MAJOR, TOP), (minor, TOP + RUNOUT),
                         (minor, LENGTH - (minor - tip)), (tip, LENGTH), (0., LENGTH)], "shank")?;
    // the ridge's trapezoid in the half-plane y = 0, centred on z = −0.5, reaching 0.1 inside the
    // core, screwed from a turn below the runout to a turn past the end
    let w = |r: f64| PITCH / 8. + (MAJOR - r) * 2. / 3f64.sqrt();
    let (base, z) = (minor - 0.1 * PITCH, TOP - PITCH);
    let section = polygon(&[(base, z - w(base) / 2.), (MAJOR, z - w(MAJOR) / 2.),
                            (MAJOR, z + w(MAJOR) / 2.), (base, z + w(base) / 2.)], "flank");
    let screw = Helix { origin: Point3::ZERO, axis: Vec3::Z, rise: PITCH / (2. * PI), sign: 1. };
    let turns = (LENGTH - TOP + 2. * PITCH) / PITCH;
    let ridge = helix(&section, &xz(0.)?, &screw, TAU * turns, "ridge").map_err(e)?;
    // kept from the runout's start up to the point's cone, the 45° cone through (r₁ − 0.2, 16)
    let point = turned(&[(0., TOP), (MAJOR + 1., TOP), (MAJOR + 1., LENGTH - (MAJOR + 1. - tip)),
                         (tip, LENGTH), (0., LENGTH)], "point")?;
    let ridge = intersection(&ridge, &point).map_err(e)?;
    union(&shank, &ridge).map_err(e)
}
