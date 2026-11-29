//! An elliptic cylinder from z = 0 to z = 8 on the ellipse x²/10² + y²/6² = 1 (semi-axes 10 along x
//! and 6 along y). Chamfer the ellipse where its side meets its top, at z = 8, by 2 on both faces:
//! 2 in from the rim across the top, square to it, and 2 down the side.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = stretched(
        &rod(s, 2, [0.0, 0.0], 0.0, 8.0, 1.0, 0.0)?,
        [10.0, 6.0, 1.0],
    )?;
    let on = |p: Point3| near((p.x / 10.0).powi(2) + (p.y / 6.0).powi(2), 1.0);
    let rim: Vec<usize> = level(&post, 8.0)
        .into_iter()
        .filter(|&e| on(post.edges[e].point(post.edges[e].middle())))
        .collect();
    blended(&post, &rim, &flat(2.0, 2.0), true)
}
