//! The half with y ≥ 0 of the solid torus about the z axis, centered on the origin, whose tube has
//! radius 2 about a middle circle of radius 6. It has two flat faces, the disks of radius 2 about
//! (6, 0, 0) and (−6, 0, 0) in the plane y = 0. Shell it inward to a wall 0.5 thick, open at both
//! flat faces. The outside of the wall is its torus face, unmoved, and the inside is the torus face
//! moved 0.5 inward along its normal, onto the surface offset 0.5 from it. The moved faces are
//! extended or trimmed where they meet one another, and run on until they meet the surface of an
//! opening, which is left as a rim between the outside and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let whole = torus(s, 6.0, 2.0, 0.0)?;
    let front = block(s, [-9.0, -9.0, -3.0], [9.0, 0.0, 3.0])?;
    shell(&apply(Op::Cut, &whole, &front)?, 0.5, &|p| near(p.y, 0.0))
}
