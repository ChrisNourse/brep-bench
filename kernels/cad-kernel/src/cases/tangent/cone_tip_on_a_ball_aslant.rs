//! A cone, apex at the origin, base radius 5 at 8 along its axis (1, −0.3, 6), united with the
//! ball of radius 2 about (0, 0, −2): the apex stands on the ball's top.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{cone, sphere};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::unit;

const BALL: f64 = 2.;
const RADIUS: f64 = 5.;
const LENGTH: f64 = 8.;

pub fn build() -> Result<Brep, String> {
    let cone = cone([0., 0., 0.], unit([1., -0.3, 6.]), 0., RADIUS, LENGTH)?;
    let ball = sphere([0., 0., -BALL], [0., 0., 1.], BALL)?;
    Ok(combined(&cone, &ball, Op::Union, 0.)?)
}
