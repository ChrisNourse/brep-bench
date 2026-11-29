//! A block from (0, 0, 0) to (10, 10, 5) whose vertical edge at x = 10, y = 10 has been broken by a
//! narrow flat at 45°: the prism from z = 0 to z = 5 on the pentagon (0, 0), (10, 0), (10, 9.9999),
//! (9.9999, 10), (0, 10). The flat is 0.0001√2 ≈ 0.00014 wide. Round the two edges where the flat
//! meets the block's sides, together, with a fillet of radius 1.
use crate::blends::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let broken = polygon(&[
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 9.9999],
        [9.9999, 10.0],
        [0.0, 10.0],
    ]);
    let solid = prism(broken, 0.0, 5.0, 30.0)?;
    let edges = pick(&solid, |a, m, b| {
        !near(a.z, b.z) && m.x > 9.99 && m.y > 9.99
    });
    blended(&solid, &edges, &round(1.0), true)
}
