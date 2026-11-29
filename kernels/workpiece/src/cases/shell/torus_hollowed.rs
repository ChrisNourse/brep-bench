//! A solid torus about the z axis, centered on the origin, whose tube has radius 2 about a middle
//! circle of radius 6. Hollow it to a wall 0.5 thick with no opening: the torus stays as the
//! outside, and moved 0.5 inward it is the inside, the torus whose tube has radius 1.5 about the
//! same middle circle. The result is the torus less that torus, one solid bounded by two tori, the
//! inner one facing in, toward the void, which goes around the hole.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let nowhere = |_: Point3| false;
    shell(&torus(s, 6.0, 2.0, 0.0)?, 0.5, &nowhere)
}
