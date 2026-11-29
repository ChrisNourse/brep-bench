//! A block, the box from (−3, −3, −3) to (3, 3, 3), with a closed void inside it: everything a cube
//! passes through as it turns a whole turn about its own long diagonal, wholly inside the block.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-3.0, -3.0, -3.0], [3.0, 3.0, 3.0])?;
    let cube = block_of(s)?;
    // A whole turn about the line through (−1, −1, −1) and (1, 1, 1).
    let turn = Motion::turn(
        Point3::splat(-1.0),
        Point3::ONE,
        0.0,
        std::f64::consts::TAU,
    );
    let void = kernel(passed(&cube, &turn, "void"))?;
    apply(Op::Cut, &block, &void)
}

/// The cube from (−1, −1, −1) to (1, 1, 1).
fn block_of(s: &mut Scene) -> Built {
    block(s, [-1.0; 3], [1.0; 3])
}
