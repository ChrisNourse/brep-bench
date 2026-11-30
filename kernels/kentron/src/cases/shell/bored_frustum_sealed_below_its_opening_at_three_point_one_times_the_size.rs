//! The bored frustum of `shell/bored-frustum-sealed-below-its-opening` with every length 3.1 times
//! as long: the cone frustum on the z axis from the disc of radius 18.6 at z = 0 to the disc of
//! radius 9.3 at z = 12.4, bored through along the axis by a hole of radius 3.1, shelled inward to a
//! wall 3.1 thick, open at its top. The side, the base and the bore, each moved 3.1 inward and
//! extended until they meet, close the cavity below the opening.
use crate::Refusal;
use crate::bench::{frame, p};
use crate::shared::offset::frustum;
use crate::shared::shell;
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::Join;
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};

const SCALE: f64 = 3.1;

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let solid = frustum(m, 6.0 * SCALE, 3.0 * SCALE, 4.0 * SCALE)?;
    let drill = Cylinder::new(SCALE, 6.0 * SCALE).with_frame(frame(p(0.0, 0.0, -SCALE), Direction::Z)).build(m)?;
    let bored = boolean::difference(m, solid, drill)?;
    // open at the top, the annulus at z = 12.4
    shell::inward(m, bored, &[p(0.0, 2.0 * SCALE, 4.0 * SCALE)], SCALE, Join::Arc)
}
