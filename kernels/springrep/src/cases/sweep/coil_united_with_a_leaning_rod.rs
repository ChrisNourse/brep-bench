//! The coil the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0 sweeps along two
//! right-handed turns of the screw about the z axis rising 2.5 a turn, united with the rod of
//! radius 2 whose axis runs 15 from (2.5, −6.5, 0.5) along (−1, 2.5, 1).
use std::f64::consts::PI;

use springrep::boolean::union;
use springrep::math::{Frame, Point3, Vec2, Vec3};
use springrep::profile::Profile;
use springrep::sweep::{Helix, helix};
use springrep::topo::Brep;

use crate::shared::boolean::rod;
use crate::shared::e;

pub fn build() -> Result<Brep, String> {
    let screw = Helix { origin: Point3::ZERO, axis: Vec3::Z, rise: 2.5 / (2. * PI), sign: 1. };
    // the disk in the half-plane y = 0, x > 0: its plane's normal is y
    let section = Frame::new(Point3::new(7., 0., 0.75), Vec3::Y, Vec3::X).map_err(e)?;
    // (springrep gives a circle by its diameter)
    let disk = Profile::circle(Vec2::ZERO, 1.);
    let coil = helix(&disk, &section, &screw, 4. * PI, "coil").map_err(e)?;
    let rod = rod([2.5, -6.5, 0.5], [-1., 2.5, 1.], 2., 15., "rod")?;
    union(&coil, &rod).map_err(e)
}
