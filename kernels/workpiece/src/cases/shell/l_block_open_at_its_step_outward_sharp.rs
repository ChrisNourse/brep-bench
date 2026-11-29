//! The L-shaped block of `shell/l-block-open-at-its-step-sharp`: its outline in the xy plane the
//! polygon through (0, 0), (20, 0), (20, 20), (15, 20), (15, 5) and (0, 5), extruded 20 along +z.
//! Shell it outward to a wall 1 thick, open at the face y = 5, with its edges kept sharp. The block's
//! faces other than the opening become the inside of the wall; the outside is each of them moved 1
//! outward along its normal, the moved faces extended until they meet, and cut off by the plane of
//! the opening, y = 5, which is the rim, only where the opening is: the tall leg beyond that plane
//! keeps its walls.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    shelled(&tall_l(s)?, -1.0, &|p| near(p.y, 5.0), true)
}
