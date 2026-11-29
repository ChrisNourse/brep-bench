//! A block standing on the square 0 ≤ x ≤ 20, 0 ≤ y ≤ 20 of the xy plane, its floor flat at z = 0,
//! its four sides upright in the planes x = 0, x = 20, y = 0 and y = 20, and its top a clamped
//! bicubic B-spline surface, non-rational, of 6 × 5 control points.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let heights = [
        [3.0, 5.0, 6.0, 5.0, 4.0],
        [5.0, 9.0, 11.0, 8.0, 5.0],
        [6.0, 12.0, 15.0, 10.0, 6.0],
        [4.0, 10.0, 18.0, 9.0, 5.0],
        [5.0, 8.0, 9.0, 7.0, 4.0],
        [2.0, 4.0, 5.0, 4.0, 3.0],
    ];
    let top = graph(
        (3, 3),
        (
            vec![0.0, 0.0, 0.0, 0.0, 0.4, 0.4, 1.0, 1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.0, 1.0 / 3.0, 1.0, 1.0, 1.0, 1.0],
        ),
        &[0.0, 3.0, 7.0, 11.0, 16.0, 20.0],
        &[0.0, 5.0, 10.0, 15.0, 20.0],
        &|i, j| heights[i][j],
        None,
    )?;
    // Everything straight under the top, down to the floor at z = 0.
    block_under(&top)
}
