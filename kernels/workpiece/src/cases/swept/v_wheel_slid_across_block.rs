//! A block, the box from (0, −5, 0) to (20, 5, 10), with a V groove cut across its top by a wheel
//! with a sharp rim.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. Below z = 11 (its bore's lowest point) the
    // wheel's shadow along the slide on the plane x = −8 through its axis
    // is its section there, the triangle the case draws it from: every
    // line along x below its bore that meets the wheel meets that
    // triangle. So within the block (below z = 10) what the wheel passes
    // through is the triangle slid along x by 36; the wheel where it
    // starts and where it stops is clear of the block.
    let block = block(s, [0.0, -5.0, 0.0], [20.0, 5.0, 10.0])?;
    let half = 3.0 * 30.0_f64.to_radians().tan();
    let section = polygon3(&[
        Point3::new(-8.0, 0.0, 8.0),
        Point3::new(-8.0, half, 11.0),
        Point3::new(-8.0, -half, 11.0),
    ])?;
    let groove = slid("groove", &section, Point3::X * 36.0)?;
    apply(Op::Cut, &block, &groove)
}
