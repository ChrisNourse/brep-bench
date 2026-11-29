//! A block standing on the square 0 ≤ x ≤ 20, 0 ≤ y ≤ 20 of the xy plane, its floor flat at z = 0,
//! its four sides upright in the planes x = 0, x = 20, y = 0 and y = 20, and its top a Bézier patch
//! of degree 15 each way, non-rational: a net of 16 × 16 control points.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let grid: Vec<f64> = (0..16).map(|k| 20.0 * f64::from(k) / 15.0).collect();
    let top = graph(
        (15, 15),
        (bezier_knots(15), bezier_knots(15)),
        &grid,
        &grid,
        &|i, j| 4.0 + ((3 * i + 5 * j) % 7) as f64,
        None,
    )?;
    // Everything straight under the top, down to the floor at z = 0.
    block_under(&top)
}
