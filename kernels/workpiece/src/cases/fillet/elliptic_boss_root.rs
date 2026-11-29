//! A plate from (−20, −15, 0) to (20, 15, 4), and an elliptic boss on it: the elliptic cylinder on
//! x²/10² + y²/6² = 1 (semi-axes 10 along x and 6 along y) standing on the plate's top, from z = 4
//! to z = 10, joined to the plate into one solid. Round the boss's root, the ellipse where its side
//! meets the plate's top at z = 4, to radius 2. The round fills the inside corner, adding material;
//! the boss's top rim stays sharp.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-20.0, -15.0, 0.0], [20.0, 15.0, 4.0])?;
    let boss = stretched(
        &rod(s, 2, [0.0, 0.0], 4.0, 10.0, 1.0, 0.0)?,
        [10.0, 6.0, 1.0],
    )?;
    let both = apply(Op::Union, &plate, &boss)?;
    let on = |p: Point3| near((p.x / 10.0).powi(2) + (p.y / 6.0).powi(2), 1.0);
    let root: Vec<usize> = level(&both, 4.0)
        .into_iter()
        .filter(|&e| on(both.edges[e].point(both.edges[e].middle())))
        .collect();
    blended(&both, &root, &round(2.0), true)
}
