//! A capsule's end: a cylinder of radius 5 on the z axis from z = 0 to z = 10, capped by the half
//! ball of radius 5 centered on (0, 0, 10), so that its top is a hemisphere joined to the side
//! tangentially along the circle z = 10. Shell it inward to a wall 1 thick, open at its base, the
//! disk at z = 0. The outside of the wall is its side and its hemisphere, unmoved, and the inside
//! is each of them moved 1 inward along its normal, onto the surface offset 1 from it. The moved
//! faces are extended or trimmed where they meet one another, and run on until they meet the
//! surface of an opening, which is left as a rim between the outside and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let capsule = |s: &mut Scene| {
        let side = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
        let dome = ball(s, [0.0, 0.0, 10.0], 5.0, ID)?;
        apply(Op::Union, &side, &dome)
    };
    shell(&capsule(s)?, 1.0, &level(0.0))
}
