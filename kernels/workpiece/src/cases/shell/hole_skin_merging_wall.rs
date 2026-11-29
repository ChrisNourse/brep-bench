//! The block from the origin to (20, 20, 10) with a hole of radius 3 bored right through it along
//! z, its axis the line x = 15.5, y = 10, so that the hole comes within 1.5 of the side x = 20.
//! Shell it inward to a wall 1 thick, open at its top face, z = 10. The outside of the wall is the
//! block's other faces, the bore among them, unmoved, and the inside is each of them moved 1 inward
//! along its normal, onto the surface offset 1 from it. The moved faces are extended or trimmed
//! where they meet one another, and run on until they meet the surface of an opening, which is left
//! as a rim between the outside and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let drilled = |s: &mut Scene, x: f64| {
        let block = block(s, [0.0; 3], [20.0, 20.0, 10.0])?;
        let bore = rod(s, 2, [x, 10.0], -1.0, 11.0, 3.0, 0.0)?;
        apply(Op::Cut, &block, &bore)
    };
    shell(&drilled(s, 15.5)?, 1.0, &level(10.0))
}
