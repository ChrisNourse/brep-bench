//! An L-shaped block: its outline in the xy plane is the polygon through (0, 0), (20, 0), (20, 20),
//! (15, 20), (15, 5) and (0, 5), extruded 20 along +z. Its one concave edge is the vertical line x =
//! 15, y = 5, between the face y = 5 of the short leg and the face x = 15 of the tall one. Shell it
//! inward to a wall 1 thick, open at the face y = 5, with the walls' corners kept sharp. The outside
//! of the wall is the block's other faces, unmoved, and the inside is each of them moved 1 inward
//! along its normal, onto the plane offset 1 from it. The moved faces are extended or trimmed where
//! they meet one another, and run on until they meet the plane of the opening, which is left as a rim
//! between the outside and the inside.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    shelled(&tall_l(s)?, 1.0, &|p| near(p.y, 5.0), true)
}
