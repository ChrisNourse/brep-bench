//! A cone frustum on the z axis, from the disk of radius 6 at z = 0 to the disk of radius 3 at z =
//! 6 (its side the cone 2r + z = 12), with both its circular edges rounded to radius 1.5: the top
//! rim by a piece of a torus tangent to the top and to the cone, the bottom rim by one tangent to
//! the bottom and to the cone, each of tube radius 1.5. Shrink it by 2.5: the solid of every point
//! at least 2.5 from the frustum's outside.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let frustum = turned_z(s, &[[0.0, 0.0], [6.0, 0.0], [3.0, 6.0], [0.0, 6.0]])?;
    let mut rims = rim(&frustum, 3.0, 6.0);
    rims.extend(rim(&frustum, 6.0, 0.0));
    let rounded = blended(&frustum, &rims, &round(1.5), false)?;
    grown(&rounded, -2.5)
}
