//! A cone with its tip rounded: the cone on the z axis with its base, of radius 6, at z = 0 and its
//! apex at z = 12, so that its side leans in 1 for every 2 it rises, and the tip rounded by a ball of
//! radius 1 tangent to the side. The ball's center is on the axis at z = 12 − √5, and it touches the
//! side along the circle of radius 2/√5 at z = 12 − 4/√5; above that circle the solid's surface is
//! the ball, below it the cone. Shell it to a wall 1.5 thick, open at its base: the base is removed,
//! the side and the tip move 1.5 inward, and the cavity they bound opens through the plane of the
//! base.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    shelled(&ball_tipped_cone(s)?, 1.5, &|p| near(p.z, 0.0), false)
}
