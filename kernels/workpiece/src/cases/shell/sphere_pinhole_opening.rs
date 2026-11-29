//! The part of the ball of radius 5 centered on the origin below the plane z = 3.9999. Shell it
//! inward to a wall 1 thick, open at its flat face, z = 3.9999. The outside of the wall is its
//! sphere, unmoved, and the inside is the sphere moved 1 inward along its normal, onto the surface
//! offset 1 from it. The moved faces are extended or trimmed where they meet one another, and run
//! on until they meet the surface of an opening, which is left as a rim between the outside and the
//! inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let capped = |s: &mut Scene, z: f64| {
        let whole = ball(s, [0.0; 3], 5.0, ID)?;
        let above = block(s, [-6.0, -6.0, z], [6.0, 6.0, 7.0])?;
        apply(Op::Cut, &whole, &above)
    };
    shell(&capped(s, 3.9999)?, 1.0, &level(3.9999))
}
