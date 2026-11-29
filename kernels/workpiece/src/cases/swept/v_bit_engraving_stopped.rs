//! A block, the box from (0, −10, −10) to (30, 10, 0), with a line engraved into its top by a V bit
//! that stops inside it at both ends.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The bit is convex, and every line along the
    // slide that meets it meets its section by the plane x = 5 through
    // its axis, square to the slide, the triangle from its point up to
    // its top's diameter: so what it passes through is the bit where it
    // starts and where it stops, and that triangle slid along x by 15.
    let block = block(s, [0.0, -10.0, -10.0], [30.0, 10.0, 0.0])?;
    let bit = placed(&cone(s, -2.0, 3.0, 5.0)?, &|p| p + Point3::X * 5.0)?;
    let section = polygon3(&[
        Point3::new(5.0, 0.0, -2.0),
        Point3::new(5.0, 5.0, 3.0),
        Point3::new(5.0, -5.0, 3.0),
    ])?;
    let by = Point3::X * 15.0;
    let mut swept = slid("groove", &section, by)?;
    swept = apply(Op::Union, &swept, &bit)?;
    swept = apply(Op::Union, &swept, &placed(&bit, &|p| p + by)?)?;
    apply(Op::Cut, &block, &swept)
}
