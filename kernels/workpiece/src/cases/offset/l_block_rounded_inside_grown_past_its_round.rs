//! The L-shaped plate of `offset/l-block-grown`, whose outline in the xy plane is the polygon
//! through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15), extruded 8 along +z, with its
//! inside corner's edge, the concave edge along (5, 5), rounded to radius 4 (a quarter cylinder
//! about the line x = 9, y = 9, touching the faces y = 5 and x = 5). Grow it by 5, more than the
//! round's radius: the solid of every point within 5 of the plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = l_plate(s)?;
    let rounded = blended(&plate, &upright_edge(&plate, 5.0, 5.0), &round(4.0), false)?;
    grown(&rounded, 5.0)
}
