//! A ball of radius 5 centered on the origin, hollowed to a wall 1 thick with no opening: its
//! sphere stays as the outside, and moved 1 inward it is the inside, the sphere of radius 4 about
//! the origin. The result is the ball less the ball of radius 4, one solid bounded by two spheres,
//! the inner one facing in, toward the void.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let nowhere = |_: Point3| false;
    shell(&ball(s, [0.0; 3], 5.0, ID)?, 1.0, &nowhere)
}
