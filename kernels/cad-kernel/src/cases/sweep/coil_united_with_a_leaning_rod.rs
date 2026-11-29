//! The coil the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0 sweeps along two
//! right-handed turns of the screw about the z axis rising 2.5 a turn, united with the rod of
//! radius 2 whose axis runs 15 from (2.5, −6.5, 0.5) along (−1, 2.5, 1).
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, screwed};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::unit;
use std::f64::consts::TAU;

const TURNS: f64 = 2.;
const PITCH: f64 = 2.5;

pub fn build() -> Result<Brep, String> {
    // the disk in the half-plane y = 0, x > 0, screwed about the z axis
    let section = disc([7., 0., 0.75], [0., 1., 0.], 0.5);
    let coil = screwed(&section, [0.; 3], [0., 0., 1.], TAU * TURNS, PITCH * TURNS)?;
    let rod = prism(&disc([2.5, -6.5, 0.5], unit([-1., 2.5, 1.]), 2.), 0., 15.)?;
    Ok(combined(&coil, &rod, Op::Union, 0.)?)
}
