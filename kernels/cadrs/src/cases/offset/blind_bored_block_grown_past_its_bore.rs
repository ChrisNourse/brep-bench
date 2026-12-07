//! The block from (−10, −10, 0) to (10, 10, 10) with a blind bore of radius 3 down its z axis from
//! the top to a flat floor at z = 2, grown by 4, more than the bore's radius: the solid of every
//! point within 4 of it. The bore fills; over its mouth the grown top dips in a dimple, the inner
//! part of a spindle torus about the rim, down to a point on the axis √7 above the top.
//!
//! The block a rectangle extruded, the bore a circle extruded from its floor up past the top and
//! cut; then cadrs's offset with rounded edges.
//!
//! Parameterized (a prototype): the block's length, width and height, the round on its twelve
//! edges, the bore's diameter and depth, and the growth, each from `BREP_BENCH_PARAMS` where given.
use crate::bench::{block, cut, cylinder, p3, v3};
use crate::params::param;
use crate::shared::fillet::fillet;
use crate::shared::offset::grown;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (round, radius) = (param("fillet", 0.0), param("diameter", 6.0) / 2.0);
    let (depth, growth) = (param("depth", 8.0), param("growth", 4.0));
    let mut b = block(k, p3(-length / 2.0, -width / 2.0, 0.0), p3(length / 2.0, width / 2.0, height))?;
    if round > 0.0 {
        let edges = k.edges_but_seams(b)?;
        b = fillet(k, b, &edges, round)?;
    }
    let bore = cylinder(k, p3(0.0, 0.0, height - depth), v3(0.0, 0.0, 1.0), radius, depth + 1.0)?;
    let bored = cut(k, b, bore)?;
    grown(k, bored, growth)
}
