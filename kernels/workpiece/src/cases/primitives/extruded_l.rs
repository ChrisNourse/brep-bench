//! An L-shaped plate. Its outline in the xy plane is the polygon through (0, 0), (20, 0), (20, 5),
//! (5, 5), (5, 15) and (0, 15). Extrude it 8 along +z.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    l_plate(s)
}
