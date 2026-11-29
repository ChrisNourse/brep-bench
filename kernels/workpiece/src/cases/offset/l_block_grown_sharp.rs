//! The L-shaped plate whose outline in the xy plane is the polygon through (0, 0), (20, 0), (20,
//! 5), (5, 5), (5, 15) and (0, 15), extruded 8 along +z. Grow it by 1 with its edges kept sharp:
//! move each face 1 outward along its normal, and extend the moved faces until they meet, so that
//! no round is added and every edge stays where its two faces meet.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    done(thickened(&l_plate(s)?, 1.0, None, true))
}
