//! An M6 hex nut on the z axis: the hexagon 10 across its flats from z = 0 to 5.2, bored at radius
//! 3, its internal thread of pitch 1 (the metric basic profile, right-handed) joined to the bore's
//! wall, and both ends countersunk at 120° to radius 3.24.
use std::f64::consts::PI;

use springrep::boolean::{difference, difference_all, intersection, union};
use springrep::math::{Point3, Vec3};
use springrep::primitive::{cone, cylinder};
use springrep::sweep::{Helix, extrude, helix};
use springrep::topo::Brep;

use crate::shared::parts::{polygon, xz};
use crate::shared::{at, e, frame};

const HEIGHT: f64 = 5.2;
const PITCH: f64 = 1.;
const BORE: f64 = 3.;
const SINK: f64 = 3.24;

/// The thread's ridge between the nut's faces: its trapezoid in the half-plane y = 0, x > 0,
/// centred on z = −1, screwed a turn past each face and kept between them. It reaches 0.1 past the
/// bore into the wall, so that the join does not meet it face to face.
fn ridge() -> Result<Brep, String> {
    let minor = BORE - 5. / 16. * 3f64.sqrt() * PITCH;
    let base = BORE + 0.1 * PITCH;
    let w = |r: f64| PITCH / 4. + (r - minor) * 2. / 3f64.sqrt();
    let z = -PITCH;
    let section = polygon(
        &[(base, z - w(base) / 2.), (minor, z - w(minor) / 2.), (minor, z + w(minor) / 2.), (base, z + w(base) / 2.)],
        "flank",
    );
    let screw = Helix { origin: Point3::ZERO, axis: Vec3::Z, rise: PITCH / (2. * PI), sign: 1. };
    let turns = (HEIGHT + 2. * PITCH) / PITCH;
    let ridge = helix(&section, &xz(0.)?, &screw, 2. * PI * turns, "ridge").map_err(e)?;
    let between = cylinder(&at([0., 0., 0.]), base + 1., HEIGHT, "between").map_err(e)?;
    intersection(&ridge, &between).map_err(e)
}

/// The 120° countersink at the face z = `face`, opening away from the nut along `out`: the cone
/// from its apex on the axis, `SINK` in radius at the face, reaching 1 past it.
fn countersink(face: f64, out: f64) -> Result<Brep, String> {
    let t = (PI / 3.).tan();
    let depth = SINK / t;
    let apex = frame([0., 0., face - out * depth], [0., 0., out], [1., 0., 0.])?;
    cone(&apex, 0., SINK + t, depth + 1., "sink").map_err(e)
}

pub fn build() -> Result<Brep, String> {
    let rc = 10. / 3f64.sqrt();
    let corners: Vec<(f64, f64)> = (0..6).map(|i| { let a = PI / 3. * i as f64; (rc * a.cos(), rc * a.sin()) }).collect();
    let body = extrude(&polygon(&corners, "flat"), &at([0., 0., 0.]), HEIGHT, "nut").map_err(e)?;
    let drill = cylinder(&at([0., 0., -1.]), BORE, HEIGHT + 2., "bore").map_err(e)?;
    let nut = union(&difference(&body, &drill).map_err(e)?, &ridge()?).map_err(e)?;
    let sinks = [countersink(HEIGHT, 1.)?, countersink(0., -1.)?];
    difference_all(&nut, &sinks.iter().collect::<Vec<_>>()).map_err(e)
}
